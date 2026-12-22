use crate::types::RawTerrainGrid;
use anyhow::{Result, bail};

pub const TERRAIN_MARGIN: usize = 8;
pub const HEIGHT_UNIT: f32 = 2.0;
pub const HEIGHT_SCALE_M: f32 = 0.6;

/// Alternating botanical light/green elevation layer colors (levels 0..=8).
pub const HEIGHT_COLORS_RGB: [[u8; 3]; 9] = [
    [0xdc, 0xee, 0xc9],
    [0xa8, 0xd1, 0x8e],
    [0xc1, 0xe0, 0xa8],
    [0x8a, 0xbc, 0x72],
    [0xd3, 0xe8, 0xc0],
    [0x9c, 0xc8, 0x85],
    [0xb7, 0xda, 0x9f],
    [0x78, 0xac, 0x67],
    [0xc9, 0xe2, 0xb8],
];

const SOIL_BASE_RGB: [u8; 3] = [0xc2, 0x96, 0x6b];
const TURF_LIP_RGB: [u8; 3] = [0x6d, 0xa3, 0x56];
const BEACH_SIDE_RGB: [u8; 3] = [0xd6, 0xb6, 0x76];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TerrainCellType {
    Land = 0,
    River = 1,
    Sea = 2,
    Beach = 3,
    TidalFlat = 4,
    Chasm = 5,
}

impl TerrainCellType {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Land,
            1 => Self::River,
            3 => Self::Beach,
            4 => Self::TidalFlat,
            5 => Self::Chasm,
            _ => Self::Sea,
        }
    }

    pub fn color_rgb(self, height_level: u8) -> [u8; 3] {
        match self {
            Self::Land => HEIGHT_COLORS_RGB[(height_level as usize).min(HEIGHT_COLORS_RGB.len() - 1)],
            Self::River => [0x3d, 0xa6, 0xbc],
            Self::Sea => [0x2a, 0x84, 0x9b],
            Self::Beach => [0xf0, 0xd8, 0x9c],
            Self::TidalFlat => [0x4c, 0xa3, 0x98],
            Self::Chasm => [0x8c, 0x82, 0xb5],
        }
    }
}

pub fn dominant_corner_type(corners: [u8; 4]) -> TerrainCellType {
    let mut counts = [0u8; 6];
    for c in corners {
        if (c as usize) < 6 {
            counts[c as usize] += 1;
        }
    }
    const PRIO: [u8; 6] = [5, 1, 0, 4, 3, 2]; // Land > Beach > TidalFlat > Chasm > River > Sea
    let mut best = 2usize;
    let mut best_key = (counts[2], PRIO[2]);
    for k in 0..6 {
        let key = (counts[k], PRIO[k]);
        if key > best_key {
            best = k;
            best_key = key;
        }
    }
    TerrainCellType::from_u8(best as u8)
}

fn shade_rgb(rgb: [u8; 3], factor: f32) -> [u8; 3] {
    [
        ((rgb[0] as f32) * factor).round().clamp(0.0, 255.0) as u8,
        ((rgb[1] as f32) * factor).round().clamp(0.0, 255.0) as u8,
        ((rgb[2] as f32) * factor).round().clamp(0.0, 255.0) as u8,
    ]
}

fn blend_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        (a[0] as f32 * (1.0 - t) + b[0] as f32 * t).round() as u8,
        (a[1] as f32 * (1.0 - t) + b[1] as f32 * t).round() as u8,
        (a[2] as f32 * (1.0 - t) + b[2] as f32 * t).round() as u8,
    ]
}

#[derive(Debug, Clone)]
pub struct TerrainCell {
    pub x: u32,
    pub y: u32,
    pub gx: f32,
    pub gy: f32,
    pub cell_type: TerrainCellType,
    pub elev: u8,
    /// Visual world-space elevation height (includes water/beach recession).
    pub h: f32,
    /// Neighbor heights in order: [West (-X), East (+X), North (-Y), South (+Y)].
    pub neighbor_h: [f32; 4],
    /// Whether the face in direction [W, E, N, S] is exposed as a cliff wall.
    pub has_drop: [bool; 4],
    /// Whether the face in direction [W, E, N, S] is a waterfall dropping into lower water.
    pub is_waterfall: [bool; 4],
    pub is_coastal: bool,
    pub ao: f32,
    pub top_rgb: [u8; 3],
    pub turf_rgb_x: [u8; 3],
    pub turf_rgb_z: [u8; 3],
    pub soil_rgb_x: [u8; 3],
    pub soil_rgb_z: [u8; 3],
}

