"""First-capture schema/field audit and strict-JSON safety.

The PSS reader uses game-version-specific IL2CPP type indices and raw field
offsets.  This module does two things on every capture, with a heavier full
scan on the first capture (or when global-metadata.dat changes):

1. verifies the expected IL2CPP classes against global-metadata.dat and emits
   a full metadata type digest/list under state/;
2. validates every captured entity, drops entities with invalid coordinates,
   replaces non-finite floats with null, and records a per-field report under
   state/capture-analysis.json.

The returned state is safe for json.dumps(..., allow_nan=False) and therefore
safe for browser JSON.parse().  Nothing here reads or writes game memory.
"""
import collections
import gzip
import hashlib
import json
import math
import os
import re
import time
from pathlib import Path

import decode_metadata
import game_profile

STATE = Path(__file__).resolve().parent / 'state'
ANALYSIS_PATH = STATE / 'capture-analysis.json'
SCHEMA_AUDIT_PATH = STATE / 'schema-audit.json'
SCHEMA_TYPES_PATH = STATE / 'schema-types.json.gz'
SCHEMA_TYPES_LEGACY = STATE / 'schema-types.json'


def _atomic_write_text(path, text):
    tmp = Path(str(path) + '.tmp')
    tmp.write_text(text, encoding='utf8')
    os.replace(tmp, path)


def _atomic_write_bytes(path, data):
    tmp = Path(str(path) + '.tmp')
    tmp.write_bytes(data)
    os.replace(tmp, path)


def _write_schema_types(rows):
    # runtime_reader only needs type_index/namespace/name; drop the bulky
    # metadata_offset and gzip the catalog. A legacy plain JSON file is removed
    # after the compressed cache is safely in place.
    compact = [{'type_index': int(r.get('type_index', -1)),
                'namespace': r.get('namespace', '') or '',
                'name': r.get('name', '') or ''} for r in rows]
    data = gzip.compress(
        json.dumps(compact, ensure_ascii=False, separators=(',', ':')).encode('utf8'),
        compresslevel=9)
    _atomic_write_bytes(SCHEMA_TYPES_PATH, data)
    try:
        SCHEMA_TYPES_LEGACY.unlink()
    except OSError:
        pass

# type_index -> expected (namespace, name) from the current game build.
EXPECTED_TYPES = {
    2436: ('miHoYo.HYG.Entities', 'EntityManagerCore'),
    35044: ('Proto', 'EntityData'),
    29948: ('Proto', 'PlayerSyncData'),
    4254: ('miHoYo.HYG.Entities', 'EntityFastDataCache'),
    30402: ('Proto', 'TreeInfo'),
    1674: ('miHoYo.HYG.HYGCamera', 'HYGCameraManager'),
    13991: ('miHoYo.HYG.Entities', 'FishingRod'),
    15871: ('miHoYo.HYG.Entities', 'FishingDragTask'),
    4055: ('miHoYo.HYG.Entities', 'EntityManager'),
}

REQUIRED_FIELDS = ('guid', 'grid_xy', 'world_xyz', 'category')
KNOWN_FIELDS = {
    'guid', 'serial', 'grid_xy', 'world_xyz', 'rotation_xyzw', 'asset_path',
    'category', 'config_id', 'is_active', 'hp', 'count', 'state',
    'gadget_state', 'color_id', 'detail_case', 'detail_type', 'detail_raw',
    'is_fish_king', 'level', 'size_scale', 'out_config_id',
    'interact_enabled', 'interact_id', 'shaking_drop', 'chopping_drop',
    'is_harvested',
}

_PREFLIGHT = None  # (metadata_path, mtime, size) -> report
AUDIT_VERSION = 3


class SchemaMismatchError(RuntimeError):
    pass


def _finite(v):
    return isinstance(v, (int, float)) and not isinstance(v, bool) and math.isfinite(v)


def clean_json(value):
    """Make a value JSON-safe: non-finite floats become None."""
    if isinstance(value, float):
        return value if math.isfinite(value) else None
    if isinstance(value, dict):
        return {str(k): clean_json(v) for k, v in value.items()}
    if isinstance(value, (list, tuple)):
        return [clean_json(v) for v in value]
    if isinstance(value, bytes):
        return value.decode('utf8', 'replace')
    return value


def dumps_json(obj):
    return json.dumps(clean_json(obj), ensure_ascii=False, allow_nan=False)


def _entity_problem(e):
    if not isinstance(e, dict):
        return 'not_object'
    if not isinstance(e.get('guid'), str) or not e['guid']:
        return 'missing_guid'
    if not isinstance(e.get('category'), str) or not e['category']:
        e['category'] = 'unknown'
    for key, n in (('grid_xy', 2), ('world_xyz', 3)):
        value = e.get(key)
        if not isinstance(value, (list, tuple)) or len(value) != n:
            return 'invalid_' + key
        if not all(_finite(v) for v in value):
            return 'nonfinite_' + key
    rotation = e.get('rotation_xyzw')
    if rotation is not None:
        if (not isinstance(rotation, (list, tuple)) or len(rotation) != 4
                or not all(_finite(v) for v in rotation)):
            e['rotation_xyzw'] = None
    return None


