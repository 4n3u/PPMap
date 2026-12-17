"""Build the terrain image and 2.5D grid data from the live TGrid dump.

Terrain layering:
- 832x416 tile layer (9 bytes/cell): 4 corner types (Land/River/Sea/Beach/TidalFlat/Chasm)
  plus FlatLayout corner elevations (kept for reference but no longer used as height).
- 833x417 per-vertex height layer (2 bytes/node: absolute height level + flags), taken
  from TGrid field <symbol:0xe6f77fe360cd5481>. Land levels are 0..8; one level is
  ~0.6 world metres (player Y / level confirms it). This is the absolute height map:
  the interior of a cliff ring is lifted, not just the rim.
- For each cell the top height is the max of its four vertex levels, so a raised region
  becomes a flat-topped block with vertical step walls (the game's step-style terrain).
- Land is coloured in alternating light/green layers by height level (level 0 = layer 1,
  level 1 = layer 2, ...). No purple cliff outlines are drawn.
- Output: state/terrain_bg.png and state/terrain.json (grid_types_b64, grid_heights_b64,
  height_unit, palette, names preserved).
"""
import base64
import hashlib
import json
import os
import time

import numpy as np
from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
STATE = os.path.join(HERE, "state")
LIVE = os.path.join(STATE, "terrain-live")
MARGIN = 8       # cells of ocean margin around the non-sea bounding box
SCALE = 8

TYPE_NAMES = {0: "Land", 1: "River", 2: "Sea", 3: "Beach", 4: "TidalFlat", 5: "Chasm"}
TYPE_COLORS = {
    "River": "#3a9caf", "Sea": "#2a849b", "Beach": "#e8cf95",
    "TidalFlat": "#418f87", "Chasm": "#8c82b5",
}
# Height level 0..8 -> visible layers 1..9, alternating light / green / light / green.
HEIGHT_COLORS = ["#e3f2da", "#b7d8a1", "#cfe6bf", "#93c27e", "#dfeed7",
                 "#a9d093", "#c4e2b5", "#80b478", "#d6ebd2"]
HEIGHT_UNIT = 2.0       # visual grid units of lift per height level (0.6 m * 2 exaggeration)
HEIGHT_SCALE_M = 0.6    # metres per height level (player world Y 0.61 at level 1)


def dominant(types):
    # types: 4 corner types. Priority resolves ties (Land > Beach > TidalFlat > Chasm > River > Sea).
    counts = [0, 0, 0, 0, 0, 0]
    for t in types:
        if 0 <= t < 6:
            counts[t] += 1
    prio = {0: 5, 3: 4, 4: 3, 5: 2, 1: 1, 2: 0}
    return max(range(6), key=lambda k: (counts[k], prio[k]))


