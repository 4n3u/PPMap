use crate::fish::collect_fish_groups;
use crate::reader::{Il2CppReader, ProcessMemory, type_idx};
use anyhow::{Result, bail};
use chrono::Local;
use ppmap_core::{
    CaptureSnapshot, Entity, EntityCategory, PlayerState, ProcessIdentity, RawTerrainGrid,
};
use std::collections::HashMap;
use std::time::Instant;

const SYM_GRID_CHILD: &str = "<symbol:0xfc11c30b8c38a8db>";
const SYM_LAYERS: &str = "<symbol:0xa28d083b55a2399f>";
const SYM_TILE: &str = "<symbol:0xa7a97dbba55d8ba7>";
const SYM_OVERLAY: &str = "<symbol:0xfb77c2a60d8fda5f>";
const SYM_HEIGHTMAP: &str = "<symbol:0xe6f77fe360cd5481>";

pub fn collect_map_snapshot<M: ProcessMemory>(
    reader: &mut Il2CppReader<'_, M>,
    identity: Option<ProcessIdentity>,
    preferred_uid: u64,
) -> Result<CaptureSnapshot> {
    let t0 = Instant::now();
    let k_core = reader.klass(type_idx::CORE);
    let k_sync = reader.klass(type_idx::PLAYER_SYNC);
    let k_edata = reader.klass(type_idx::ENTITY_DATA);
    let k_cam = reader.klass(type_idx::CAMERA);
    let k_root = reader.klass(type_idx::ENTITY_ROOT);
    let k_fast = reader.klass(type_idx::FAST_DATA);

    let scan = reader
        .mem
        .scan_heap_classes(&[k_core, k_sync, k_edata, k_cam])?;

    // 1) Pick EntityManagerCore with largest active dictionary
    let mut best_core = 0u64;
    let mut active: HashMap<String, u32> = HashMap::new();
    for &p in scan.get(&k_core).into_iter().flatten() {
        if reader.mem.u64(p).unwrap_or(0) != k_core {
            continue;
        }
        let Ok(dict_ptr) = reader.mem.u64(p + 0x100) else {
            continue;
        };
        let Ok(rows) = read_dict(reader.mem, dict_ptr, 32) else {
            continue;
        };
        if rows.len() > active.len() {
            best_core = p;
            active = rows
                .into_iter()
                .map(|r| {
                    let g = u64::from_le_bytes(r[16..24].try_into().unwrap());
                    let ser = u32::from_le_bytes(r[24..28].try_into().unwrap());
                    (g.to_string(), ser)
                })
                .collect();
        }
    }
    if best_core == 0 {
        bail!("no EntityManagerCore candidate found in game memory");
    }

    // 2) Component maps (transform, stamina, entity root)
    let mut comp_maps: HashMap<i64, HashMap<String, u64>> = HashMap::new();
    let comp_dict_ptr = reader.mem.u64(best_core + 0x40).unwrap_or(0);
    if let Ok(entries) = read_dict(reader.mem, comp_dict_ptr, 24) {
        for raw in entries {
            let key = u64::from_le_bytes(raw[8..16].try_into().unwrap());
            let val = u64::from_le_bytes(raw[16..24].try_into().unwrap());
            if key == 0 || val == 0 {
                continue;
            }
            let Ok(ti_ptr) = reader.mem.u64(key + 16) else {
                continue;
            };
            let Ok(tdef) = reader.mem.u64(ti_ptr) else {
                continue;
            };
            let base = if reader.intl {
                crate::reader::INTL_TYPE_TABLE_BASE
            } else {
                crate::reader::DOM_TYPE_TABLE_BASE
            };
            let tidx = ((tdef as i128) - (reader.metadata as i128) - (base as i128)) as i64 / 92;
            if !matches!(
                tidx as usize,
                type_idx::TRANSFORM | type_idx::STAMINA | type_idx::ENTITY_ROOT
            ) {
                continue;
            }
            let Ok(arr_klass) = reader.mem.u64(val) else {
                continue;
            };
            let Ok(ci) = reader.class_info(arr_klass) else {
                continue;
            };
            let (Some(c_off), Some(items_off), Some(ids_off)) = (
                ci.field_offset("_count"),
                ci.field_offset("_components"),
                ci.field_offset("_indexToId"),
            ) else {
                continue;
            };
            let count = reader.mem.u32(val + c_off as u64).unwrap_or(0) as usize;
            if count == 0 || count > 200_000 {
                continue;
            }
            let Ok(items_ptr) = reader.mem.u64(val + items_off as u64) else {
                continue;
            };
            let Ok(ids_ptr) = reader.mem.u64(val + ids_off as u64) else {
                continue;
            };
            let Ok(item_arr_k) = reader.mem.u64(items_ptr) else {
                continue;
            };
            let stride = reader
                .mem
                .read_bytes(item_arr_k + reader.element_size_offset, 2)
                .map(|b| u16::from_le_bytes([b[0], b[1]]))
                .unwrap_or(0);
            if stride != 8 {
                continue;
            }
            let (Ok(ids_raw), Ok(vals_raw)) = (
                reader.mem.read_bytes(ids_ptr + 32, count * 8),
                reader.mem.read_bytes(items_ptr + 32, count * 8),
            ) else {
                continue;
            };
            let mut map = HashMap::new();
            for (gb, vb) in ids_raw.chunks_exact(8).zip(vals_raw.chunks_exact(8)) {
                let g = u64::from_le_bytes(gb.try_into().unwrap()).to_string();
                let v = u64::from_le_bytes(vb.try_into().unwrap());
                if v != 0 && active.contains_key(&g) {
                    map.insert(g, v);
                }
            }
            comp_maps.insert(tidx, map);
        }
    }

    let transform_map = comp_maps
        .get(&(type_idx::TRANSFORM as i64))
        .cloned()
        .unwrap_or_default();
    let stamina_map = comp_maps
        .get(&(type_idx::STAMINA as i64))
        .cloned()
        .unwrap_or_default();
    let root_map = comp_maps
        .get(&(type_idx::ENTITY_ROOT as i64))
        .cloned()
        .unwrap_or_default();

    // 3) Camera position for local player disambiguation
    let mut cam_pos = None;
    for &p in scan.get(&k_cam).into_iter().flatten() {
        if reader.mem.u64(p).unwrap_or(0) != k_cam {
            continue;
        }
        if let Ok(pos) = reader.mem.vec3(p + 0x13c)
            && pos.iter().any(|&v| v.abs() > 0.001)
        {
            cam_pos = Some(pos);
            break;
        }
    }

    // 4) PlayerSyncData candidates
    let mut syncs: Vec<PlayerState> = Vec::new();
    for &p in scan.get(&k_sync).into_iter().flatten() {
        if reader.mem.u64(p).unwrap_or(0) != k_sync {
            continue;
        }
        let Ok(guid_raw) = reader.mem.u64(p + 0x68) else {
            continue;
        };
        let Ok(uid) = reader.mem.u32(p + 0x8c) else {
            continue;
        };
        if uid < 1_000_000 || guid_raw == 0 {
            continue;
        }
        let nickname = reader
            .mem
            .u64(p + 0x50)
            .ok()
            .and_then(|ptr| reader.mem.csharp_string(ptr))
            .unwrap_or_default();
        let guid = guid_raw.to_string();
        let world_xyz = transform_map
            .get(&guid)
            .and_then(|&tr| reader.mem.vec3(tr + 0xE0).ok())
            .unwrap_or([0.0, 0.0, 0.0]);
        let grid_xy = world_to_grid(world_xyz);
        let (stamina, max_stamina) = stamina_map
            .get(&guid)
            .map(|&st| {
                (
                    reader.mem.u32(st + 0x60).ok().map(|v| v as f32),
                    reader.mem.u32(st + 0x58).ok().map(|v| v as f32),
                )
            })
            .unwrap_or((None, None));
        syncs.push(PlayerState {
            uid: uid as u64,
            nickname,
            guid,
            grid_xy,
            world_xyz,
            stamina,
            max_stamina,
            tool_config_id: None,
        });
    }

    let local_idx = syncs
        .iter()
        .position(|s| preferred_uid > 0 && s.uid == preferred_uid)
        .or_else(|| {
            cam_pos.and_then(|cp| {
                syncs
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| active.contains_key(&s.guid))
                    .min_by(|(_, a), (_, b)| {
                        dist2(a.world_xyz, cp).total_cmp(&dist2(b.world_xyz, cp))
                    })
                    .map(|(i, _)| i)
            })
        })
        .or_else(|| syncs.iter().position(|s| active.contains_key(&s.guid)))
        .or_else(|| (!syncs.is_empty()).then_some(0));

    let player = local_idx
        .map(|i| syncs[i].clone())
        .unwrap_or_default();
    let other_players: Vec<PlayerState> = syncs
        .into_iter()
        .enumerate()
        .filter(|(i, _)| Some(*i) != local_idx)
        .map(|(_, s)| s)
        .collect();

    // 5) Proto.EntityData map by guid
    let mut proto_map: HashMap<String, u64> = HashMap::new();
    for &p in scan.get(&k_edata).into_iter().flatten() {
        if let Ok(g) = reader.mem.u64(p + 0x208) {
            let key = g.to_string();
            if active.contains_key(&key) {
                proto_map.insert(key, p);
            }
        }
    }

    // 6) Positions & Entities
    let mut positions: HashMap<String, [f32; 3]> = HashMap::new();
    let mut asset_cache: HashMap<u64, String> = HashMap::new();
    let mut entities: Vec<Entity> = Vec::new();
    for (guid, &tr) in &transform_map {
        let Ok(xyz) = reader.mem.vec3(tr + 0xE0) else {
            continue;
        };
        positions.insert(guid.clone(), xyz);

        let mut asset_path = String::new();
        let mut config_id = 0u32;
        let mut is_active = true;
        if let Some(&rp) = root_map.get(guid)
            && reader.mem.u64(rp).unwrap_or(0) == k_root
        {
            if let Ok(ap) = reader.mem.u64(rp + 0x68)
                && ap != 0
            {
                if let Some(cached) = asset_cache.get(&ap) {
                    asset_path = cached.clone();
                } else {
                    let s = reader.mem.csharp_string(ap).unwrap_or_default();
                    asset_cache.insert(ap, s.clone());
                    asset_path = s;
                }
            }
            if let Ok(fd) = reader.mem.u64(rp + 0x20)
                && fd != 0
                && reader.mem.u64(fd).unwrap_or(0) == k_fast
            {
                config_id = reader.mem.u32(fd + 0x20).unwrap_or(0);
                is_active = reader
                    .mem
                    .read_bytes(fd + 0x10, 1)
                    .map(|b| b[0] != 0)
                    .unwrap_or(true);
            }
        }
        let category = EntityCategory::from_asset(&asset_path);
        if category.is_ignored() {
            continue;
        }

        let (mut hp, mut count, mut state, mut color_id, mut is_fish_king, mut level, mut size_scale) =
            (None, None, None, 0u32, false, None, None);
        if let Some(&p) = proto_map.get(guid)
            && reader.mem.u64(p).unwrap_or(0) == k_edata
        {
            hp = reader.mem.u32(p + 0x184).ok().map(|v| v as i64);
            count = reader.mem.u32(p + 0x174).ok().map(|v| v as i64);
            state = reader.mem.i32(p + 0x204).ok().map(|v| v as i64);
            color_id = reader.mem.u32(p + 0x1D4).unwrap_or(0);
            is_fish_king = reader
                .mem
                .read_bytes(p + 0x1ad, 1)
                .map(|b| b[0] != 0)
                .unwrap_or(false);
            level = reader.mem.u32(p + 592).ok().map(|v| v as i64);
            size_scale = reader.mem.f64(p + 0x1e8).ok().filter(|v| v.is_finite());
        }

        entities.push(Entity {
            guid: guid.clone(),
            serial: active.get(guid).copied().unwrap_or(0),
            grid_xy: world_to_grid(xyz),
            world_xyz: xyz,
            rotation_xyzw: None,
            asset_path,
            category,
            config_id,
            is_active,
            hp,
            count,
            state,
            color_id,
            is_fish_king,
            level,
            size_scale,
            is_harvested: false,
        });
    }

    // 7) Fish shadow 1:1 matching
    let fish_groups = collect_fish_groups(reader, &entities, &positions);

    // 8) Terrain extraction
    let mut schema_warnings = Vec::new();
    let terrain = match extract_terrain(reader) {
        Ok(t) => Some(t),
        Err(err) => {
            schema_warnings.push(format!("terrain: {err}"));
            None
        }
    };

    let mut snap = CaptureSnapshot {
        captured_at: Local::now().to_rfc3339(),
        identity,
        world_core: format!("0x{best_core:x}"),
        player,
        other_players,
        entities,
        fish_groups,
        terrain,
        schema_warnings,
        elapsed_ms: t0.elapsed().as_millis() as u64,
    };
    snap.sanitize();
    Ok(snap)
}

