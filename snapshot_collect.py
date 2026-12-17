"""One-shot external PSS snapshot capture for the map page.

No DLL injection and no bridge: PssCaptureSnapshot copies the game process,
then the existing IL2CPP reader parses the copy.
"""
import json
import os
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

from snapshot import Snapshot
import live_collector


class BridgeAdapter:
    """Minimal read-only bridge compatible with Collector's batch reads."""

    def __init__(self, snap):
        self.snap = snap

    def read(self, addr, size):
        return self.snap.read(addr, size)

    def close(self):
        return None

    def read_many(self, requests, timeout=3.0, strict=True):
        out = []
        for addr, size in requests:
            try:
                out.append(self.snap.read(addr, size))
            except Exception:
                if strict:
                    raise
                out.append(None)
        return out


def current_game_pid():
    out = subprocess.run(
        ["tasklist", "/FI", "IMAGENAME eq PetitPlanet.exe", "/FO", "CSV", "/NH"],
        capture_output=True, text=True, errors="replace").stdout
    for line in out.splitlines():
        parts = [p.strip('"') for p in line.split('","')]
        if len(parts) > 1 and parts[0].lower() == "petitplanet.exe":
            try:
                return int(parts[1])
            except ValueError:
                pass
    # Some launch contexts can see the game window but not its process via
    # tasklist. The window title still gives us the correct PID.
    try:
        import ctypes
        from ctypes import wintypes
        user32 = ctypes.windll.user32
        user32.FindWindowW.restype = wintypes.HWND
        user32.FindWindowW.argtypes = [wintypes.LPCWSTR, wintypes.LPCWSTR]
        hwnd = user32.FindWindowW(None, "星布谷地")
        if hwnd:
            pid = wintypes.DWORD()
            user32.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
            if pid.value:
                return int(pid.value)
    except Exception:
        pass
    return None


def configured_uid():
    """World discovery needs the player UID after a game restart. The server
    process may not inherit PP_PLAYER_UID, so fall back to state/config.json."""
    try:
        uid = int(os.environ.get("PP_PLAYER_UID") or 0)
        if uid > 0:
            return uid
    except ValueError:
        pass
    try:
        with open(os.path.join(HERE, "state", "config.json"), encoding="utf-8-sig") as f:
            return int(json.load(f).get("player_uid") or 0)
    except Exception:
        return 0


def _terrain_identity(col):
    """Cheap world identity: EntityManagerCore/PlayerSyncData change when the
    player enters a different map instance. No terrain arrays are read."""
    if col is None:
        return {}
    return {
        "core": hex(int(getattr(col, "core", 0) or 0)),
        "sync": hex(int(getattr(col, "sync", 0) or 0)),
        "player_guid": str(getattr(col, "player_guid", "") or ""),
    }


def _read_json(path):
    try:
        with open(path, encoding="utf8") as f:
            return json.load(f)
    except Exception:
        return {}


def capture(pid=None, refresh_terrain=False):
    if pid is None:
        pid = current_game_pid()
    if pid is None:
        raise RuntimeError("PetitPlanet.exe is not running")
    from snapshot import Snapshot as _Snapshot
    with _Snapshot(pid=pid, manual_once=True) as snap:
        snap.bridge = BridgeAdapter(snap)
        snap.close = lambda: None  # Collector.run closes its source; context frees PSS
        old_connect = live_collector.connect
        try:
            live_collector.connect = lambda: snap
            col = live_collector.Collector(
                rate=20.0, write_hz=1000.0, duration=0.35,
                uid=configured_uid() or None, skip_aux=True)
            # Discovery/camera/fishing scans happen inside __init__ and can take
            # longer than the capture loop duration; restart the clock now.
            col.start = time.perf_counter()
            col.run()
            # Refresh the player's Codex unlock state in the same PSS snapshot.
            # First capture after a game restart caches CodexData object
            # addresses; every later capture re-reads their current maxStars.
            try:
                import codex_collector
                codex_collector.collect(snap, pid=pid)
            except Exception as ce:
                print("codex_refresh_failed", type(ce).__name__, ce, flush=True)
            # Terrain rebuild is the slow part of a capture (full TGrid extract
            # + 40k-cell image rebuild). Terrain is static, so reuse the cached
            # terrain by default; set PP_REFRESH_TERRAIN=1 when the map changes.
            terrain_path = os.path.join(HERE, "state", "terrain.json")
            terrain_identity_path = os.path.join(HERE, "state", "terrain_identity.json")
            identity = _terrain_identity(col)
            old_identity = _read_json(terrain_identity_path)
            changed = bool(identity) and identity != old_identity
            # Manual/API force, missing files, or a different map instance.
            if (refresh_terrain or os.environ.get("PP_REFRESH_TERRAIN") == "1"
                    or not os.path.exists(terrain_path) or changed):
                try:
                    import world_ops
                    if world_ops.extract_terrain(snap, col.r):
                        import build_terrain_height
                        build_terrain_height.main()
                        with open(terrain_identity_path, "w", encoding="utf8") as f:
                            json.dump(identity, f, ensure_ascii=False, separators=(",", ":"))
                        print("terrain_refreshed", "map_changed" if changed else "forced",
                              identity.get("core", ""), flush=True)
                except Exception as te:
                    print("terrain_refresh_failed", type(te).__name__, te, flush=True)
            st = col.latest_state
            if not st:
                raise RuntimeError("snapshot produced no state")
            # Drop the four noisy buckets from the persisted live state. The
            # page already ignores them; omitting them shrinks the JSON and
            # avoids parsing/transfer work on every snapshot.
            ignored_kinds = {"other", "unknown", "mesh", "scene"}
            if isinstance(st.get("entities"), list):
                st["entities"] = [
                    e for e in st["entities"]
                    if e.get("category") not in ignored_kinds
                ]
            # The run loop may exit on duration before its write tick; persist
            # the captured state explicitly so the page can load it.
            with open(os.path.join(HERE, "state", "live-latest.json"),
                      "w", encoding="utf8") as f:
                json.dump(st, f, ensure_ascii=False, separators=(",", ":"))
            # Rotate the live sampling history: it is diagnostic only, but
            # grows without bound (tens of MB) and makes each capture/file
            # scan heavier. Keep about the latest 1MB / 2000 lines.
            try:
                hist = os.path.join(HERE, "state", "live-timeline.jsonl")
                if os.path.exists(hist) and os.path.getsize(hist) > 2_500_000:
                    with open(hist, "rb") as f:
                        f.seek(-1_000_000, os.SEEK_END)
                        tail = f.read()
                    cut = tail.find(b"\n")
                    if cut >= 0:
                        tail = tail[cut + 1:]
                    tmp = hist + ".trim"
                    with open(tmp, "wb") as f:
                        f.write(tail)
                    os.replace(tmp, hist)
            except Exception as he:
                print("history_trim_failed", type(he).__name__, he, flush=True)
            return st
        finally:
            live_collector.connect = old_connect


if __name__ == "__main__":
    t0 = time.time()
    try:
        st = capture(pid=int(sys.argv[1]) if len(sys.argv) > 1 else None)
        print("captured", st.get("captured_at"), "entities", len(st.get("entities", [])),
              "player", (st.get("player") or {}).get("grid_xy"),
              "seconds", round(time.time() - t0, 2), flush=True)
    except Exception as e:
        print("capture_failed", type(e).__name__, e, flush=True)
        raise