#[derive(Debug, Clone)]
pub struct RenderedTerrain {
    pub origin_grid: [f32; 2],
    pub crop_min: [u32; 2],
    pub width: u32,
    pub height: u32,
    pub types: Vec<u8>,
    pub heights: Vec<u8>,
    pub overlay: Vec<u8>,
    /// Precomputed render cells for fast 3D diorama painting (skips open ocean).
    pub mesh_cells: Vec<TerrainCell>,
    /// Bounding box of actual non-sea island tiles in global grid coordinates.
    pub island_bounds: [f32; 4],
}

impl RenderedTerrain {
    pub fn cell_at(&self, x: usize, y: usize) -> Option<(TerrainCellType, u8, u8)> {
        let w = self.width as usize;
        let h = self.height as usize;
        if x >= w || y >= h {
            return None;
        }
        let idx = y * w + x;
        Some((
            TerrainCellType::from_u8(self.types[idx]),
            self.heights[idx],
            self.overlay[idx],
        ))
    }

    pub fn cell_color_rgb(&self, x: usize, y: usize) -> [u8; 3] {
        match self.cell_at(x, y) {
            Some((t, h, ov)) => {
                let mut rgb = t.color_rgb(h);
                if ov != 0 && t == TerrainCellType::Land {
                    rgb = [
                        rgb[0].saturating_sub(14),
                        rgb[1].saturating_sub(12),
                        rgb[2].saturating_sub(24),
                    ];
                }
                rgb
            }
            None => TerrainCellType::Sea.color_rgb(0),
        }
    }

    /// World-space bounding box of the cropped terrain grid.
    pub fn global_bounds(&self) -> [f32; 4] {
        let x0 = self.origin_grid[0] + self.crop_min[0] as f32;
        let y0 = self.origin_grid[1] + self.crop_min[1] as f32;
        [x0, y0, x0 + self.width as f32, y0 + self.height as f32]
    }

    /// Compute an ideal zoom level so the island fills ~78% of the viewport.
    pub fn compute_fit_zoom(&self, view_w: f32, view_h: f32) -> f32 {
        let iw = (self.island_bounds[2] - self.island_bounds[0]).max(8.0);
        let ih = (self.island_bounds[3] - self.island_bounds[1]).max(8.0);
        let zx = (view_w * 0.78) / iw;
        let zy = (view_h * 0.78) / (ih * 0.85).max(8.0);
        zx.min(zy).clamp(1.8, 22.0)
    }

    pub fn island_center(&self) -> [f32; 2] {
        [
            (self.island_bounds[0] + self.island_bounds[2]) * 0.5,
            (self.island_bounds[1] + self.island_bounds[3]) * 0.5,
        ]
    }
}

fn visual_height(ct: TerrainCellType, elev: u8) -> f32 {
    match ct {
        TerrainCellType::Sea => 0.0,
        TerrainCellType::TidalFlat => 0.12,
        TerrainCellType::River => (elev as f32 * HEIGHT_UNIT - 0.55).max(0.02),
        TerrainCellType::Beach => (elev as f32 * HEIGHT_UNIT).max(0.55),
        TerrainCellType::Chasm => 0.0,
        TerrainCellType::Land => elev as f32 * HEIGHT_UNIT + 0.95,
    }
}