fn world_to_grid(xyz: [f32; 3]) -> [f32; 2] {
    [(xyz[0] + 249.3) / 0.6, (xyz[2] + 124.5) / 0.6]
}

fn dist2(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}

fn read_dict<M: ProcessMemory>(mem: &M, dict_ptr: u64, stride: usize) -> Result<Vec<Vec<u8>>> {
    if dict_ptr == 0 {
        bail!("null dict");
    }
    let count = mem.u32(dict_ptr + 32)? as usize;
    let arr = mem.u64(dict_ptr + 24)?;
    if count > 100_000 {
        bail!("dictionary too large: {count}");
    }
    if count == 0 {
        return Ok(Vec::new());
    }
    let raw = mem.read_bytes(arr + 32, count * stride)?;
    Ok(raw
        .chunks_exact(stride)
        .filter(|entry| i32::from_le_bytes(entry[0..4].try_into().unwrap()) >= 0)
        .map(|entry| entry.to_vec())
        .collect())
}

fn read_tarray2d<M: ProcessMemory>(
    reader: &mut Il2CppReader<'_, M>,
    obj: u64,
) -> Result<(u32, u32, u16, Vec<u8>)> {
    let k = reader.mem.u64(obj)?;
    let ci = reader.class_info(k)?.clone();
    let w_off = ci
        .field_offset("_width")
        .ok_or_else(|| anyhow::anyhow!("missing _width"))?;
    let h_off = ci
        .field_offset("_height")
        .ok_or_else(|| anyhow::anyhow!("missing _height"))?;
    let r_off = ci
        .field_offset("rawData")
        .ok_or_else(|| anyhow::anyhow!("missing rawData"))?;
    let width = reader.mem.u32(obj + w_off as u64)?;
    let height = reader.mem.u32(obj + h_off as u64)?;
    let raw_ptr = reader.mem.u64(obj + r_off as u64)?;
    let arr_k = reader.mem.u64(raw_ptr)?;
    let stride_bytes = reader
        .mem
        .read_bytes(arr_k + reader.element_size_offset, 2)?;
    let stride = u16::from_le_bytes([stride_bytes[0], stride_bytes[1]]);
    let n = reader.mem.u64(raw_ptr + 24)? as usize;
    if n > 4_000_000 || !matches!(stride, 1 | 2 | 4 | 8 | 9 | 12 | 16) {
        bail!("unexpected TArray2D n={n} stride={stride}");
    }
    let data = if n > 0 {
        reader.mem.read_bytes(raw_ptr + 32, n * stride as usize)?
    } else {
        Vec::new()
    };
    Ok((width, height, stride, data))
}

