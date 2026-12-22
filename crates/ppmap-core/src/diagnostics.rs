use crate::types::CaptureSnapshot;
use anyhow::Result;
use chrono::Local;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

#[derive(Debug, Clone)]
pub struct MemoryCounters {
    pub physical_total: u64,
    pub physical_avail: u64,
    pub commit_limit: u64,
    pub commit_avail: u64,
    pub memory_load_pct: u32,
}

pub fn query_memory_counters() -> Option<MemoryCounters> {
    let mut m = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    unsafe { GlobalMemoryStatusEx(&mut m).ok()? };
    Some(MemoryCounters {
        physical_total: m.ullTotalPhys,
        physical_avail: m.ullAvailPhys,
        commit_limit: m.ullTotalPageFile,
        commit_avail: m.ullAvailPageFile,
        memory_load_pct: m.dwMemoryLoad,
    })
}

fn fmt_bytes(b: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut val = b as f64;
    let mut idx = 0;
    while val >= 1024.0 && idx < UNITS.len() - 1 {
        val /= 1024.0;
        idx += 1;
    }
    format!("{val:.2} {}", UNITS[idx])
}

pub fn export_diagnostic_report(
    out_path: &Path,
    version: &str,
    snapshot: Option<&CaptureSnapshot>,
    last_error: Option<&str>,
    api_status: &str,
) -> Result<()> {
    let mut s = String::new();
    let _ = writeln!(s, "============================================================");
    let _ = writeln!(s, " PPMap Diagnostic Report");
    let _ = writeln!(s, "============================================================");
    let _ = writeln!(s, "Timestamp: {}", Local::now().to_rfc3339());
    let _ = writeln!(s, "Version:   {version}");
    let _ = writeln!(s, "OS:        {} ({})", std::env::consts::OS, std::env::consts::ARCH);
    let _ = writeln!(s, "API State: {api_status}");

    if let Some(mem) = query_memory_counters() {
        let _ = writeln!(s, "\n--- Memory ---");
        let _ = writeln!(
            s,
            "Physical: {} free / {} total ({}% load)",
            fmt_bytes(mem.physical_avail),
            fmt_bytes(mem.physical_total),
            mem.memory_load_pct
        );
        let _ = writeln!(
            s,
            "Commit:   {} free / {} limit",
            fmt_bytes(mem.commit_avail),
            fmt_bytes(mem.commit_limit)
        );
    }

    if let Some(snap) = snapshot {
        let _ = writeln!(s, "\n--- Latest Snapshot ---");
        let _ = writeln!(s, "Captured At:   {}", snap.captured_at);
        let _ = writeln!(s, "Elapsed:       {} ms", snap.elapsed_ms);
        let _ = writeln!(s, "Entities:      {}", snap.entities.len());
        let _ = writeln!(s, "Fish Groups:   {}", snap.fish_groups.len());
        let _ = writeln!(s, "Other Players: {}", snap.other_players.len());
        if let Some(id) = &snap.identity {
            let _ = writeln!(s, "Game PID:      {}", id.pid);
        }
        if !snap.schema_warnings.is_empty() {
            let _ = writeln!(s, "Schema Warnings:");
            for w in &snap.schema_warnings {
                let _ = writeln!(s, "  - {w}");
            }
        }
    }

    if let Some(err) = last_error {
        let _ = writeln!(s, "\n--- Last Error ---\n{err}");
    }

    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(out_path, s)?;
    Ok(())
}
