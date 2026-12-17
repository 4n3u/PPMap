"""Local map UI with external PSS snapshot capture (no injection)."""
import json
import os
import shutil
import sys
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

HERE = os.path.dirname(os.path.abspath(__file__))
STATE = os.path.join(HERE, "state")
LIVE = os.path.join(STATE, "live-latest.json")
TERRAIN = os.path.join(STATE, "terrain.json")
STARS = os.path.join(STATE, "star_map.json")
QUALITY = os.path.join(STATE, "quality_by_name.json")
PAGE = os.path.join(HERE, "snapshot_view.html")
CONFIG = os.path.join(STATE, "config.json")

_busy = False
_stopping = False
_lock = threading.Lock()
_last_ok = 0.0
_last_error = ""


def clear_all_caches():
    """Called on every Stop Service. Keep the shipped name/quality tables,
    remove every account/map capture cache, and restore terrain.json to its
    names-only baseline."""
    global _last_ok, _last_error
    terrain_base = {}
    try:
        with open(TERRAIN, encoding="utf-8-sig") as f:
            old = json.load(f)
        if isinstance(old, dict):
            terrain_base = {k: old[k] for k in
                            ("names", "names_by_config",
                             "official_names_by_config",
                             "official_names_by_stem") if k in old}
    except Exception:
        pass

    for name in ("live-latest.json", "live-timeline.jsonl",
                 "discovery.json", "pointers.json", "entity-pointers.json",
                 "codex_objects.json", "terrain_identity.json", "config.json",
                 "terrain_bg.png"):
        try:
            os.remove(os.path.join(STATE, name))
        except OSError:
            pass
    for name in ("terrain-live", "terrain_live"):
        try:
            shutil.rmtree(os.path.join(STATE, name))
        except OSError:
            pass

    try:
        os.makedirs(STATE, exist_ok=True)
        with open(TERRAIN, "w", encoding="utf8") as f:
            json.dump(terrain_base, f, ensure_ascii=False)
        with open(STARS, "w", encoding="utf8") as f:
            json.dump({}, f)
    except Exception:
        pass
    _last_ok = 0.0
    _last_error = ""


def get_player_uid():
    try:
        uid = int(os.environ.get("PP_PLAYER_UID") or 0)
        if uid > 0:
            return uid
    except ValueError:
        pass
    try:
        with open(CONFIG, encoding="utf-8-sig") as f:
            return int(json.load(f).get("player_uid") or 0)
    except Exception:
        return 0


def status():
    return {"ok": True, "monitoring": os.path.exists(LIVE),
            "capturing": _busy, "last_capture": _last_ok or None,
            "last_error": _last_error or None,
            "uid_configured": bool(get_player_uid())}


def capture_now(refresh_terrain=False):
    global _busy, _last_ok, _last_error
    with _lock:
        if _stopping:
            return {"ok": False, "error": "service_stopping"}
        if _busy:
            return {"ok": False, "error": "capture_in_progress"}
        _busy = True
    try:
        import snapshot_collect
        # snapshot_collect.capture discovers/reads only; no game input/inject.
        st = snapshot_collect.capture(refresh_terrain=refresh_terrain)
        _last_ok = time.time()
        _last_error = ""
        # Return the complete captured state: the page applies it directly and
        # no longer polls /api/live for new frames.
        return {"ok": True, "state": st}
    except Exception as e:
        _last_error = f"{type(e).__name__}: {e}"
        return {"ok": False, "error": _last_error}
    finally:
        _busy = False