def main():
    tile = np.fromfile(os.path.join(LIVE, "tile-array.bin"), dtype=np.uint8).reshape(416, 832, 9)
    hm = np.fromfile(os.path.join(LIVE, "heightmap-levels.bin"), dtype=np.uint8).reshape(417, 833, 2)
    vertex_height = hm[:, :, 0]
    ov_path = os.path.join(LIVE, "overlay-array.bin")
    overlay = (np.fromfile(ov_path, dtype=np.uint16).reshape(416, 832)
               if os.path.exists(ov_path) else np.zeros((416, 832), dtype=np.uint16))

    # The map can be any player's map: derive the rendered region from the
    # non-sea cells of the current TGrid instead of fixed home-map coordinates.
    nonsea = (tile[:, :, 4:8] != 2).any(axis=2)
    ys, xs = np.where(nonsea)
    if len(xs) == 0:
        raise RuntimeError("no non-sea tiles in TGrid")
    island_bounds = [int(xs.min()), int(ys.min()), int(xs.max()), int(ys.max())]
    XMIN = max(0, island_bounds[0] - MARGIN)
    XMAX = min(831, island_bounds[2] + MARGIN)
    YMIN = max(0, island_bounds[1] - MARGIN)
    YMAX = min(415, island_bounds[3] + MARGIN)
    W = XMAX - XMIN + 1
    H = YMAX - YMIN + 1
    img = Image.new("RGB", (W * SCALE, H * SCALE), TYPE_COLORS["Sea"])
    dr = ImageDraw.Draw(img)

    types_arr = np.zeros((H, W), dtype=np.uint8)
    heights_arr = np.zeros((H, W), dtype=np.uint8)
    overlay_arr = np.zeros((H, W), dtype=np.uint8)
    for iy in range(YMIN, YMAX + 1):
        for ix in range(XMIN, XMAX + 1):
            ts = tile[iy, ix, 4:8].astype(int)
            dom = dominant(ts)
            # Height layer is per vertex; the cell top takes the highest of its four vertices.
            h = int(max(vertex_height[iy, ix], vertex_height[iy, ix + 1],
                        vertex_height[iy + 1, ix], vertex_height[iy + 1, ix + 1]))
            types_arr[iy - YMIN, ix - XMIN] = dom
            heights_arr[iy - YMIN, ix - XMIN] = h
            # TGrid overlay 16-bit cells: high byte 0x80 is the base grass layer;
            # low-byte-only cells (high byte 0, low byte nonzero) are the ground
            # overlay layer (dirt paths/patches). Keep that as a 1-byte mask.
            ov = int(overlay[iy, ix])
            if (ov & 0xFF00) == 0 and (ov & 0xFF) != 0:
                overlay_arr[iy - YMIN, ix - XMIN] = 1
            if dom == 0:
                color = HEIGHT_COLORS[min(h, len(HEIGHT_COLORS) - 1)]
            else:
                color = TYPE_COLORS.get(TYPE_NAMES.get(dom, ""), "#e6eadf")
            px = (ix - XMIN) * SCALE
            py = (YMAX - iy) * SCALE
            dr.rectangle((px, py, px + SCALE - 1, py + SCALE - 1), fill=color)

    bg_path = os.path.join(STATE, "terrain_bg.png")
    img.save(bg_path)
    with open(bg_path, "rb") as f:
        raw = f.read()
    data_url = "data:image/png;base64," + base64.b64encode(raw).decode("ascii")

    terrain_path = os.path.join(STATE, "terrain.json")
    try:
        meta = json.load(open(terrain_path, encoding="utf8"))
    except (OSError, ValueError):
        # A clean distribution intentionally ships no terrain cache, so the
        # first map build must be able to create terrain.json from scratch.
        meta = {}
    meta["image"] = data_url
    meta["image_extent"] = [XMIN - 0.5, 390 - (YMAX + 0.5), XMAX + 0.5, 390 - (YMIN - 0.5)]
    meta["image_rect"] = [XMIN - 0.5, 390 - (YMAX + 0.5), W, H]
    meta["terrain_source"] = ("live TGridCtrl: FlatLayoutTileFeature 832x416x9 for terrain types; "
                             "height-level layer 833x417x2 (field <symbol:0xe6f77fe360cd5481>) for absolute vertex heights")
    meta["grid_region"] = [XMIN, YMIN, W, H]
    meta["island_bounds"] = island_bounds
    meta["grid_types_b64"] = base64.b64encode(types_arr.tobytes()).decode("ascii")
    meta["grid_heights_b64"] = base64.b64encode(heights_arr.tobytes()).decode("ascii")
    meta["grid_overlay_b64"] = base64.b64encode(overlay_arr.tobytes()).decode("ascii")
    meta.pop("grid_levels_b64", None)
    digest = hashlib.sha1(types_arr.tobytes() + heights_arr.tobytes() + overlay_arr.tobytes()).hexdigest()[:16]
    meta["terrain_id"] = digest
    meta["terrain_built_at"] = time.strftime("%Y-%m-%dT%H:%M:%S%z")
    meta["height_unit"] = HEIGHT_UNIT
    meta["height_scale_m"] = HEIGHT_SCALE_M
    meta["terrain_layers"] = {
        "height_levels": list(range(len(HEIGHT_COLORS))),
        "height_colors": HEIGHT_COLORS,
        "type_colors": TYPE_COLORS,
        "height_unit": HEIGHT_UNIT,
        "height_scale_m": HEIGHT_SCALE_M,
        "max_height": int(heights_arr.max()),
        "note": ("Absolute per-vertex terrain height levels from the live TGrid height layer (0..8; "
                 "one level is about 0.6 m). Each cell is a flat step at the maximum of its four "
                 "vertex levels; its land colour is layer = height+1, alternating light/green. "
                 "No cliff outline is drawn; steps are shown by the 2.5D geometry itself."),
    }
    with open(terrain_path, "w", encoding="utf8") as f:
        json.dump(meta, f, ensure_ascii=False, separators=(",", ":"))
    hist = {int(k): int(v) for k, v in zip(*np.unique(heights_arr, return_counts=True))}
    print(json.dumps({"terrain_bg_png_bytes": len(raw), "terrain_json_bytes": os.path.getsize(terrain_path),
                      "image_rect": meta["image_rect"], "island_bounds": island_bounds,
                      "terrain_id": digest, "max_height": int(heights_arr.max()),
                      "cell_height_hist": hist, "height_unit": HEIGHT_UNIT}, ensure_ascii=False))


if __name__ == "__main__":
    main()
