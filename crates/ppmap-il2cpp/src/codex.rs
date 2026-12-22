use crate::reader::{Il2CppReader, ProcessMemory, type_idx};
use anyhow::{Result, bail};
use ppmap_core::{CodexCaptureResult, CodexMap, MAX_CODEX_STARS, ProcessIdentity};
use std::time::Instant;

const OFF_DETAIL: u64 = 0x20;
const OFF_ID: u64 = 0x48;
const OFF_MAX_STARS: u64 = 0x54;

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

    let (mut entries, mut bad, mut creatures, mut addrs) = if let Some(cached) = cached_addresses
        && !cached.is_empty()
    {
        let (e, b, c) = read_all(mem, klass, creature_klass, cached);
        (e, b, c, cached.to_vec())
    } else {
        let found = mem
            .scan_heap_classes(&[klass])?
            .remove(&klass)
            .unwrap_or_default();
        let (e, b, c) = read_all(mem, klass, creature_klass, &found);
        (e, b, c, found)
    };

    if bad > 0 && bad > (addrs.len() / 50).max(2) && cached_addresses.is_some() {
        addrs = mem
            .scan_heap_classes(&[klass])?
            .remove(&klass)
            .unwrap_or_default();
        let (e, b, c) = read_all(mem, klass, creature_klass, &addrs);
        entries = e;
        bad = b;
        creatures = c;
    }
    let _ = bad;

    Ok(CodexCaptureResult {
        uid,
        identity,
        entries,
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
) -> (CodexMap, usize, usize) {
    let mut out = CodexMap::new();
    let mut bad = 0usize;
    let mut creatures = 0usize;
    for &addr in addresses {
        match read_entry(mem, addr, klass, creature_klass) {
            Ok(Some((cid, stars))) => {
                creatures += 1;
                if stars <= MAX_CODEX_STARS {
                    out.entry(cid)
                        .and_modify(|s| {
                            if stars > *s {
                                *s = stars;
                            }
                        })
                        .or_insert(stars);
                }
            }
            Ok(None) => {}
            Err(_) => bad += 1,
        }
    }
    (out, bad, creatures)
}

fn read_entry<M: ProcessMemory>(
    mem: &M,
    addr: u64,
    klass: u64,
    creature_klass: u64,
) -> Result<Option<(u32, u8)>> {
    let b = mem.read_bytes(addr, 0x58)?;
    let obj_k = u64::from_le_bytes(b[0..8].try_into().unwrap());
    if obj_k != klass {
        bail!("stale CodexData object");
    }
    let cid = u32::from_le_bytes(b[OFF_ID as usize..OFF_ID as usize + 4].try_into().unwrap());
    if cid == 0 {
        bail!("empty CodexData id");
    }
    let detail = u64::from_le_bytes(
        b[OFF_DETAIL as usize..OFF_DETAIL as usize + 8]
            .try_into()
            .unwrap(),
    );
    let stars = if detail != 0 {
        if mem.u64(detail).unwrap_or(0) != creature_klass {
            return Ok(None);
        }
        mem.u32(detail + OFF_MAX_STARS).unwrap_or(0) as u8
    } else {
        0
    };
    Ok(Some((cid, stars)))
}