class Handler(BaseHTTPRequestHandler):
    def _send(self, code, body, mime):
        self.send_response(code)
        self.send_header("Content-Type", mime)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(body)

    def _json(self, code, obj):
        self._send(code, json.dumps(obj, ensure_ascii=False).encode("utf8"),
                  "application/json; charset=utf-8")

    def _file(self, fp, mime):
        try:
            with open(fp, "rb") as f:
                self._send(200, f.read(), mime)
        except OSError:
            self._json(404, {"ok": False, "error": "not_found"})

    def do_GET(self):
        path = self.path.split("?", 1)[0]
        try:
            if path in ("/", "/index.html", "/snapshot_view.html"):
                self._file(PAGE, "text/html; charset=utf-8")
                return
            if path == "/api/live":
                self._file(LIVE, "application/json; charset=utf-8")
                return
            if path == "/api/terrain":
                self._file(TERRAIN, "application/json; charset=utf-8")
                return
            if path == "/api/stars":
                self._file(STARS, "application/json; charset=utf-8")
                return
            if path == "/api/quality":
                self._file(QUALITY, "application/json; charset=utf-8")
                return
            if path in ("/api/health", "/api/monitor/status", "/api/snapshot/status"):
                self._json(200, status())
                return
            if path.startswith("/map-assets/"):
                rel = path[len("/map-assets/"):]
                root = os.path.join(HERE, "map-assets")
                fp = os.path.normpath(os.path.join(root, rel))
                ext = os.path.splitext(fp)[1].lower()
                allowed = {".png", ".webp", ".jpg", ".jpeg", ".json", ".js",
                           ".html", ".css", ".woff2", ".ttf", ".otf"}
                if (ext not in allowed or not fp.startswith(root + os.sep)
                        or ".." in rel.split("/") or not os.path.isfile(fp)):
                    self._json(404, {"ok": False, "error": "not_found"})
                    return
                mime = {".png": "image/png", ".webp": "image/webp",
                        ".jpg": "image/jpeg", ".jpeg": "image/jpeg",
                        ".json": "application/json; charset=utf-8",
                        ".js": "text/javascript; charset=utf-8",
                        ".html": "text/html; charset=utf-8",
                        ".css": "text/css; charset=utf-8",
                        ".woff2": "font/woff2", ".ttf": "font/ttf",
                        ".otf": "font/otf"}[ext]
                self._file(fp, mime)
                return
            if path.startswith("/icons/"):
                name = os.path.basename(path[len("/icons/"):])
                ext = os.path.splitext(name)[1].lower()
                if ext not in (".png", ".webp", ".jpg", ".jpeg", ".json"):
                    self._json(404, {"ok": False, "error": "not_found"})
                    return
                fp = os.path.join(HERE, "icons", name)
                mime = {".png": "image/png", ".webp": "image/webp",
                        ".jpg": "image/jpeg", ".jpeg": "image/jpeg",
                        ".json": "application/json; charset=utf-8"}[ext]
                self._file(fp, mime)
                return
            self._json(404, {"ok": False, "error": "not_found"})
        except Exception as exc:
            self._json(500, {"ok": False, "error": str(exc)})

    def do_POST(self):
        path = self.path.split("?", 1)[0]
        try:
            if path == "/api/snapshot/capture":
                from urllib.parse import urlparse, parse_qs
                qs = parse_qs(urlparse(self.path).query)
                refresh = qs.get("terrain", ["0"])[0] == "1"
                r = capture_now(refresh_terrain=refresh)
                self._json(200 if r.get("ok") else 500, r)
                return
            if path == "/api/shutdown":
                # Local-only stop control. The custom header prevents a random
                # cross-origin page from stopping the local server via a
                # simple no-preflight POST. Every stop clears all capture
                # caches before the process exits.
                if self.headers.get("X-PetitPlanet-Stop") != "1":
                    self._json(403, {"ok": False, "error": "forbidden"})
                    return
                global _stopping
                _stopping = True
                deadline = time.time() + 12
                while _busy and time.time() < deadline:
                    time.sleep(0.1)
                clear_all_caches()
                self._json(200, {"ok": True, "stopping": True, "cache_cleared": True})
                threading.Timer(0.35, lambda: os._exit(0)).start()
                return
            if path == "/api/config/player_uid":
                n = int(self.headers.get("Content-Length") or 0)
                raw = self.rfile.read(n) if 0 < n < 4096 else b"{}"
                body = json.loads(raw.decode("utf8") or "{}")
                uid = int(body.get("player_uid") or 0)
                if uid <= 0:
                    self._json(400, {"ok": False, "error": "invalid_player_uid"})
                    return
                os.makedirs(STATE, exist_ok=True)
                with open(CONFIG, "w", encoding="utf8") as f:
                    json.dump({"player_uid": uid}, f)
                self._json(200, status())
                return
            self._json(404, {"ok": False, "error": "not_found"})
        except Exception as exc:
            self._json(500, {"ok": False, "error": str(exc)})

    def log_message(self, fmt, *args):
        pass


if __name__ == "__main__":
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 8791
    print(f"PetitPlanet snapshot map: http://127.0.0.1:{port}/", flush=True)
    ThreadingHTTPServer(("127.0.0.1", port), Handler).serve_forever()