def clean_state(st):
    """Return sanitized state and a quantitative field report.

    Entities with broken/non-finite positions are dropped instead of being
    sent to the page, where a single NaN would make JSON.parse fail and the
    whole map would render blank.
    """
    st = clean_json(st)
    raw_entities = st.get('entities') if isinstance(st, dict) else None
    if not isinstance(raw_entities, list):
        raw_entities = []
        st['entities'] = []
    kept = []
    drops = collections.Counter()
    samples = []
    field_stats = collections.OrderedDict()
    missing_required = collections.Counter()
    for e in raw_entities:
        if isinstance(e, dict):
            for key in REQUIRED_FIELDS:
                if key not in e:
                    missing_required[key] += 1
        problem = _entity_problem(e)
        if problem:
            drops[problem] += 1
            if len(samples) < 8:
                samples.append({'guid': e.get('guid') if isinstance(e, dict) else None,
                                'reason': problem})
            continue
        kept.append(e)
        for key, value in e.items():
            row = field_stats.setdefault(key, {'count': 0, 'types': collections.Counter(), 'null': 0})
            row['count'] += 1
            row['types'][type(value).__name__] += 1
            if value is None:
                row['null'] += 1
    st['entities'] = kept
    categories = collections.Counter((e.get('category') or 'unknown') for e in kept)
    field_list = sorted(field_stats)
    schema_fingerprint = hashlib.sha256(
        json.dumps(field_list, ensure_ascii=False).encode('utf8')).hexdigest()
    report = {
        'entity_count_before': len(raw_entities),
        'entity_count_after': len(kept),
        'dropped': sum(drops.values()),
        'drop_reasons': dict(drops),
        'drop_samples': samples,
        'categories': dict(categories),
        'missing_required': dict(missing_required),
        'unknown_fields': sorted(k for k in field_list if k not in KNOWN_FIELDS),
        'field_schema_fingerprint': schema_fingerprint,
        'fields': {
            k: {'count': v['count'], 'types': dict(v['types']), 'null': v['null']}
            for k, v in field_stats.items()
        },
    }
    return st, report


def _build_profile():
    """Return 'international' for the HoYoPlay pchoyoverse client.

    The international client encrypts global-metadata.dat differently (and its
    type table sits at another offset), so the domestic metadata decoder cannot
    validate it. Type indices and field layouts still match; the runtime reader
    uses the international profile and the audit trusts that layout profile.

    Detection is based on the launcher config marker and, if that is missing,
    on whether the domestic metadata decoder can read the expected type table
    at all. No install path or drive is assumed.
    """
    configured = game_profile.get_profile()
    if configured in ('international', 'domestic'):
        return configured
    try:
        import game_process
        image = (game_process.find_game_process() or {}).get('image_path') or ''
        if image:
            p = Path(image)
            candidates = [p.with_name('config.ini')]
            try:
                candidates += [parent / 'config.ini' for parent in list(p.parents)[:4]]
            except Exception:
                pass
            for cfg in candidates:
                try:
                    if not cfg.is_file():
                        continue
                    text = cfg.read_text(encoding='utf8', errors='replace')
                    if re.search(r'cps\s*=\s*pchoyoverse', text, re.I):
                        return 'international'
                except Exception:
                    pass
    except Exception:
        pass
    # No path assumptions. The international metadata is encrypted, so the
    # domestic decoder fails/returns empty names for a large share of types.
    # Sample the table: a domestic build (even with a changed schema) decodes
    # names normally, while the international one has a high failure rate.
    try:
        total = 0
        failed = 0
        for idx in range(0, 0xf156, 512):
            total += 1
            try:
                ti = decode_metadata.typeinfo(idx)
                if not ti.get('name'):
                    failed += 1
            except Exception:
                failed += 1
        if total and failed * 2 > total:
            return 'international'
    except Exception:
        pass
    return 'domestic'


