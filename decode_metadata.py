"""Read the game's IL2CPP global-metadata.dat without a hardcoded install path.

The game can be installed anywhere. runtime_reader sets a hint from the
running process's GameAssembly.dll path; if that is unavailable, this module
also tries PP_GLOBAL_METADATA, PP_GAME_DIR, the game exe obtained from the
running process, and a few conventional relative locations.
"""
import csv
import ctypes
import json
import os
import re
import struct
import subprocess
from pathlib import Path
from ctypes import wintypes

MASK = (1 << 64) - 1
OUT = Path(__file__).resolve().parent / 'state' / 'metadata-debug'

_DATA = None
_DATA_PATH = None
_HINT = None
_CHECKED = []


def _candidate_metadata_paths(root):
    """Yield conventional global-metadata.dat locations under a game root."""
    root = Path(root)
    roots = [root]
    if root.is_file() or root.name.lower() in ('gameassembly.dll', 'petitplanet.exe'):
        roots = [root.parent, root.parent.parent]
    elif root.name.lower() in ('petitplanet_data', 'managed'):
        roots = [root, root.parent]
    for r in roots:
        yield r / 'PetitPlanet_Data' / 'il2cpp_data' / 'Metadata' / 'global-metadata.dat'
        yield r / 'il2cpp_data' / 'Metadata' / 'global-metadata.dat'
        if r.name.lower() == 'petitplanet_data':
            yield r / 'il2cpp_data' / 'Metadata' / 'global-metadata.dat'


def _running_game_exe():
    """Return the validated running PetitPlanet.exe path, if readable."""
    try:
        from game_process import find_game_process
        return find_game_process().get("image_path")
    except Exception:
        return None


def _find_metadata_path():
    global _CHECKED
    checked = []

    def add(candidates):
        for c in candidates:
            c = Path(c)
            checked.append(str(c))
            if c.is_file():
                return c
        return None

    env_metadata = os.environ.get('PP_GLOBAL_METADATA')
    if env_metadata:
        found = add([env_metadata])
        if found:
            _CHECKED = checked
            return found

    env_game = os.environ.get('PP_GAME_DIR')
    if env_game:
        found = add(_candidate_metadata_paths(env_game))
        if found:
            _CHECKED = checked
            return found

    if _HINT:
        found = add(_candidate_metadata_paths(_HINT))
        if found:
            _CHECKED = checked
            return found

    exe = _running_game_exe()
    if exe:
        found = add(_candidate_metadata_paths(exe))
        if found:
            _CHECKED = checked
            return found

    _CHECKED = checked
    return None


def ensure_data():
    """Load global-metadata.dat on demand and keep it in memory."""
    global _DATA, _DATA_PATH
    if _DATA is not None:
        return _DATA
    path = _find_metadata_path()
    if path is None:
        checked = '\n'.join('  ' + p for p in _CHECKED[-12:])
        raise RuntimeError(
            'global-metadata.dat not found. Start the game, or set '
            'PP_GAME_DIR to the folder containing PetitPlanet.exe (or set '
            'PP_GLOBAL_METADATA to the .dat file). Checked:\n' + checked)
    _DATA = path.read_bytes()
    _DATA_PATH = path
    return _DATA


def set_metadata_hint(path):
    """Set a GameAssembly.dll / exe / game-root path hint from the caller."""
    global _HINT, _DATA, _DATA_PATH, _CHECKED
    if not path:
        return
    p = str(Path(path))
    if p != _HINT:
        _HINT = p
        _DATA = None
        _DATA_PATH = None
        _CHECKED = []


def metadata_path():
    ensure_data()
    return _DATA_PATH


def u32(p):
    return struct.unpack_from('<I', ensure_data(), p)[0]


def u64(p):
    return struct.unpack_from('<Q', ensure_data(), p)[0]


def u16(p):
    return struct.unpack_from('<H', ensure_data(), p)[0]


def decoded_string(s):
    data = ensure_data()
    s &= MASK
    if s == 0xffffffff or s >> 63:
        return ''
    n = (s >> 24) & 255
    offset = 0x169fe8 + (s & 0xffffff)
    if offset + (n + 7) // 8 * 8 > len(data):
        raise ValueError('string bounds')
    seed = ((s >> 32) ^ s) & 0xffffffff
    out = bytearray()
    for i in range((n + 7) // 8):
        v = (seed * 0x72CCD3F03E390400) & MASK
        v ^= 0x011D229A740608E4
        v = (v * 0xAAC63EBF49472B80) & MASK
        v = (v + (0x542FD7FD5AA82566 if i == 0 else 0x6DF5343A9F85232F)) & MASK
        out.extend(struct.pack('<Q', u64(offset + 8 * i) ^ v))
        seed = (seed + 0x44DCFDC9) & 0xffffffff
    return bytes(out[:n]).decode('utf8')


def typeinfo(i):
    ensure_data()
    p = 0x3251d84 + i * 92
    name = decoded_string(u64(p + 0x34) ^ 0x76BEE8EE15420ED5)
    ns = decoded_string((u64(p + 0x0c) + 0xC414C49392B74D9A) & MASK)
    return dict(type_index=i, name=name, namespace=ns, metadata_offset=hex(p))


if __name__ == '__main__':
    rows = []
    errors = []
    for i in range(0xf156):
        try:
            rows.append(typeinfo(i))
        except Exception as e:
            errors.append(dict(type_index=i, error=str(e)))
    OUT.mkdir(parents=True, exist_ok=True)
    with open(OUT / 'decoded-types.csv', 'w', encoding='utf-8-sig', newline='') as f:
        w = csv.DictWriter(f, fieldnames=['type_index', 'namespace', 'name', 'metadata_offset'])
        w.writeheader()
        w.writerows(rows)
    selected = [x for x in rows if re.search(
        'Avatar|Player|Entity|Transform|Mango|Gather|Plant|Mineral|Stamina|Terrain|Scene|Fruit|Tree',
        x['name'], re.I)]
    json.dump(selected, open(OUT / 'position-related-types.json', 'w', encoding='utf8'),
              ensure_ascii=False, indent=2)
    json.dump(dict(decoded=len(rows), errors=errors),
              open(OUT / 'metadata-decode-status.json', 'w', encoding='utf8'),
              ensure_ascii=False, indent=2)
    print(json.dumps(dict(metadata=str(metadata_path()), decoded=len(rows),
                          errors=errors[:5], interesting_count=len(selected)),
                     ensure_ascii=False, indent=2))
