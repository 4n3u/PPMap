"""Validated identity for the running PetitPlanet.exe process.

PID alone is not an identity: Windows reuses PIDs, and several copies of the
game may be running. Every capture/cache identity here includes the full image
path and the process creation FILETIME as well as the PID. The capture itself
also re-reads this identity from the opened process handle before taking a PSS
snapshot, so a PID recycled between discovery and open is rejected.
"""
import ctypes
import os
import subprocess
from ctypes import wintypes

kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
kernel32.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
kernel32.OpenProcess.restype = wintypes.HANDLE
kernel32.CloseHandle.argtypes = [wintypes.HANDLE]
kernel32.GetProcessId.argtypes = [wintypes.HANDLE]
kernel32.GetProcessId.restype = wintypes.DWORD
kernel32.QueryFullProcessImageNameW.argtypes = [
    wintypes.HANDLE, wintypes.DWORD, wintypes.LPWSTR, ctypes.POINTER(wintypes.DWORD)]
kernel32.QueryFullProcessImageNameW.restype = wintypes.BOOL
kernel32.GetProcessTimes.argtypes = [
    wintypes.HANDLE, ctypes.POINTER(wintypes.FILETIME), ctypes.POINTER(wintypes.FILETIME),
    ctypes.POINTER(wintypes.FILETIME), ctypes.POINTER(wintypes.FILETIME)]
kernel32.GetProcessTimes.restype = wintypes.BOOL

PROCESS_QUERY_LIMITED_INFORMATION = 0x1000
IMAGE_NAME = "petitplanet.exe"


class GameProcessError(RuntimeError):
    pass


def _filetime_value(ft):
    return (int(ft.dwHighDateTime) << 32) | int(ft.dwLowDateTime)


def identity_from_handle(handle):
    """Return {pid, image_path, create_time} for an already opened handle."""
    pid = int(kernel32.GetProcessId(handle) or 0)
    if not pid:
        return None
    buf = ctypes.create_unicode_buffer(32768)
    size = wintypes.DWORD(len(buf))
    if not kernel32.QueryFullProcessImageNameW(handle, 0, buf, ctypes.byref(size)):
        return None
    created, exited, kernel, user = (wintypes.FILETIME() for _ in range(4))
    if not kernel32.GetProcessTimes(handle, ctypes.byref(created), ctypes.byref(exited),
                                    ctypes.byref(kernel), ctypes.byref(user)):
        return None
    image = os.path.normcase(os.path.abspath(buf.value))
    return {"pid": pid, "image_path": image, "create_time": _filetime_value(created)}


def process_identity(pid):
    """Validate a PID by querying its full image path and creation time."""
    try:
        handle = kernel32.OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, False, int(pid))
    except Exception:
        return None
    if not handle:
        return None
    try:
        return identity_from_handle(handle)
    finally:
        kernel32.CloseHandle(handle)


def _window_pid():
    try:
        user32 = ctypes.WinDLL("user32", use_last_error=True)
        user32.FindWindowW.argtypes = [wintypes.LPCWSTR, wintypes.LPCWSTR]
        user32.FindWindowW.restype = wintypes.HWND
        user32.GetWindowThreadProcessId.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.DWORD)]
        user32.GetWindowThreadProcessId.restype = wintypes.DWORD
        hwnd = user32.FindWindowW(None, "星布谷地")
        if not hwnd:
            return None
        pid = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
        return int(pid.value) if pid.value else None
    except Exception:
        return None


def _expected_image_path():
    explicit = os.environ.get("PP_PETITPLANET_EXE")
    if explicit:
        return os.path.normcase(os.path.abspath(explicit))
    game_dir = os.environ.get("PP_GAME_DIR")
    if game_dir:
        return os.path.normcase(os.path.abspath(os.path.join(game_dir, "PetitPlanet.exe")))
    return None


def _candidate_identities():
    try:
        out = subprocess.run(
            ["tasklist", "/FI", "IMAGENAME eq PetitPlanet.exe", "/FO", "CSV", "/NH"],
            capture_output=True, text=True, errors="replace", timeout=8).stdout
    except Exception:
        out = ""
    pids = []
    for line in out.splitlines():
        parts = [p.strip('"') for p in line.split('","')]
        if len(parts) > 1 and parts[0].lower() == IMAGE_NAME:
            try:
                pids.append(int(parts[1]))
            except ValueError:
                pass
    seen = set()
    result = []
    for pid in pids:
        if pid in seen:
            continue
        seen.add(pid)
        ident = process_identity(pid)
        if not ident:
            continue
        if os.path.basename(ident["image_path"]).lower() != IMAGE_NAME:
            continue
        result.append(ident)
    return result


def find_game_process():
    """Choose one validated game process or fail instead of guessing.

    Priority: the process owning the visible 星布谷地 window, then an explicitly
    configured PP_PETITPLANET_EXE/PP_GAME_DIR path, then the only candidate.
    Multiple unrelated instances are reported as an error, not silently reduced
    to the first tasklist row.
    """
    candidates = _candidate_identities()
    if not candidates:
        # The window can still identify a process that tasklist cannot enumerate.
        wp = _window_pid()
        ident = process_identity(wp) if wp else None
        if ident and os.path.basename(ident["image_path"]).lower() == IMAGE_NAME:
            return ident
        raise GameProcessError("PetitPlanet.exe is not running")

    window_pid = _window_pid()
    if window_pid:
        for ident in candidates:
            if ident["pid"] == window_pid:
                return ident

    expected = _expected_image_path()
    if expected:
        matches = [c for c in candidates if c["image_path"] == expected]
        if len(matches) == 1:
            return matches[0]
        if len(matches) > 1:
            raise GameProcessError(
                "Multiple PetitPlanet.exe processes match the configured path; "
                "close the extra instance before capturing")

    if len(candidates) == 1:
        return candidates[0]
    raise GameProcessError(
        "Multiple PetitPlanet.exe processes are running and the game window "
        "could not identify the active one; close the extra instance or set "
        "PP_PETITPLANET_EXE to the intended full path")


def current_game_identity():
    return find_game_process()


def identity_matches(snap_identity, expected):
    if not snap_identity or not expected:
        return False
    return (snap_identity.get("pid") == expected.get("pid") and
            os.path.normcase(snap_identity.get("image_path", "")) == os.path.normcase(expected.get("image_path", "")) and
            snap_identity.get("create_time") == expected.get("create_time"))


if __name__ == "__main__":
    ident = find_game_process()
    print(ident)
