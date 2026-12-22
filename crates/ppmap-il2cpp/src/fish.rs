use crate::reader::{Il2CppReader, ProcessMemory, type_idx};
use ppmap_core::{Entity, FishGroup, fish_star_from_scale};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
struct LogicalFish {
    cfg: u32,
    fish_id: String,
    pos: [f32; 3],
    scale: Option<f64>,
    star: Option<u8>,
    color_id: u32,
    is_fish_king: bool,
}

#[derive(Debug, Clone)]
struct ShadowGroup {
    shadow_config: u32,
    shadow_grid: [f32; 2],
    shadow_world: [f32; 3],
    shadow_guids: Vec<String>,
    shadow_count: u32,
}

pub fn collect_fish_groups<M: ProcessMemory>(
    reader: &Il2CppReader<'_, M>,
    entities: &[Entity],
    positions: &HashMap<String, [f32; 3]>,
) -> Vec<FishGroup> {
    let mem = reader.mem;
    let k_edata = reader.klass(type_idx::ENTITY_DATA);
    let k_move = reader.klass(type_idx::LCFISH_MOVE);
    let k_lcfish = reader.klass(type_idx::LCFISH);
    if k_edata == 0 || k_lcfish == 0 {
        return Vec::new();
    }

    let Ok(scan) = mem.scan_heap_classes(&[k_edata, k_move, k_lcfish]) else {
        return Vec::new();
    };

    // Logical fish EntityData (cfg 41000..=41500)
    let mut edata_map: HashMap<(u32, String), (Option<f64>, Option<u8>, u32, bool)> =
        HashMap::new();
    if let Some(addrs) = scan.get(&k_edata) {
        for &p in addrs {
            let Ok(cfg) = mem.u32(p + 0x18c) else {
                continue;
            };
            if !(41000..=41500).contains(&cfg) {
                continue;
            }
            let Ok(guid) = mem.u64(p + 0x208) else {
                continue;
            };
            let scale = mem.f64(p + 0x1e8).ok().filter(|v| v.is_finite());
            let color_id = mem.u32(p + 0x1d4).unwrap_or(0);
            let king = mem
                .read_bytes(p + 0x1ad, 1)
                .map(|b| b[0] != 0)
                .unwrap_or(false);
            edata_map.insert((cfg, guid.to_string()), (scale, fish_star_from_scale(scale), color_id, king));
        }
    }

    let mut moves: HashMap<u64, [f32; 3]> = HashMap::new();
    if let Some(addrs) = scan.get(&k_move) {
        for &p in addrs.iter().take(128) {
            if let Ok(lf) = mem.u64(p + 0x60)
                && lf != 0
                && let Ok(pos) = mem.vec3(p + 0x90)
            {
                moves.insert(lf, pos);
            }
        }
    }

    let mut fish_list: Vec<LogicalFish> = Vec::new();
    if let Some(addrs) = scan.get(&k_lcfish) {
        for &lf in addrs.iter().take(128) {
            let fast_obj = mem.u64(lf + 0x20).unwrap_or(0);
            let cfg = if fast_obj != 0 {
                mem.u32(fast_obj + 0x20).unwrap_or(0)
            } else {
                0
            };
            if cfg == 0 {
                continue;
            }
            let fid = mem.u64(lf + 0x30).unwrap_or(0).to_string();
            let mut pos = moves.get(&lf).copied();
            if pos.is_none_or(|p| p[0].abs() < 0.01 && p[2].abs() < 0.01) {
                if let Some(&ep) = positions.get(&fid) {
                    pos = Some(ep);
                } else if let Ok(q80) = mem.u64(lf + 0x80)
                    && q80 != 0
                    && let Ok(anchor) = mem.vec3(q80 + 0x40)
                    && (anchor[0].abs() > 0.01 || anchor[2].abs() > 0.01)
                {
                    pos = Some(anchor);
                }
            }
            let (scale, star, color_id, is_fish_king) = edata_map
                .get(&(cfg, fid.clone()))
                .copied()
                .unwrap_or((None, None, 0, false));
            fish_list.push(LogicalFish {
                cfg,
                fish_id: fid,
                pos: pos.unwrap_or([0.0, 0.0, 0.0]),
                scale,
                star,
                color_id,
                is_fish_king,
            });
        }
    }

    let shadow_groups = build_shadow_groups(entities);
    match_one_to_one(&shadow_groups, &fish_list, 4.0)
}