pub fn build_terrain(raw: &RawTerrainGrid) -> Result<RenderedTerrain> {
    let w = raw.width as usize;
    let h = raw.height as usize;
    if w == 0 || h == 0 {
        bail!("empty terrain grid");
    }
    let expected_tiles = w * h * 9;
    if raw.tiles.len() < expected_tiles {
        bail!(
            "terrain tile buffer too small: {} < {}",
            raw.tiles.len(),
            expected_tiles
        );
    }
    let vw = w + 1;
    let vh = h + 1;
    let expected_hm = vw * vh * 2;
    if raw.heightmap.len() < expected_hm {
        bail!(
            "terrain heightmap buffer too small: {} < {}",
            raw.heightmap.len(),
            expected_hm
        );
    }

    let [mut ox, mut oy] = raw.origin_grid;
    if ox < 0.0 || oy < 0.0 || ox + w as f32 > 832.0 || oy + h as f32 > 416.0 {
        ox = 0.0;
        oy = 0.0;
    }

    let mut min_x = w;
    let mut max_x = 0usize;
    let mut min_y = h;
    let mut max_y = 0usize;
    let mut found = false;

    for y in 0..h {
        for x in 0..w {
            let base = (y * w + x) * 9;
            let corners = [
                raw.tiles[base + 4],
                raw.tiles[base + 5],
                raw.tiles[base + 6],
                raw.tiles[base + 7],
            ];
            if corners.iter().any(|&c| c != 2) {
                found = true;
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            }
        }
    }

    if !found {
        bail!("no non-sea tiles in TGrid");
    }

    let x_min = min_x.saturating_sub(TERRAIN_MARGIN);
    let x_max = (max_x + TERRAIN_MARGIN).min(w - 1);
    let y_min = min_y.saturating_sub(TERRAIN_MARGIN);
    let y_max = (max_y + TERRAIN_MARGIN).min(h - 1);
    let cw = x_max - x_min + 1;
    let ch = y_max - y_min + 1;

    let is_full_home_map = w == 832 && h == 416;
    let mut types = Vec::with_capacity(cw * ch);
    let mut heights = Vec::with_capacity(cw * ch);
    let mut overlay = Vec::with_capacity(cw * ch);

    let vertex_h = |vx: usize, vy: usize| -> u8 { raw.heightmap[(vy * vw + vx) * 2] };

    for iy in y_min..=y_max {
        for ix in x_min..=x_max {
            let base = (iy * w + ix) * 9;
            let dom = dominant_corner_type([
                raw.tiles[base + 4],
                raw.tiles[base + 5],
                raw.tiles[base + 6],
                raw.tiles[base + 7],
            ]);
            let mut hv = [
                vertex_h(ix, iy),
                vertex_h(ix + 1, iy),
                vertex_h(ix, iy + 1),
                vertex_h(ix + 1, iy + 1),
            ];
            let cell_h = if is_full_home_map {
                *hv.iter().max().unwrap_or(&0)
            } else {
                hv.sort_unstable();
                ((hv[1] as u16 + hv[2] as u16) / 2) as u8
            };
            let ov = raw
                .overlay
                .get(iy * w + ix)
                .copied()
                .map(|v| {
                    let hi = (v >> 8) as u8;
                    let lo = (v & 0xff) as u8;
                    if hi == 0 && lo != 0 { lo } else { 0 }
                })
                .unwrap_or(0);
            types.push(dom as u8);
            heights.push(cell_h.min(8));
            overlay.push(ov);
        }
    }

    let island_bounds = [
        ox + min_x as f32,
        oy + min_y as f32,
        ox + max_x as f32 + 1.0,
        oy + max_y as f32 + 1.0,
    ];

    let mut mesh_cells = Vec::with_capacity(cw * ch / 2);
    let idx_at = |x: usize, y: usize| y * cw + x;
    let cell_h_at = |x: isize, y: isize| -> f32 {
        if x < 0 || y < 0 || x >= cw as isize || y >= ch as isize {
            return 0.0;
        }
        let i = idx_at(x as usize, y as usize);
        visual_height(TerrainCellType::from_u8(types[i]), heights[i])
    };
    let cell_type_at = |x: isize, y: isize| -> TerrainCellType {
        if x < 0 || y < 0 || x >= cw as isize || y >= ch as isize {
            return TerrainCellType::Sea;
        }
        TerrainCellType::from_u8(types[idx_at(x as usize, y as usize)])
    };
    let is_water_type = |t: TerrainCellType| {
        matches!(
            t,
            TerrainCellType::River | TerrainCellType::TidalFlat | TerrainCellType::Sea
        )
    };
    let is_land_like = |x: isize, y: isize| -> bool {
        if x < 0 || y < 0 || x >= cw as isize || y >= ch as isize {
            return false;
        }
        !matches!(
            TerrainCellType::from_u8(types[idx_at(x as usize, y as usize)]),
            TerrainCellType::Sea
        )
    };

    for y in 0..ch {
        for x in 0..cw {
            let i = idx_at(x, y);
            let ct = TerrainCellType::from_u8(types[i]);
            let elev = heights[i];
            let ix = x as isize;
            let iy = y as isize;

            let near_land = (-2..=2).any(|dy| {
                (-2..=2).any(|dx| (dx != 0 || dy != 0) && is_land_like(ix + dx, iy + dy))
            });
            let adj_land = is_land_like(ix - 1, iy)
                || is_land_like(ix + 1, iy)
                || is_land_like(ix, iy - 1)
                || is_land_like(ix, iy + 1);

            if ct == TerrainCellType::Sea && !near_land {
                continue;
            }

            let h = visual_height(ct, elev);
            let neighbor_h = [
                cell_h_at(ix - 1, iy),
                cell_h_at(ix + 1, iy),
                cell_h_at(ix, iy - 1),
                cell_h_at(ix, iy + 1),
            ];
            let has_drop = [
                h - neighbor_h[0] > 0.15,
                h - neighbor_h[1] > 0.15,
                h - neighbor_h[2] > 0.15,
                h - neighbor_h[3] > 0.15,
            ];
            let is_water_cell = matches!(ct, TerrainCellType::River | TerrainCellType::TidalFlat);
            let is_waterfall = [
                is_water_cell && has_drop[0] && is_water_type(cell_type_at(ix - 1, iy)),
                is_water_cell && has_drop[1] && is_water_type(cell_type_at(ix + 1, iy)),
                is_water_cell && has_drop[2] && is_water_type(cell_type_at(ix, iy - 1)),
                is_water_cell && has_drop[3] && is_water_type(cell_type_at(ix, iy + 1)),
            ];

            // Ambient occlusion: darken tiles recessed next to taller cliffs.
            let mut higher_neighbors = 0u32;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    if cell_h_at(ix + dx, iy + dy) > h + 0.5 {
                        higher_neighbors += 1;
                    }
                }
            }
            let ao = (1.0 - (higher_neighbors as f32) * 0.055).clamp(0.74, 1.0);

            // Smooth directional sunlight (sun from top-left / NW) — no checkerboard!
            let slope_x = (neighbor_h[0] - neighbor_h[1]).clamp(-2.0, 2.0);
            let slope_y = (neighbor_h[3] - neighbor_h[2]).clamp(-2.0, 2.0);
            let sun = (1.0 + (slope_x * 0.035 + slope_y * 0.045)).clamp(0.90, 1.12);

            let mut base_rgb = ct.color_rgb(elev);
            if ct == TerrainCellType::Sea {
                // Soft layered coastal shallow water + shoreline foam rim
                base_rgb = if adj_land {
                    blend_rgb([0x50, 0xbc, 0xcc], [0xe6, 0xf9, 0xfb], 0.36)
                } else {
                    [0x2b, 0x86, 0x9b]
                };
            } else if overlay[i] != 0 && ct == TerrainCellType::Land {
                base_rgb = blend_rgb(base_rgb, [0xc8, 0xb5, 0x90], 0.38);
            }

            let top_rgb = shade_rgb(base_rgb, ao * sun);
            let (turf_base, soil_base) = match ct {
                TerrainCellType::Beach => ([0xf0, 0xd8, 0x9c], BEACH_SIDE_RGB),
                _ => (TURF_LIP_RGB, SOIL_BASE_RGB),
            };

            // Distinct sunlit vs shaded side walls break Necker-cube symmetry.
            mesh_cells.push(TerrainCell {
                x: x as u32,
                y: y as u32,
                gx: ox + x_min as f32 + x as f32,
                gy: oy + y_min as f32 + y as f32,
                cell_type: ct,
                elev,
                h,
                neighbor_h,
                has_drop,
                is_waterfall,
                is_coastal: ct == TerrainCellType::Sea && adj_land,
                ao,
                top_rgb,
                turf_rgb_x: shade_rgb(turf_base, 0.80),
                turf_rgb_z: shade_rgb(turf_base, 0.96),
                soil_rgb_x: shade_rgb(soil_base, 0.72),
                soil_rgb_z: shade_rgb(soil_base, 0.92),
            });
        }
    }

    Ok(RenderedTerrain {
        origin_grid: [ox, oy],
        crop_min: [x_min as u32, y_min as u32],
        width: cw as u32,
        height: ch as u32,
        types,
        heights,
        overlay,
        mesh_cells,
        island_bounds,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dominant_priority_matches_python() {
        assert_eq!(dominant_corner_type([2, 2, 0, 0]), TerrainCellType::Land);
        assert_eq!(dominant_corner_type([2, 3, 2, 3]), TerrainCellType::Beach);
        assert_eq!(dominant_corner_type([2, 2, 2, 2]), TerrainCellType::Sea);
        assert_eq!(dominant_corner_type([1, 4, 3, 0]), TerrainCellType::Land);
    }

    #[test]
    fn small_island_uses_median_height_and_builds_cliffs() {
        let w = 20usize;
        let h = 20usize;
        let mut tiles = vec![2u8; w * h * 9];
        // Make center tile Land
        let base = (10 * w + 10) * 9;
        tiles[base + 4] = 0;
        tiles[base + 5] = 0;
        tiles[base + 6] = 0;
        tiles[base + 7] = 0;

        let mut hm = vec![0u8; (w + 1) * (h + 1) * 2];
        // 1 high corner (6), 3 low corners (0, 0, 2) -> median = (0+2)/2 = 1
        hm[(10 * (w + 1) + 10) * 2] = 6;
        hm[(10 * (w + 1) + 11) * 2] = 2;

        let raw = RawTerrainGrid {
            width: w as u32,
            height: h as u32,
            origin_grid: [4.0, 6.0],
            tiles,
            heightmap: hm,
            overlay: vec![0; w * h],
        };
        let rendered = build_terrain(&raw).unwrap();
        let (_, ch, _) = rendered.cell_at(8, 8).unwrap();
        assert_eq!(ch, 1);
        assert_eq!(rendered.origin_grid, [4.0, 6.0]);

        let land = rendered
            .mesh_cells
            .iter()
            .find(|c| c.cell_type == TerrainCellType::Land)
            .expect("land cell in mesh");
        assert!(land.has_drop.iter().all(|&d| d));
        assert!(land.ao >= 0.76 && land.ao <= 1.0);
        assert!(rendered.mesh_cells.iter().any(|c| c.is_coastal));
        let z = rendered.compute_fit_zoom(900.0, 680.0);
        assert!((1.8..=22.0).contains(&z));
    }

    #[test]
    fn river_dropping_into_lower_water_marks_waterfall() {
        let mut tiles = vec![TerrainCellType::Sea as u8; 4 * 4 * 9];
        let mut heightmap = vec![0u8; 5 * 5 * 2];
        // Elevated River cell at (1, 1) next to Sea everywhere else.
        let base = (1 * 4 + 1) * 9;
        for b in &mut tiles[base..base + 9] {
            *b = TerrainCellType::River as u8;
        }
        // Set surrounding heightmap corners for cell (1, 1) to level 2.
        for dy in 0..=1 {
            for dx in 0..=1 {
                let idx = ((1 + dy) * 5 + (1 + dx)) * 2;
                heightmap[idx] = 2;
            }
        }
        // Adjacent Land cell at (2, 1) at the same level should NOT be a waterfall.
        let land_base = (1 * 4 + 2) * 9;
        for b in &mut tiles[land_base..land_base + 9] {
            *b = TerrainCellType::Land as u8;
        }
        for dy in 0..=1 {
            let idx = ((1 + dy) * 5 + 3) * 2;
            heightmap[idx] = 2;
        }
        let raw = RawTerrainGrid {
            origin_grid: [0.0, 0.0],
            width: 4,
            height: 4,
            tiles,
            heightmap,
            overlay: vec![],
        };
        let rendered = build_terrain(&raw).expect("build terrain");
        let river = rendered
            .mesh_cells
            .iter()
            .find(|c| c.cell_type == TerrainCellType::River)
            .expect("river cell");
        // W (-X), S (-Y), N (+Y) drop into Sea -> waterfall; E (+X) faces taller Land -> not waterfall.
        assert!(river.is_waterfall[0]);
        assert!(!river.is_waterfall[1]);
        assert!(river.is_waterfall[2]);
        assert!(river.is_waterfall[3]);

        let land = rendered
            .mesh_cells
            .iter()
            .find(|c| c.cell_type == TerrainCellType::Land)
            .expect("land cell");
        assert_eq!(land.is_waterfall, [false; 4]);
    }
}
