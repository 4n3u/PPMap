use crate::process::identity_from_handle;
use anyhow::{Result, bail};
use ppmap_core::{CaptureError, ProcessIdentity};
use ppmap_il2cpp::{MemoryRegion, ModuleInfo, ProcessMemory};
use std::ffi::c_void;
use windows::Win32::Foundation::{
    CloseHandle, DUPLICATE_SAME_ACCESS, DuplicateHandle, GetLastError, HANDLE, WAIT_OBJECT_0,
};
use windows::Win32::System::Diagnostics::Debug::ReadProcessMemory;
use windows::Win32::System::Memory::{MEMORY_BASIC_INFORMATION, VirtualQueryEx};
use windows::Win32::System::ProcessStatus::{
    EnumProcessModulesEx, GetModuleFileNameExW, LIST_MODULES_ALL,
};
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetProcessId, OpenProcess, PROCESS_ACCESS_RIGHTS,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE, PROCESS_VM_READ, TerminateProcess,
    WaitForSingleObject,
};

const PSS_CAPTURE_VA_CLONE: u32 = 1;
const PSS_QUERY_VA_CLONE_INFORMATION: i32 = 1;
const PROCESS_SYNCHRONIZE_RIGHT: u32 = 0x0010_0000;

unsafe extern "system" {
    fn PssCaptureSnapshot(
        process_handle: HANDLE,
        capture_flags: u32,
        thread_context_flags: u32,
        snapshot_handle: *mut HANDLE,
    ) -> u32;
    fn PssQuerySnapshot(
        snapshot_handle: HANDLE,
        information_class: i32,
        buffer: *mut c_void,
        buffer_length: u32,
    ) -> u32;
    fn PssFreeSnapshot(process_handle: HANDLE, snapshot_handle: HANDLE) -> u32;
}

pub struct PssSnapshot {
    pub identity: ProcessIdentity,
    target: HANDLE,
    snap: HANDLE,
    clone_handle: HANDLE,
    owned_ref: HANDLE,
    clone_pid: u32,
}

impl PssSnapshot {
    pub fn open(expected: &ProcessIdentity) -> Result<Self, CaptureError> {
        // PROCESS_VM_READ | PROCESS_CREATE_PROCESS | PROCESS_DUP_HANDLE | PROCESS_QUERY_INFORMATION (0x1480)
        let access = PROCESS_ACCESS_RIGHTS(0x1480);
        let target = unsafe { OpenProcess(access, false, expected.pid) }.map_err(|e| {
            let code = e.code().0 & 0xffff;
            if code == 5 {
                CaptureError::PermissionDenied
            } else {
                CaptureError::Other(format!("OpenProcess failed: {e}"))
            }
        })?;

        let actual = identity_from_handle(target);
        if !actual.as_ref().is_some_and(|a| a.matches(expected)) {
            unsafe {
                let _ = CloseHandle(target);
            }
            return Err(CaptureError::Other(
                "game process identity changed before capture; refusing to attach".into(),
            ));
        }

        let mut snap = HANDLE::default();
        let err = unsafe { PssCaptureSnapshot(target, PSS_CAPTURE_VA_CLONE, 0, &mut snap) };
        if err != 0 {
            unsafe {
                let _ = CloseHandle(target);
            }
            return Err(match err {
                1450 | 1455 => CaptureError::CommitLimit(err as i32),
                5 => CaptureError::PermissionDenied,
                _ => CaptureError::Other(format!("PssCaptureSnapshot WinError {err}")),
            });
        }

        let mut clone_handle = HANDLE::default();
        let qerr = unsafe {
            PssQuerySnapshot(
                snap,
                PSS_QUERY_VA_CLONE_INFORMATION,
                (&mut clone_handle as *mut HANDLE).cast(),
                std::mem::size_of::<HANDLE>() as u32,
            )
        };
        if qerr != 0 {
            unsafe {
                let _ = PssFreeSnapshot(GetCurrentProcess(), snap);
                let _ = CloseHandle(target);
            }
            return Err(CaptureError::Other(format!(
                "PssQuerySnapshot WinError {qerr}"
            )));
        }

        let mut owned_ref = HANDLE::default();
        let dup_ok = unsafe {
            let cur = GetCurrentProcess();
            DuplicateHandle(
                cur,
                clone_handle,
                cur,
                &mut owned_ref,
                0,
                false,
                DUPLICATE_SAME_ACCESS,
            )
        };
        if dup_ok.is_err() {
            unsafe {
                let _ = CloseHandle(clone_handle);
                let _ = PssFreeSnapshot(GetCurrentProcess(), snap);
                let _ = CloseHandle(target);
            }
            return Err(CaptureError::Other("failed to claim VA clone handle".into()));
        }
        let clone_pid = unsafe { GetProcessId(owned_ref) };
        if clone_pid == 0 || clone_pid == expected.pid {
            unsafe {
                let _ = CloseHandle(owned_ref);
                let _ = CloseHandle(clone_handle);
                let _ = PssFreeSnapshot(GetCurrentProcess(), snap);
                let _ = CloseHandle(target);
            }
            return Err(CaptureError::Other("invalid VA clone PID".into()));
        }

        Ok(Self {
            identity: actual.unwrap(),
            target,
            snap,
            clone_handle,
            owned_ref,
            clone_pid,
        })
    }