fn extract_terrain<M: ProcessMemory>(reader: &mut Il2CppReader<'_, M>) -> Result<RawTerrainGrid> {
    let target = reader.klass(type_idx::TGRID_CTRL);
    let matches = reader
        .mem
        .scan_heap_classes(&[target])?
        .remove(&target)
        .unwrap_or_default();

    for p in matches {
        if reader.mem.u64(p).unwrap_or(0) != target {
            continue;
        }
        let Ok(ci_ctrl) = reader.class_info(target).cloned() else {
            continue;
        };
        let Some(grid_off) = ci_ctrl.field_offset("grid") else {
            continue;
        };
        let Ok(grid) = reader.mem.u64(p + grid_off as u64) else {
            continue;
        };
        if grid == 0 {
            continue;
        }
        let Ok(k_g) = reader.mem.u64(grid) else {
            continue;
        };
        let Ok(ci_g) = reader.class_info(k_g).cloned() else {
            continue;
        };
        let Some(child_off) = ci_g.field_offset(SYM_GRID_CHILD) else {
            continue;
        };
        let Ok(l1) = reader.mem.u64(grid + child_off as u64) else {
            continue;
        };
        let Ok(ci_l1) = reader.mem.u64(l1).and_then(|k| reader.class_info(k).cloned()) else {
            continue;
        };
        let Some(layers_off) = ci_l1.field_offset(SYM_LAYERS) else {
            continue;
        };
        let Ok(l2) = reader.mem.u64(l1 + layers_off as u64) else {
            continue;
        };
        let Ok(ci_l2) = reader.mem.u64(l2).and_then(|k| reader.class_info(k).cloned()) else {
            continue;
        };
        let (Some(tile_off), Some(hm_off)) = (
            ci_l2.field_offset(SYM_TILE),
            ci_l2.field_offset(SYM_HEIGHTMAP),
        ) else {
            continue;
        };
        let Ok(tile_obj) = reader.mem.u64(l2 + tile_off as u64) else {
            continue;
        };
        let Ok(hm_obj) = reader.mem.u64(l2 + hm_off as u64) else {
            continue;
        };
        let (tw, th, tstride, tiles) = read_tarray2d(reader, tile_obj)?;
        let (hw, hh, hstride, heightmap) = read_tarray2d(reader, hm_obj)?;
        if tstride != 9 || hstride != 2 || hw != tw + 1 || hh != th + 1 {
            continue;
        }
        let mut origin = [0.0f32, 0.0f32];
        let l2w_off = ci_ctrl.field_offset("_local2World").unwrap_or(304);
        if let Ok(mat) = reader.mem.read_bytes(p + l2w_off as u64, 64) {
            let tx = f32::from_le_bytes(mat[48..52].try_into().unwrap());
            let tz = f32::from_le_bytes(mat[56..60].try_into().unwrap());
            let ox = (tx + 249.3) / 0.6;
            let oz = (tz + 124.5) / 0.6;
            if ox >= 0.0 && oz >= 0.0 && ox + tw as f32 <= 832.0 && oz + th as f32 <= 416.0 {
                origin = [ox, oz];
            }
        }
        let mut overlay = vec![0u16; (tw * th) as usize];
        if let Some(ov_off) = ci_l2.field_offset(SYM_OVERLAY)
            && let Ok(ov_obj) = reader.mem.u64(l2 + ov_off as u64)
            && let Ok((ow, oh, os, ov_bytes)) = read_tarray2d(reader, ov_obj)
            && ow == tw
            && oh == th
            && os == 2
        {
            overlay = ov_bytes
                .chunks_exact(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .collect();
        }
        return Ok(RawTerrainGrid {
            width: tw,
            height: th,
            origin_grid: origin,
            tiles,
            heightmap,
            overlay,
        });
    }
    bail!("no valid TGridCtrl found")
}
