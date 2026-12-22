use ppmap_core::{CaptureError, ProcessIdentity};
use std::path::Path;
use windows::Win32::Foundation::{CloseHandle, FILETIME, HANDLE};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    GetProcessId, GetProcessTimes, OpenProcess, PROCESS_NAME_FORMAT,
    PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetWindowThreadProcessId};
use windows::core::HSTRING;

const IMAGE_NAME: &str = "petitplanet.exe";

fn filetime_u64(ft: FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64)
}

pub fn identity_from_handle(handle: HANDLE) -> Option<ProcessIdentity> {
    let pid = unsafe { GetProcessId(handle) };
    if pid == 0 {
        return None;
    }
    let mut buf = vec![0u16; 32768];
    let mut len = buf.len() as u32;
    unsafe {
        QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_FORMAT(0),
            windows::core::PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .ok()?;
    }
    let image_path = String::from_utf16_lossy(&buf[..len as usize]);
    let mut created = FILETIME::default();
    let mut exited = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    unsafe {
        GetProcessTimes(handle, &mut created, &mut exited, &mut kernel, &mut user).ok()?;
    }
    Some(ProcessIdentity {
        pid,
        image_path,
        create_time: filetime_u64(created),
    })
}

pub fn process_identity(pid: u32) -> Option<ProcessIdentity> {
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()? };
    let id = identity_from_handle(handle);
    unsafe {
        let _ = CloseHandle(handle);
    }
    id
}

fn window_pid() -> Option<u32> {
    let title = HSTRING::from("星布谷地");
    let hwnd = unsafe { FindWindowW(None, &title).ok()? };
    if hwnd.0.is_null() {
        return None;
    }
    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
    }
    (pid != 0).then_some(pid)
}

fn enumerate_candidates() -> Vec<ProcessIdentity> {
    let mut out = Vec::new();
    let Ok(snap) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else {
        return out;
    };
    let mut entry = PROCESSENTRY32W {
        dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    if unsafe { Process32FirstW(snap, &mut entry).is_ok() } {
        loop {
            let end = entry
                .szExeFile
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(entry.szExeFile.len());
            let name = String::from_utf16_lossy(&entry.szExeFile[..end]);
            if name.eq_ignore_ascii_case(IMAGE_NAME)
                && let Some(id) = process_identity(entry.th32ProcessID)
            {
                out.push(id);
            }
            if unsafe { Process32NextW(snap, &mut entry).is_err() } {
                break;
            }
        }
    }
    unsafe {
        let _ = CloseHandle(snap);
    }
    out
}

fn expected_image_path() -> Option<String> {
    if let Ok(explicit) = std::env::var("PP_PETITPLANET_EXE")
        && !explicit.trim().is_empty()
    {
        return Some(explicit);
    }
    if let Ok(dir) = std::env::var("PP_GAME_DIR")
        && !dir.trim().is_empty()
    {
        return Some(
            Path::new(&dir)
                .join("PetitPlanet.exe")
                .to_string_lossy()
                .into_owned(),
        );
    }
    None
}

pub fn find_game_process() -> Result<ProcessIdentity, CaptureError> {
    let candidates = enumerate_candidates();
    let wpid = window_pid();

    if candidates.is_empty() {
        if let Some(pid) = wpid
            && let Some(id) = process_identity(pid)
        {
            return Ok(id);
        }
        return Err(CaptureError::GameNotRunning);
    }

    if let Some(pid) = wpid
        && let Some(hit) = candidates.iter().find(|c| c.pid == pid)
    {
        return Ok(hit.clone());
    }

    if let Some(expected) = expected_image_path() {
        let matches: Vec<_> = candidates
            .iter()
            .filter(|c| c.image_path.eq_ignore_ascii_case(&expected))
            .collect();
        if matches.len() == 1 {
            return Ok(matches[0].clone());
        }
        if matches.len() > 1 {
            return Err(CaptureError::MultipleGames);
        }
    }

    if candidates.len() == 1 {
        return Ok(candidates[0].clone());
    }
    Err(CaptureError::MultipleGames)
}