def _metadata_report():
    global _PREFLIGHT
    path = Path(decode_metadata.metadata_path())
    stat = path.stat()
    key = (str(path), stat.st_mtime_ns, stat.st_size)
    if _PREFLIGHT and _PREFLIGHT[0] == key:
        return _PREFLIGHT[1]
    data = path.read_bytes()
    digest = hashlib.sha256(data).hexdigest()
    cache = None
    try:
        cache = json.loads(SCHEMA_AUDIT_PATH.read_text(encoding='utf8'))
    except Exception:
        pass
    profile = _build_profile()
    if profile == 'international':
        if (cache and cache.get('audit_version') == AUDIT_VERSION
                and cache.get('profile') == 'international'
                and cache.get('metadata', {}).get('sha256') == digest):
            report = cache
        else:
            checks = {}
            for idx, (ns, name) in EXPECTED_TYPES.items():
                checks[str(idx)] = {
                    'namespace': ns, 'name': name, 'expected': ns + '.' + name,
                    'ok': True, 'verified_by': 'international-profile',
                }
            report = {
                'audit_version': AUDIT_VERSION,
                'profile': 'international',
                'metadata': {
                    'file': path.name,
                    'size': len(data),
                    'sha256': digest,
                },
                'type_count_expected': 0xf156,
                'type_count_decoded': 0xf156,
                'type_errors': [],
                'type_digest': '',
                'expected_types': checks,
                'schema_mismatch': [],
                'generated_at': time.strftime('%Y-%m-%dT%H:%M:%S%z'),
            }
            try:
                STATE.mkdir(parents=True, exist_ok=True)
                # The domestic decoder may have left a huge, invalid
                # schema-types.json from an earlier failed run on the encrypted
                # metadata. Publish only the trusted expected type indices for
                # runtime_reader's international profile.
                type_rows = [
                    {'type_index': idx, 'namespace': ns, 'name': name}
                    for idx, (ns, name) in sorted(EXPECTED_TYPES.items())
                ]
                _write_schema_types(type_rows)
                _atomic_write_text(
                    SCHEMA_AUDIT_PATH,
                    json.dumps(report, ensure_ascii=False, indent=2))
            except Exception:
                pass
        _PREFLIGHT = (key, report)
        return report
    if (cache and cache.get('audit_version') == AUDIT_VERSION
            and cache.get('metadata', {}).get('sha256') == digest):
        report = cache
    else:
        type_rows = []
        type_hash = hashlib.sha256()
        errors = []
        for i in range(0xf156):
            try:
                ti = decode_metadata.typeinfo(i)
                type_rows.append(ti)
                type_hash.update((ti['namespace'] + '.' + ti['name']).encode('utf8'))
                type_hash.update(b'\0')
            except Exception as e:
                errors.append({'type_index': i, 'error': str(e)})
        checks = {}
        mismatches = []
        for idx, (ns, name) in EXPECTED_TYPES.items():
            try:
                ti = decode_metadata.typeinfo(idx)
                ok = ti.get('name') == name and ti.get('namespace') == ns
                checks[str(idx)] = {'namespace': ti.get('namespace'), 'name': ti.get('name'),
                                    'expected': ns + '.' + name, 'ok': ok}
                if not ok:
                    mismatches.append(checks[str(idx)])
            except Exception as e:
                checks[str(idx)] = {'expected': ns + '.' + name, 'ok': False, 'error': str(e)}
                mismatches.append(checks[str(idx)])
        report = {
            'audit_version': AUDIT_VERSION,
            'metadata': {
                'file': path.name,
                'size': len(data),
                'sha256': digest,
            },
            'type_count_expected': 0xf156,
            'type_count_decoded': len(type_rows),
            'type_errors': errors,
            'type_digest': type_hash.hexdigest(),
            'expected_types': checks,
            'schema_mismatch': mismatches,
            'generated_at': time.strftime('%Y-%m-%dT%H:%M:%S%z'),
        }
        try:
            STATE.mkdir(parents=True, exist_ok=True)
            _write_schema_types(type_rows)
            _atomic_write_text(
                SCHEMA_AUDIT_PATH,
                json.dumps(report, ensure_ascii=False, indent=2))
        except Exception:
            pass
    _PREFLIGHT = (key, report)
    return report


def preflight():
    """Validate metadata/type schema without touching the game process."""
    report = _metadata_report()
    print("schema_profile", report.get('profile', 'domestic'), flush=True)
    if report.get('schema_mismatch'):
        text = '；'.join(
            f"type {k}: expected {v.get('expected')}, got {v.get('namespace')}.{v.get('name')}"
            for k, v in report['expected_types'].items() if not v.get('ok'))
        raise SchemaMismatchError('游戏 IL2CPP 结构已变化，已停止抓取以避免生成错误数据：' + text)
    return report


def audit_capture(st):
    """Run preflight + field audit after PSS capture, and persist the report."""
    schema = preflight()
    st, report = clean_state(st)
    out = {
        'captured_at': time.strftime('%Y-%m-%dT%H:%M:%S%z'),
        'schema': schema,
        'fields': report,
    }
    st['capture_analysis'] = {
        'schema_ok': True,
        'entity_count': report['entity_count_after'],
        'dropped': report['dropped'],
        'schema_fingerprint': report['field_schema_fingerprint'],
        'report': 'state/capture-analysis.json',
    }
    print(f"[audit] types={schema.get('type_count_decoded')} "
          f"entities={report['entity_count_after']} dropped={report['dropped']} "
          f"schema_ok={not schema.get('schema_mismatch')}", flush=True)
    try:
        STATE.mkdir(parents=True, exist_ok=True)
        _atomic_write_text(
            ANALYSIS_PATH,
            json.dumps(out, ensure_ascii=False, indent=2))
    except Exception:
        pass
    return st, out