fn build_shadow_groups(entities: &[Entity]) -> Vec<ShadowGroup> {
    let mut map: HashMap<(u32, i32, i32), ShadowGroup> = HashMap::new();
    for e in entities {
        let lower = e.asset_path.to_ascii_lowercase();
        if !lower.contains("3_fish") || !lower.contains("shadow") {
            continue;
        }
        let key = (
            e.config_id,
            (e.grid_xy[0] * 100.0).round() as i32,
            (e.grid_xy[1] * 100.0).round() as i32,
        );
        let grp = map.entry(key).or_insert_with(|| ShadowGroup {
            shadow_config: e.config_id,
            shadow_grid: e.grid_xy,
            shadow_world: e.world_xyz,
            shadow_guids: Vec::new(),
            shadow_count: 0,
        });
        grp.shadow_guids.push(e.guid.clone());
        grp.shadow_count += 1;
    }
    map.into_values().collect()
}

fn match_one_to_one(groups: &[ShadowGroup], fish: &[LogicalFish], max_dist: f32) -> Vec<FishGroup> {
    let mut pairs: Vec<(f32, usize, usize)> = Vec::new();
    for (gi, g) in groups.iter().enumerate() {
        for (fi, f) in fish.iter().enumerate() {
            let dx = f.pos[0] - g.shadow_world[0];
            let dy = f.pos[1] - g.shadow_world[1];
            let dz = f.pos[2] - g.shadow_world[2];
            let d = (dx * dx + dy * dy + dz * dz).sqrt();
            if d <= max_dist {
                pairs.push((d, gi, fi));
            }
        }
    }
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));

    let mut used_g = HashSet::new();
    let mut used_f = HashSet::new();
    let mut assign: HashMap<usize, (f32, &LogicalFish)> = HashMap::new();
    for (d, gi, fi) in pairs {
        if used_g.contains(&gi) || used_f.contains(&fi) {
            continue;
        }
        used_g.insert(gi);
        used_f.insert(fi);
        assign.insert(gi, (d, &fish[fi]));
    }

    groups
        .iter()
        .enumerate()
        .map(|(gi, g)| {
            if let Some(&(d, f)) = assign.get(&gi) {
                FishGroup {
                    shadow_config: g.shadow_config,
                    shadow_grid: g.shadow_grid,
                    shadow_world: g.shadow_world,
                    shadow_guids: g.shadow_guids.clone(),
                    shadow_count: g.shadow_count,
                    fish_config: Some(f.cfg),
                    logical_fish_id: Some(f.fish_id.clone()),
                    size_scale: f.scale,
                    star: f.star,
                    color_id: f.color_id,
                    rainbow: f.color_id != 0,
                    is_fish_king: f.is_fish_king,
                    match_distance: Some((d * 10000.0).round() / 10000.0),
                    matched: true,
                }
            } else {
                FishGroup {
                    shadow_config: g.shadow_config,
                    shadow_grid: g.shadow_grid,
                    shadow_world: g.shadow_world,
                    shadow_guids: g.shadow_guids.clone(),
                    shadow_count: g.shadow_count,
                    fish_config: None,
                    logical_fish_id: None,
                    size_scale: None,
                    star: None,
                    color_id: 0,
                    rainbow: false,
                    is_fish_king: false,
                    match_distance: None,
                    matched: false,
                }
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greedy_matching_prevents_double_assignment() {
        let groups = vec![
            ShadowGroup {
                shadow_config: 41999,
                shadow_grid: [1.0, 1.0],
                shadow_world: [0.0, 0.0, 0.0],
                shadow_guids: vec!["g1".into()],
                shadow_count: 1,
            },
            ShadowGroup {
                shadow_config: 41999,
                shadow_grid: [2.0, 1.0],
                shadow_world: [1.0, 0.0, 0.0],
                shadow_guids: vec!["g2".into()],
                shadow_count: 1,
            },
        ];
        let fish = vec![LogicalFish {
            cfg: 41001,
            fish_id: "f1".into(),
            pos: [0.2, 0.0, 0.0],
            scale: Some(95.0),
            star: fish_star_from_scale(Some(95.0)),
            color_id: 1,
            is_fish_king: true,
        }];
        let out = match_one_to_one(&groups, &fish, 4.0);
        let matched = out.iter().filter(|g| g.matched).count();
        assert_eq!(matched, 1);
        let hit = out.iter().find(|g| g.matched).unwrap();
        assert_eq!(hit.star, Some(3));
        assert!(hit.rainbow);
        assert!(hit.is_fish_king);
    }
}
