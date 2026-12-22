use crate::reader::{Il2CppReader, ProcessMemory, type_idx};
use anyhow::{Result, bail};
use ppmap_core::{
    CodexCaptureResult, CodexMap, MAX_CODEX_STARS, OmnidexEntry, OmnidexMap, ProcessIdentity,
};
use std::time::Instant;

const OFF_DETAIL: u64 = 0x20;
const OFF_DETAIL_CASE: u64 = 0x34;
const OFF_OBTAINED: u64 = 0x44;
const OFF_ID: u64 = 0x48;
const OFF_UNLOCK_TIME: u64 = 0x50;
const OFF_MAX_STARS: u64 = 0x54;

struct RawCodexRow {
    id: u32,
    detail_case: u32,
    unlocked: bool,
    stars: u8,
    obtained: u32,
    is_creature: bool,
}

pub fn collect_codex<M: ProcessMemory>(
    reader: &Il2CppReader<'_, M>,
    identity: Option<ProcessIdentity>,
    cached_addresses: Option<&[u64]>,
    uid: u64,
) -> Result<CodexCaptureResult> {
    let t0 = Instant::now();
    let mem = reader.mem;
    let klass = reader.klass(type_idx::CODEX_DATA);
    if klass == 0 {
        bail!("CodexData class not found");
    }
    let creature_klass = reader.klass(type_idx::CODEX_CREATURE_DATA);

    let (mut entries, mut omnidex, mut bad, mut creatures, mut addrs) =
        if let Some(cached) = cached_addresses
            && !cached.is_empty()
        {
            let (e, o, b, c) = read_all(mem, klass, creature_klass, cached);
            (e, o, b, c, cached.to_vec())
        } else {
            let found = mem
                .scan_heap_classes(&[klass])?
                .remove(&klass)
                .unwrap_or_default();
            let (e, o, b, c) = read_all(mem, klass, creature_klass, &found);
            (e, o, b, c, found)
        };

    if bad > 0 && bad > (addrs.len() / 50).max(2) && cached_addresses.is_some() {
        addrs = mem
            .scan_heap_classes(&[klass])?
            .remove(&klass)
            .unwrap_or_default();
        let (e, o, b, c) = read_all(mem, klass, creature_klass, &addrs);
        entries = e;
        omnidex = o;
        bad = b;
        creatures = c;
    }
    let _ = bad;

    Ok(CodexCaptureResult {
        uid,
        identity,
        entries,
        omnidex,
        total_creatures: creatures,
        object_addresses: addrs,
        elapsed_ms: t0.elapsed().as_millis() as u64,
    })
}

fn read_all<M: ProcessMemory>(
    mem: &M,
    klass: u64,
    creature_klass: u64,
    addresses: &[u64],
) -> (CodexMap, OmnidexMap, usize, usize) {
    let mut out = CodexMap::new();
    let mut omni = OmnidexMap::new();
    let mut bad = 0usize;
    let mut creatures = 0usize;
    for &addr in addresses {
        match read_entry(mem, addr, klass, creature_klass) {
            Ok(Some(row)) => {
                if row.is_creature {
                    creatures += 1;
                    if row.stars <= MAX_CODEX_STARS {
                        out.entry(row.id)
                            .and_modify(|s| {
                                if row.stars > *s {
                                    *s = row.stars;
                                }
                            })
                            .or_insert(row.stars);
                    }
                }
                if matches!(row.detail_case, 1000 | 1001 | 1003..=1009) {
                    let stars = if row.stars <= MAX_CODEX_STARS {
                        row.stars
                    } else {
                        0
                    };
                    omni.entry(row.id)
                        .and_modify(|cur| {
                            cur.detail_case = row.detail_case;
                            cur.unlocked |= row.unlocked;
                            cur.stars = cur.stars.max(stars);
                            cur.obtained = cur.obtained.max(row.obtained);
                        })
                        .or_insert(OmnidexEntry {
                            detail_case: row.detail_case,
                            unlocked: row.unlocked,
                            stars,
                            obtained: row.obtained,
                        });
                }
            }
            Ok(None) => {}
            Err(_) => bad += 1,
        }
    }
    (out, omni, bad, creatures)
}

fn read_entry<M: ProcessMemory>(
    mem: &M,
    addr: u64,
    klass: u64,
    creature_klass: u64,
) -> Result<Option<RawCodexRow>> {
    let b = mem.read_bytes(addr, 0x58)?;
    let obj_k = u64::from_le_bytes(b[0..8].try_into().unwrap());
    if obj_k != klass {
        bail!("stale CodexData object");
    }
    let cid = u32::from_le_bytes(b[OFF_ID as usize..OFF_ID as usize + 4].try_into().unwrap());
    if cid == 0 {
        bail!("empty CodexData id");
    }
    let detail_case = u32::from_le_bytes(
        b[OFF_DETAIL_CASE as usize..OFF_DETAIL_CASE as usize + 4]
            .try_into()
            .unwrap(),
    );
    let obtained = u32::from_le_bytes(
        b[OFF_OBTAINED as usize..OFF_OBTAINED as usize + 4]
            .try_into()
            .unwrap(),
    );
    let unlock_time = u64::from_le_bytes(
        b[OFF_UNLOCK_TIME as usize..OFF_UNLOCK_TIME as usize + 8]
            .try_into()
            .unwrap(),
    );
    let detail = u64::from_le_bytes(
        b[OFF_DETAIL as usize..OFF_DETAIL as usize + 8]
            .try_into()
            .unwrap(),
    );
    let is_creature = detail_case == 1000
        || (detail != 0 && mem.u64(detail).unwrap_or(0) == creature_klass);
    let stars = if is_creature && detail != 0 && mem.u64(detail).unwrap_or(0) == creature_klass {
        mem.u32(detail + OFF_MAX_STARS).unwrap_or(0) as u8
    } else {
        0
    };
    let unlocked = unlock_time > 0 || (is_creature && stars > 0);

    Ok(Some(RawCodexRow {
        id: cid,
        detail_case,
        unlocked,
        stars,
        obtained,
        is_creature,
    }))
}
