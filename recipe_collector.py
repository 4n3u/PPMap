"""Read the player's cooking recipe state from a PSS snapshot (read-only)."""
import json, os, struct, time
from runtime_reader import Reader

COOK_MODULE_CLASS = 22877
STATE_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), "state", "recipe_state.json")


def _scan_instance(snap, target):
    for m in snap.regions():
        base = m.get("base", 0)
        size = m.get("size", 0)
        if not (0x70000000000 <= base < 0x80000000000):
            continue
        if m.get("state") != 0x1000 or (m.get("protect", 0) & 0x100):
            continue
        if (m.get("protect", 0) & 0xFF) not in (2, 4, 8):
            continue
        needle = struct.pack("<Q", target)
        for off in range(0, size, 8 * 1024 * 1024):
            try:
                data = snap.read(base + off, min(8 * 1024 * 1024, size - off))
            except Exception:
                continue
            pos = 0
            while True:
                i = data.find(needle, pos)
                if i < 0:
                    break
                pos = i + 8
                if (base + off + i) % 8 == 0:
                    return base + off + i
    return 0


def collect(snap, pid=None):
    r = Reader(snap)
    kp = r.klass(COOK_MODULE_CLASS)
    target = int(kp, 16) if isinstance(kp, str) else int(kp)
    addr = _scan_instance(snap, target)
    if not addr:
        raise RuntimeError("CookModule not found in the running game")
    raw = snap.read(addr, 0x120)
    proto = struct.unpack_from("<Q", raw, 0x68)[0]
    if not proto:
        raise RuntimeError("CookModule recipe dictionary is not available")
    dic = struct.unpack_from("<Q", snap.read(proto, 0x20), 0x10)[0]
    if not dic:
        raise RuntimeError("CookModule recipe dictionary is not available")
    d = snap.read(dic, 0x50)
    entries = struct.unpack_from("<Q", d, 0x18)[0]
    count = struct.unpack_from("<I", d, 0x20)[0]
    if not entries or count > 5000:
        raise RuntimeError("unexpected CookModule recipe dictionary")
    arr = snap.read(entries, 0x20 + count * 32)
    learned, ids = [], []
    for i in range(count):
        o = 0x20 + i * 32
        _hash, _next, key, value, _flag = struct.unpack_from("<iiI4xQQ", arr, o)
        if not value:
            continue
        b = snap.read(value, 0x80)
        rid = struct.unpack_from("<I", b, 0x68)[0]
        is_learned = bool(b[0x64])
        ids.append(rid)
        if is_learned:
            learned.append(rid)
    # Recipes are monotonic: keep every previously learned ID and add new ones.
    # The cache is cleared only via the explicit recipe-cache-clear action.
    try:
        with open(STATE_PATH, encoding="utf8") as f:
            cached = json.load(f)
        if isinstance(cached, dict):
            old = {int(x) for x in cached.get("learned", []) if str(x).isdigit()}
            learned = sorted(set(learned) | old)
    except (OSError, ValueError, TypeError):
        pass
    out = {
        "captured_at": int(time.time()),
        "total": len(ids),
        "learned_count": len(learned),
        "learned": sorted(learned),
        "all_ids": sorted(ids),
    }
    os.makedirs(os.path.dirname(STATE_PATH), exist_ok=True)
    tmp = STATE_PATH + ".tmp"
    with open(tmp, "w", encoding="utf8") as f:
        json.dump(out, f, ensure_ascii=False, separators=(",", ":"))
    os.replace(tmp, STATE_PATH)
    return out
