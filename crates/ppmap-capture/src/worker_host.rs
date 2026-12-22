use crate::process::find_game_process;
use crate::pss::PssSnapshot;
use anyhow::Result;
use ppmap_core::{
    CaptureError, CaptureSnapshot, CodexCaptureResult, GameProfile, StateStore,
};
use ppmap_il2cpp::{Il2CppReader, collect_codex, collect_map_snapshot};
use serde::{Deserialize, Serialize};
use std::fs;
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject,
};

#[derive(Debug, Serialize, Deserialize)]
pub enum CaptureWorkerOutput {
    Map {
        snapshot: Box<CaptureSnapshot>,
        codex: Option<CodexCaptureResult>,
    },
    Error(String),
}

struct KillOnCloseJob(HANDLE);

impl KillOnCloseJob {
    fn create() -> Option<Self> {
        let h = unsafe { CreateJobObjectW(None, None).ok()? };
        let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let ok = unsafe {
            SetInformationJobObject(
                h,
                JobObjectExtendedLimitInformation,
                (&info as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        };
        if ok.is_err() {
            unsafe {
                let _ = CloseHandle(h);
            }
            return None;
        }
        Some(Self(h))
    }

    fn assign(&self, child: &std::process::Child) {
        let proc_handle = HANDLE(child.as_raw_handle());
        unsafe {
            let _ = AssignProcessToJobObject(self.0, proc_handle);
        }
    }
}

impl Drop for KillOnCloseJob {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

fn spawn_and_read(mode: &str, profile: GameProfile, uid: u64, timeout: Duration) -> Result<CaptureWorkerOutput, CaptureError> {
    let exe = std::env::current_exe().map_err(|e| CaptureError::Other(e.to_string()))?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let out_path = std::env::temp_dir().join(format!("ppmap_worker_{mode}_{stamp}.json"));

    let job = KillOnCloseJob::create();
    let mut child = Command::new(exe)
        .args([
            "--capture-worker",
            mode,
            "--output",
            &out_path.to_string_lossy(),
            "--profile",
            profile.as_str(),
            "--uid",
            &uid.to_string(),
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| CaptureError::Other(format!("spawn worker failed: {e}")))?;

    if let Some(j) = &job {
        j.assign(&child);
    }

    let deadline = Instant::now() + timeout;
    loop {
        if let Some(_status) = child
            .try_wait()
            .map_err(|e| CaptureError::Other(e.to_string()))?
        {
            break;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            let _ = fs::remove_file(&out_path);
            return Err(CaptureError::Timeout);
        }
        std::thread::sleep(Duration::from_millis(50));
    }

    let raw = fs::read_to_string(&out_path).map_err(|e| {
        CaptureError::Worker(format!("worker produced no output file ({e})"))
    })?;
    let _ = fs::remove_file(&out_path);
    serde_json::from_str(&raw)
        .map_err(|e| CaptureError::Worker(format!("invalid worker output JSON: {e}")))
}

pub fn run_worker_map(
    profile: GameProfile,
    uid: u64,
) -> Result<(CaptureSnapshot, Option<CodexCaptureResult>), CaptureError> {
    match spawn_and_read("map", profile, uid, Duration::from_secs(90))? {
        CaptureWorkerOutput::Map { snapshot, codex } => Ok((*snapshot, codex)),
        CaptureWorkerOutput::Error(msg) => Err(CaptureError::Worker(msg)),
    }
}

/// Entrypoint invoked inside the short-lived child process.
pub fn run_worker_main(mode: &str, out_path: &Path, profile_str: &str, uid: u64) -> i32 {
    let profile = match profile_str {
        "domestic" => GameProfile::Domestic,
        "international" => GameProfile::International,
        _ => GameProfile::Auto,
    };

    let payload = match execute_capture(mode, profile, uid) {
        Ok(out) => out,
        Err(err) => CaptureWorkerOutput::Error(err.to_string()),
    };

    let ok = !matches!(payload, CaptureWorkerOutput::Error(_));
    if let Ok(json) = serde_json::to_vec(&payload) {
        let tmp = out_path.with_extension("json.tmp");
        if fs::write(&tmp, json).is_ok() {
            let _ = fs::rename(&tmp, out_path);
        }
    }
    if ok { 0 } else { 1 }
}

fn execute_capture(mode: &str, profile: GameProfile, uid: u64) -> Result<CaptureWorkerOutput> {
    let ident = find_game_process()?;
    let snap = PssSnapshot::open(&ident)?;
    let mut reader = Il2CppReader::new(&snap, profile)?;
    match mode {
        "map" => {
            let map_res = collect_map_snapshot(&mut reader, Some(ident.clone()), uid)?;
            let effective_uid = if map_res.player.uid > 0 {
                map_res.player.uid
            } else {
                uid
            };
            // Reuse the same PSS VA clone to refresh codex progress without a second snapshot.
            let codex = read_codex_with_cache(&reader, &ident, effective_uid);
            Ok(CaptureWorkerOutput::Map {
                snapshot: Box::new(map_res),
                codex,
            })
        }
        _ => anyhow::bail!("unknown worker mode: {mode}"),
    }
}

fn read_codex_with_cache(
    reader: &Il2CppReader<'_, PssSnapshot>,
    ident: &ppmap_core::ProcessIdentity,
    uid: u64,
) -> Option<CodexCaptureResult> {
    let store = StateStore::default_dirs().ok();
    let cached_addrs = store.as_ref().and_then(|s| {
        let text = fs::read_to_string(s.codex_cache_path()).ok()?;
        let v: serde_json::Value = serde_json::from_str(&text).ok()?;
        let pid = v.get("pid")?.as_u64()? as u32;
        let ct = v.get("create_time")?.as_u64()?;
        let img = v.get("image_path")?.as_str()?;
        if pid == ident.pid
            && ct == ident.create_time
            && img.eq_ignore_ascii_case(&ident.image_path)
        {
            let arr = v.get("objects")?.as_array()?;
            Some(
                arr.iter()
                    .filter_map(|x| x.as_u64())
                    .collect::<Vec<u64>>(),
            )
        } else {
            None
        }
    });
    let res = collect_codex(reader, Some(ident.clone()), cached_addrs.as_deref(), uid).ok()?;
    if let Some(s) = store
        && !res.object_addresses.is_empty()
    {
        let cache = serde_json::json!({
            "pid": ident.pid,
            "create_time": ident.create_time,
            "image_path": ident.image_path,
            "objects": res.object_addresses,
        });
        let _ = ppmap_core::state_store::write_json_atomic(&s.codex_cache_path(), &cache);
    }
    (!res.entries.is_empty() || !res.omnidex.is_empty()).then_some(res)
}