    fn reap_clone(&self) {
        if self.clone_pid == 0 || self.clone_pid == self.identity.pid {
            return;
        }
        let access = PROCESS_TERMINATE
            | PROCESS_QUERY_LIMITED_INFORMATION
            | PROCESS_ACCESS_RIGHTS(PROCESS_SYNCHRONIZE_RIGHT);
        if let Ok(h) = unsafe { OpenProcess(access, false, self.clone_pid) } {
            let already = unsafe { WaitForSingleObject(h, 0) } == WAIT_OBJECT_0;
            if !already {
                let _ = unsafe { TerminateProcess(h, 0) };
                let _ = unsafe { WaitForSingleObject(h, 3000) };
            }
            unsafe {
                let _ = CloseHandle(h);
            }
        }
    }
}

impl Drop for PssSnapshot {
    fn drop(&mut self) {
        unsafe {
            if !self.clone_handle.0.is_null() {
                let _ = CloseHandle(self.clone_handle);
                self.clone_handle = HANDLE::default();
            }
            if !self.snap.0.is_null() {
                let _ = PssFreeSnapshot(GetCurrentProcess(), self.snap);
                self.snap = HANDLE::default();
            }
        }
        self.reap_clone();
        unsafe {
            if !self.owned_ref.0.is_null() {
                let _ = CloseHandle(self.owned_ref);
                self.owned_ref = HANDLE::default();
            }
            if !self.target.0.is_null() {
                let _ = CloseHandle(self.target);
                self.target = HANDLE::default();
            }
        }
    }
}

impl ProcessMemory for PssSnapshot {
    fn pid(&self) -> u32 {
        self.identity.pid
    }

    fn read_bytes(&self, addr: u64, size: usize) -> Result<Vec<u8>> {
        let mut buf = vec![0u8; size];
        let mut nread = 0usize;
        let ok = unsafe {
            ReadProcessMemory(
                self.clone_handle,
                addr as *const c_void,
                buf.as_mut_ptr().cast(),
                size,
                Some(&mut nread),
            )
        };
        if ok.is_err() || nread != size {
            let err = unsafe { GetLastError().0 };
            bail!("ReadProcessMemory 0x{addr:x} ({size}B) got {nread}B (err {err})");
        }
        Ok(buf)
    }

    fn modules(&self) -> Result<Vec<ModuleInfo>> {
        let mut mods = vec![windows::Win32::Foundation::HMODULE::default(); 2048];
        let mut needed = 0u32;
        unsafe {
            EnumProcessModulesEx(
                self.clone_handle,
                mods.as_mut_ptr(),
                (mods.len() * std::mem::size_of::<windows::Win32::Foundation::HMODULE>()) as u32,
                &mut needed,
                LIST_MODULES_ALL,
            )?;
        }
        let count = needed as usize / std::mem::size_of::<windows::Win32::Foundation::HMODULE>();
        let mut out = Vec::with_capacity(count);
        let mut name_buf = vec![0u16; 32768];
        for &m in &mods[..count.min(mods.len())] {
            let len = unsafe { GetModuleFileNameExW(Some(self.clone_handle), Some(m), &mut name_buf) };
            out.push(ModuleInfo {
                base: m.0 as u64,
                path: String::from_utf16_lossy(&name_buf[..len as usize]),
            });
        }
        Ok(out)
    }

    fn regions(&self) -> Result<Vec<MemoryRegion>> {
        let mut out = Vec::new();
        let mut addr = 0u64;
        while addr < 0x7fff_ffff_ffff {
            let mut mbi = MEMORY_BASIC_INFORMATION::default();
            let got = unsafe {
                VirtualQueryEx(
                    self.clone_handle,
                    Some(addr as *const c_void),
                    &mut mbi,
                    std::mem::size_of::<MEMORY_BASIC_INFORMATION>(),
                )
            };
            if got == 0 {
                break;
            }
            let base = mbi.BaseAddress as u64;
            let size = mbi.RegionSize;
            if size == 0 || base.saturating_add(size as u64) <= addr {
                break;
            }
            out.push(MemoryRegion {
                base,
                size,
                state: mbi.State.0,
                protect: mbi.Protect.0,
            });
            addr = base + size as u64;
        }
        Ok(out)
    }
}

/// Ensure helper right symbol is used cleanly.
#[allow(dead_code)]
fn _unused_check() -> PROCESS_ACCESS_RIGHTS {
    PROCESS_VM_READ
}
