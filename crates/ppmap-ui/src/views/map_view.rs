use crate::app::{HitMarker, MapExtent, MouseDragMode, PpMapApp, SelectedItem};
use crate::components::{
    ButtonVariant, Tone, action_button, badge, callout, card, card_header, chip,
    content_placeholder, render_stars, segmented_item, segmented_shell,
};
use crate::i18n::{category_color_hex, category_label, ui_strings};
use crate::theme::{font, radius, space};
use gpui::prelude::FluentBuilder;
use gpui::{
    Bounds, Context, Corners, FontWeight, Hsla, InteractiveElement, IntoElement, MouseButton,
    ParentElement, PathBuilder, Pixels, Point, RenderImage, StatefulInteractiveElement, Styled,
    Window, canvas, div, img, linear_color_stop, linear_gradient, point, px, rgb, rgba, size,
};
use ppmap_api::MiracleIndex;
use ppmap_core::{EntityCategory, FishGroup, TerrainCell, ThemeMode};
use std::collections::HashMap;
use std::sync::Arc;

const DRAG_DEADZONE_PX: f32 = 5.0;

#[derive(Clone, Copy)]
struct MapCamera {
    center: [f32; 2],
    yaw: f32,
    pitch: f32,
    zoom: f32,
    bounds: Bounds<Pixels>,
}

/// 2.5D / 3D perspective projection of a global grid coordinate.
/// World convention matches snapshot_view.html:
///   +gx = East (right at yaw=0), +gy = North (up at yaw=0), +h = Up.
/// Returned `depth` is larger for FARTHER points (for Painter's back-to-front sort).
fn project_point(gx: f32, gy: f32, h: f32, cam: &MapCamera) -> (f32, f32, f32) {
    let dx = gx - cam.center[0];
    let dz = -(gy - cam.center[1]); // North (+gy) -> -dz -> UP on screen
    let cy = cam.yaw.cos();
    let sy = cam.yaw.sin();
    let rx = dx * cy - dz * sy;
    let rz = dx * sy + dz * cy;

    let cp = cam.pitch.cos();
    let sp = cam.pitch.sin();
    let ry = rz * sp - h * cp;
    let depth = -rz * cp - h * sp; // larger = farther (North/low)

    let persp = 440.0 / (440.0 + depth * 0.62).max(110.0);
    let factor = cam.zoom * persp;

    let sx = f32::from(cam.bounds.origin.x) + f32::from(cam.bounds.size.width) * 0.5 + rx * factor;
    let sy_px = f32::from(cam.bounds.origin.y) + f32::from(cam.bounds.size.height) * 0.5 + ry * factor;
    (sx, sy_px, depth)
}

#[inline]
fn rgb_to_hsla(c: [u8; 3]) -> Hsla {
    let hex = ((c[0] as u32) << 16) | ((c[1] as u32) << 8) | (c[2] as u32);
    rgb(hex).into()
}

/// Expand a projected quad slightly away from its centroid to eliminate hairline seams.
fn expand_quad(pts: [(f32, f32); 4], grow: f32) -> [Point<Pixels>; 4] {
    let cx = (pts[0].0 + pts[1].0 + pts[2].0 + pts[3].0) * 0.25;
    let cy = (pts[0].1 + pts[1].1 + pts[2].1 + pts[3].1) * 0.25;
    pts.map(|(x, y)| {
        let dx = x - cx;
        let dy = y - cy;
        let len = (dx * dx + dy * dy).sqrt().max(0.001);
        point(px(x + dx * grow / len), px(y + dy * grow / len))
    })
}

fn fill_quad_path(window: &mut Window, pts: [Point<Pixels>; 4], color: Hsla) {
    let mut pb = PathBuilder::fill();
    pb.move_to(pts[0]);
    pb.line_to(pts[1]);
    pb.line_to(pts[2]);
    pb.line_to(pts[3]);
    pb.close();
    if let Ok(path) = pb.build() {
        window.paint_path(path, color);
    }
}

fn paint_cliff_wall(
    window: &mut Window,
    top_a: (f32, f32),
    top_b: (f32, f32),
    bot_a: (f32, f32),
    bot_b: (f32, f32),
    turf_rgb: [u8; 3],
    soil_rgb: [u8; 3],
) {
    let frac = 0.26f32;
    let mid_a = (
        top_a.0 + (bot_a.0 - top_a.0) * frac,
        top_a.1 + (bot_a.1 - top_a.1) * frac,
    );
    let mid_b = (
        top_b.0 + (bot_b.0 - top_b.0) * frac,
        top_b.1 + (bot_b.1 - top_b.1) * frac,
    );
    // Lower soil/rock body
    fill_quad_path(
        window,
        expand_quad([mid_a, mid_b, bot_b, bot_a], 0.35),
        rgb_to_hsla(soil_rgb),
    );
    // Upper turf lip overhang
    fill_quad_path(
        window,
        expand_quad([top_a, top_b, mid_b, mid_a], 0.35),
        rgb_to_hsla(turf_rgb),
    );
}

fn paint_waterfall_wall(
    window: &mut Window,
    top_a: (f32, f32),
    top_b: (f32, f32),
    bot_a: (f32, f32),
    bot_b: (f32, f32),
    shaded: bool,
) {
    // Bright aqua falling-water body matching original waterfall palette (#9edcf0).
    let body_rgb = if shaded {
        [0x76, 0xc3, 0xdd]
    } else {
        [0x9e, 0xdc, 0xf0]
    };
    let lip_rgb = if shaded {
        [0xb8, 0xe8, 0xf7]
    } else {
        [0xd8, 0xf4, 0xfc]
    };

    fill_quad_path(
        window,
        expand_quad([top_a, top_b, bot_b, bot_a], 0.35),
        rgb_to_hsla(body_rgb),
    );

    // Foam crest along the top spillway edge.
    let frac = 0.20f32;
    let mid_a = (
        top_a.0 + (bot_a.0 - top_a.0) * frac,
        top_a.1 + (bot_a.1 - top_a.1) * frac,
    );
    let mid_b = (
        top_b.0 + (bot_b.0 - top_b.0) * frac,
        top_b.1 + (bot_b.1 - top_b.1) * frac,
    );
    fill_quad_path(
        window,
        expand_quad([top_a, top_b, mid_b, mid_a], 0.3),
        rgb_to_hsla(lip_rgb),
    );

    // Vertical white falling-water streaks.
    let mut streaks = PathBuilder::stroke(px(1.2));
    for f in [0.24f32, 0.50f32, 0.76f32] {
        let sx = top_a.0 * (1.0 - f) + top_b.0 * f;
        let sy = top_a.1 * (1.0 - f) + top_b.1 * f;
        let ex = bot_a.0 * (1.0 - f) + bot_b.0 * f;
        let ey = bot_a.1 * (1.0 - f) + bot_b.1 * f;
        streaks.move_to(point(px(sx), px(sy)));
        streaks.line_to(point(px(ex), px(ey)));
    }
    if let Ok(path) = streaks.build() {
        window.paint_path(path, rgba(0xffffffb8));
    }

    // Soft splash foam line at the bottom edge.
    let mut foam = PathBuilder::stroke(px(1.4));
    foam.move_to(point(px(bot_a.0), px(bot_a.1)));
    foam.line_to(point(px(bot_b.0), px(bot_b.1)));
    if let Ok(path) = foam.build() {
        window.paint_path(path, rgba(0xe8fbffaa));
    }
}

/// Draw one 3D timber deck section (pilings, side skirts, planked top, bollards).
fn paint_dock_section(
    window: &mut Window,
    x0: f32,
    x1: f32,
    y0: f32,
    y1: f32,
    h_top: f32,
    cam: &MapCamera,
    vis_w: bool,
    vis_e: bool,
    vis_s: bool,
    vis_n: bool,
    draw_sides: bool,
) {
    let h_bot = 0.0;
    // Water-plane soft contact shadow beneath deck
    let w0 = project_point(x0 - 0.35, y0 - 0.35, 0.02, cam);
    let w1 = project_point(x1 + 0.35, y0 - 0.35, 0.02, cam);
    let w2 = project_point(x1 + 0.35, y1 + 0.35, 0.02, cam);
    let w3 = project_point(x0 - 0.35, y1 + 0.35, 0.02, cam);
    fill_quad_path(
        window,
        expand_quad([(w0.0, w0.1), (w1.0, w1.1), (w2.0, w2.1), (w3.0, w3.1)], 0.2),
        rgba(0x13425250).into(),
    );

    // Timber pilings standing down into the water
    if draw_sides {
        let piling_x = [x0 + 0.6, x1 - 0.6];
        let piling_y = [y0 + 0.6, y1 - 0.6];
        let mut posts = PathBuilder::stroke(px((cam.zoom * 0.42).clamp(2.2, 6.5)));
        for &px_g in &piling_x {
            for &py_g in &piling_y {
                let top = project_point(px_g, py_g, h_top, cam);
                let bot = project_point(px_g, py_g, h_bot, cam);
                posts.move_to(point(px(top.0), px(top.1)));
                posts.line_to(point(px(bot.0), px(bot.1)));
            }
        }
        if let Ok(path) = posts.build() {
            window.paint_path(path, rgb_to_hsla([0x5a, 0x3d, 0x24]));
        }
    }

    // Deck top corners: p0=SW, p1=SE, p2=NE, p3=NW
    let p0 = project_point(x0, y0, h_top, cam);
    let p1 = project_point(x1, y0, h_top, cam);
    let p2 = project_point(x1, y1, h_top, cam);
    let p3 = project_point(x0, y1, h_top, cam);

    // Side fascia / timber skirts
    if draw_sides {
        let skirt_bot = (h_top - 0.42).max(0.0);
        let side_x = rgb_to_hsla([0x7c, 0x55, 0x32]);
        let side_z = rgb_to_hsla([0x9c, 0x70, 0x45]);
        if vis_w {
            let b0 = project_point(x0, y0, skirt_bot, cam);
            let b3 = project_point(x0, y1, skirt_bot, cam);
            fill_quad_path(window, expand_quad([(p3.0, p3.1), (p0.0, p0.1), (b0.0, b0.1), (b3.0, b3.1)], 0.35), side_x);
        }
        if vis_e {
            let b1 = project_point(x1, y0, skirt_bot, cam);
            let b2 = project_point(x1, y1, skirt_bot, cam);
            fill_quad_path(window, expand_quad([(p1.0, p1.1), (p2.0, p2.1), (b2.0, b2.1), (b1.0, b1.1)], 0.35), side_x);
        }
        if vis_s {
            let b0 = project_point(x0, y0, skirt_bot, cam);
            let b1 = project_point(x1, y0, skirt_bot, cam);
            fill_quad_path(window, expand_quad([(p0.0, p0.1), (p1.0, p1.1), (b1.0, b1.1), (b0.0, b0.1)], 0.35), side_z);
        }
        if vis_n {
            let b3 = project_point(x0, y1, skirt_bot, cam);
            let b2 = project_point(x1, y1, skirt_bot, cam);
            fill_quad_path(window, expand_quad([(p3.0, p3.1), (p2.0, p2.1), (b2.0, b2.1), (b3.0, b3.1)], 0.35), side_z);
        }
    }

    // Warm sunlit cedar deck surface
    fill_quad_path(
        window,
        expand_quad([(p0.0, p0.1), (p1.0, p1.1), (p2.0, p2.1), (p3.0, p3.1)], 0.4),
        rgb_to_hsla([0xd4, 0xa9, 0x76]),
    );

    // Subtle timber plank seams running east-west
    let mut planks = PathBuilder::stroke(px(0.9));
    let mut gy = y0 + 1.4;
    while gy < y1 - 0.5 {
        let a = project_point(x0 + 0.15, gy, h_top + 0.01, cam);
        let b = project_point(x1 - 0.15, gy, h_top + 0.01, cam);
        planks.move_to(point(px(a.0), px(a.1)));
        planks.line_to(point(px(b.0), px(b.1)));
        gy += 1.45;
    }
    if let Ok(path) = planks.build() {
        window.paint_path(path, rgba(0x7c542e48));
    }

    // Crisp outer rim edge
    let mut rim = PathBuilder::stroke(px(1.2));
    rim.move_to(point(px(p0.0), px(p0.1)));
    rim.line_to(point(px(p1.0), px(p1.1)));
    rim.line_to(point(px(p2.0), px(p2.1)));
    rim.line_to(point(px(p3.0), px(p3.1)));
    rim.close();
    if let Ok(path) = rim.build() {
        window.paint_path(path, rgb_to_hsla([0xe8, 0xc7, 0x9b]));
    }

    // Corner bollards
    let br = (cam.zoom * 0.24).clamp(1.8, 3.8);
    for &(bx, by) in &[(x0 + 0.45, y0 + 0.45), (x1 - 0.45, y0 + 0.45), (x0 + 0.45, y1 - 0.45), (x1 - 0.45, y1 - 0.45)] {
        let bp = project_point(bx, by, h_top + 0.18, cam);
        window.paint_quad(gpui::quad(
            Bounds::new(point(px(bp.0 - br), px(bp.1 - br)), size(px(br * 2.0), px(br * 2.0))),
            Corners::all(px(br)),
            rgb_to_hsla([0x8b, 0x62, 0x3b]),
            gpui::Edges::all(px(0.8)),
            rgb_to_hsla([0xeb, 0xd1, 0xad]),
            gpui::BorderStyle::Solid,
        ));
    }
}

/// Detect and render the station wooden pier/dock anchored to entity `80005`.
fn paint_station_dock(
    window: &mut Window,
    snap: &ppmap_core::CaptureSnapshot,
    terrain: &ppmap_core::RenderedTerrain,
    cam: &MapCamera,
    vis_w: bool,
    vis_e: bool,
    vis_s: bool,
    vis_n: bool,
    draw_cliffs: bool,
) {
    let Some(station) = snap.entities.iter().find(|e| {
        e.config_id == 80005 || e.asset_path.ends_with("80005_Env_904AreaBldg_station")
    }) else {
        return;
    };
    let [dx, dy] = station.grid_xy;

    // Extend south boarding pier toward Car_Dock boat berths if present.
    let south_y = snap
        .entities
        .iter()
        .filter(|e| e.asset_path.ends_with("Car_Dock"))
        .map(|e| e.grid_xy[1])
        .fold(f32::INFINITY, f32::min);
    let south_tip = if south_y.is_finite() {
        (south_y - 0.5).clamp(dy - 17.5, dy - 9.0)
    } else {
        dy - 14.5
    };

    // Scan northward to connect cleanly to the nearest beach/land tile.
    let mut shore_y = dy + 17.5;
    'scan: for step_y in 6..=26 {
        let gy = dy + step_y as f32;
        for step_x in -6..=2 {
            let gx = dx + step_x as f32;
            let tx = (gx - terrain.origin_grid[0] - terrain.crop_min[0] as f32) as isize;
            let ty = (gy - terrain.origin_grid[1] - terrain.crop_min[1] as f32) as isize;
            if tx >= 0
                && ty >= 0
                && let Some((ct, _, _)) = terrain.cell_at(tx as usize, ty as usize)
                && matches!(
                    ct,
                    ppmap_core::TerrainCellType::Beach | ppmap_core::TerrainCellType::Land
                )
            {
                shore_y = gy + 0.8;
                break 'scan;
            }
        }
    }

    let mut sections = [
        // North approach walkway connecting shoreline to main deck
        (dx - 7.5, dx + 2.5, dy + 6.0, shore_y, 0.68f32),
        // Main station platform (holds 80005, 10741, 10742, 10708)
        (dx - 14.5, dx + 9.5, dy - 7.5, dy + 6.5, 0.72f32),
        // South boarding pier down to Car_Dock
        (dx + 0.5, dx + 6.5, south_tip, dy - 7.2, 0.62f32),
    ];
    sections.sort_by(|a, b| {
        let da = project_point((a.0 + a.1) * 0.5, (a.2 + a.3) * 0.5, a.4, cam).2;
        let db = project_point((b.0 + b.1) * 0.5, (b.2 + b.3) * 0.5, b.4, cam).2;
        db.total_cmp(&da)
    });
    for (x0, x1, y0, y1, h_top) in sections {
        paint_dock_section(window, x0, x1, y0, y1, h_top, cam, vis_w, vis_e, vis_s, vis_n, draw_cliffs);
    }
}

struct DrawnMarker {
    depth: f32,
    sx: f32,
    sy: f32,
    isz: f32,
    hit_r: f32,
    color: Hsla,
    rarity_rank: Option<u8>,
    is_npc: bool,
    is_special: bool,
    is_selected: bool,
    is_hovered: bool,
    icon_url: Option<String>,
    item: SelectedItem,
}

pub fn render_map_view(
    app: &mut PpMapApp,
    window: &Window,
    cx: &mut Context<PpMapApp>,
) -> impl IntoElement {
    let tokens = app.tokens(window);
    let locale = app.locale();
    let s = ui_strings(locale);

    // Iridescent creature alert banner
    let rainbow_names: Vec<String> = app
        .snapshot
        .as_ref()
        .map(|snap| {
            snap.fish_groups
                .iter()
                .filter(|g| g.rainbow)
                .map(|g| {
                    let cfg = g.fish_config.unwrap_or(g.shadow_config);
                    app.miracle_index
                        .as_ref()
                        .and_then(|idx| idx.display_name(cfg, locale).map(String::from))
                        .unwrap_or_else(|| format!("#{cfg}"))
                })
                .collect()
        })
        .unwrap_or_default();

    let mut root = div().flex().flex_col().flex_1().min_h_0().gap(px(space::X3));

    if !rainbow_names.is_empty() {
        root = root.child(callout(
            format!("✦ {}: {}", s.rainbow_banner, rainbow_names.join(", ")),
            Tone::Warning,
            &tokens,
        ));
    }

    let counts = app.snapshot.as_ref().map(|sn| {
        format!(
            "{} entities · {} fish groups · {} ms",
            sn.entities.len(),
            sn.fish_groups.len(),
            sn.elapsed_ms
        )
    });

    let capture_label = if app.capturing {
        s.capturing
    } else {
        s.capture_once
    };
    let auto_label = if app.auto_enabled {
        s.stop_auto
    } else {
        s.auto_capture
    };

    // Compact top toolbar
    let toolbar = div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(space::X2))
        .px(px(space::X3))
        .py(px(space::X2))
        .rounded(px(radius::R3))
        .bg(tokens.bg_layer_default)
        .border_1()
        .border_color(tokens.stroke_neutral_subtle)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(space::X2))
                .child(
                    action_button("btn-capture-once", capture_label, ButtonVariant::BrandSolid, &tokens)
                        .on_click(cx.listener(|this, _, _, cx| this.trigger_map_capture(cx))),
                )
                .child(
                    action_button(
                        "btn-auto-toggle",
                        format!("{} ({}s)", auto_label, app.settings.auto_interval_secs),
                        if app.auto_enabled {
                            ButtonVariant::CriticalWeak
                        } else {
                            ButtonVariant::NeutralWeak
                        },
                        &tokens,
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_auto_capture(cx))),
                )
                .child(
                    segmented_shell(&tokens)
                        .child(
                            segmented_item("iv-5", "5s", app.settings.auto_interval_secs == 5, &tokens)
                                .on_click(cx.listener(|this, _, _, cx| this.set_auto_interval(5, cx))),
                        )
                        .child(
                            segmented_item("iv-10", "10s", app.settings.auto_interval_secs == 10, &tokens)
                                .on_click(cx.listener(|this, _, _, cx| this.set_auto_interval(10, cx))),
                        )
                        .child(
                            segmented_item("iv-15", "15s", app.settings.auto_interval_secs == 15, &tokens)
                                .on_click(cx.listener(|this, _, _, cx| this.set_auto_interval(15, cx))),
                        ),
                )
                .when_some(counts, |el, txt| {
                    el.child(
                        div()
                            .pl(px(space::X1))
                            .text_size(px(font::T1))
                            .text_color(tokens.fg_neutral_subtle)
                            .child(txt),
                    )
                }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(space::X2))
                .child(
                    segmented_shell(&tokens)
                        .child(
                            segmented_item("ext-main", s.view_island, app.map_extent == MapExtent::Island, &tokens)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.map_extent = MapExtent::Island;
                                    this.target_pitch = 0.88;
                                    this.ensure_camera_anim(cx);
                                })),
                        )
                        .child(
                            segmented_item("ext-plan", s.view_plan, app.map_extent == MapExtent::Plan, &tokens)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.map_extent = MapExtent::Plan;
                                    this.target_pitch = std::f32::consts::FRAC_PI_2 - 0.01;
                                    this.target_yaw = 0.0;
                                    this.ensure_camera_anim(cx);
                                })),
                        ),
                )
                .child(
                    action_button("btn-reset-view", s.reset, ButtonVariant::Ghost, &tokens)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.fit_camera_to_terrain(true, cx);
                        })),
                ),
        );

    root = root.child(toolbar);

    if let Some(err) = &app.last_error {
        root = root.child(callout(err.clone(), Tone::Critical, &tokens));
    }

    // Prepare immutable render snapshot for GPU canvas closure
    let terrain_arc = app.terrain.clone();
    let snap_arc = app.snapshot.clone();
    let miracle_arc = app.miracle_index.clone();
    let yaw = app.map_yaw;
    let pitch = app.map_pitch;
    let zoom = app.map_zoom;
    let pan = app.map_pan;
    let hidden_cats = app.hidden_categories.clone();
    let filter_star = app.filter_star;
    let filter_rainbow = app.filter_rainbow;
    let filter_king = app.filter_king;
    let filter_uncollected = app.filter_uncollected;
    let hide_privacy = app.settings.hide_player_privacy;
    let codex_map = app.codex.clone();
    let icon_badge_bg: Hsla = rgb(0xffffff).into();
    let icon_badge_border = tokens.stroke_neutral_muted;
    let brand_color = tokens.bg_brand_solid;
    let is_dark = matches!(tokens.mode, ThemeMode::Dark);
    let selected_guid = app.selected_item.as_ref().map(|i| i.guid.clone());
    let hovered_guid = app.hovered_item.as_ref().map(|(_, i)| i.guid.clone());

    let ocean_bg = if is_dark {
        linear_gradient(
            180.0,
            linear_color_stop(rgb(0x0c2d3a), 0.0),
            linear_color_stop(rgb(0x185165), 1.0),
        )
    } else {
        linear_gradient(
            180.0,
            linear_color_stop(rgb(0x287891), 0.0),
            linear_color_stop(rgb(0x4ea6ba), 1.0),
        )
    };

    let icon_lookup: std::collections::HashMap<String, Arc<RenderImage>> = app
        .render_images
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let stage_bounds_cell = app.last_stage_bounds.clone();
    let markers_cell = app.last_markers.clone();

    let map_stage = div()
        .id("map-stage")
        .relative()
        .flex_1()
        .min_w_0()
        .h_full()
        .rounded(px(radius::R3))
        .bg(ocean_bg)
        .border_1()
        .border_color(tokens.stroke_neutral_subtle)
        .overflow_hidden()
        .cursor(if app.dragging_pan || app.dragging_rotate {
            gpui::CursorStyle::ClosedHand
        } else if app.hovered_item.is_some() {
            gpui::CursorStyle::PointingHand
        } else {
            gpui::CursorStyle::OpenHand
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, ev: &gpui::MouseDownEvent, _, _| {
                let orbit = ev.modifiers.shift
                    || (this.map_extent != MapExtent::Plan
                        && this.mouse_mode == MouseDragMode::OrbitFirst);
                this.dragging_rotate = orbit;
                this.dragging_pan = !orbit;
                this.drag_moved = false;
                this.pointer_down_pos = Some(ev.position);
                this.last_mouse = Some(ev.position);
            }),
        )
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, ev: &gpui::MouseDownEvent, _, _| {
                let pan = this.map_extent == MapExtent::Plan
                    || this.mouse_mode == MouseDragMode::OrbitFirst;
                this.dragging_pan = pan;
                this.dragging_rotate = !pan;
                this.drag_moved = false;
                this.pointer_down_pos = Some(ev.position);
                this.last_mouse = Some(ev.position);
            }),
        )
        .on_mouse_down(
            MouseButton::Middle,
            cx.listener(|this, ev: &gpui::MouseDownEvent, _, _| {
                this.dragging_rotate = true;
                this.dragging_pan = false;
                this.drag_moved = false;
                this.pointer_down_pos = Some(ev.position);
                this.last_mouse = Some(ev.position);
            }),
        )
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|this, ev: &gpui::MouseUpEvent, _, cx| {
                let was_click = !this.drag_moved;
                this.end_drag();
                if was_click {
                    this.selected_item = this.hit_test_marker(ev.position);
                }
                cx.notify();
            }),
        )
        .on_mouse_up(
            MouseButton::Right,
            cx.listener(|this, _, _, cx| {
                this.end_drag();
                cx.notify();
            }),
        )
        .on_mouse_up(
            MouseButton::Middle,
            cx.listener(|this, _, _, cx| {
                this.end_drag();
                cx.notify();
            }),
        )
        .on_mouse_up_out(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.end_drag();
                cx.notify();
            }),
        )
        .on_mouse_up_out(
            MouseButton::Right,
            cx.listener(|this, _, _, cx| {
                this.end_drag();
                cx.notify();
            }),
        )
        .on_mouse_move(cx.listener(|this, ev: &gpui::MouseMoveEvent, _, cx| {
            if let (Some(prev), Some(down)) = (this.last_mouse, this.pointer_down_pos) {
                if !this.drag_moved {
                    let dist = (f32::from(ev.position.x - down.x).powi(2)
                        + f32::from(ev.position.y - down.y).powi(2))
                    .sqrt();
                    if dist >= DRAG_DEADZONE_PX {
                        this.drag_moved = true;
                    }
                }
                if this.drag_moved {
                    let dx = f32::from(ev.position.x - prev.x);
                    let dy = f32::from(ev.position.y - prev.y);
                    if this.dragging_rotate {
                        this.map_yaw += dx * 0.0075;
                        this.map_pitch = (this.map_pitch + dy * 0.0075).clamp(0.28, 1.55);
                        this.target_yaw = this.map_yaw;
                        this.target_pitch = this.map_pitch;
                        this.hovered_item = None;
                    } else if this.dragging_pan {
                        this.pan_by_screen_delta(dx, dy);
                        this.hovered_item = None;
                    }
                    cx.notify();
                }
                this.last_mouse = Some(ev.position);
            } else {
                let hit = this.hit_test_marker(ev.position);
                let changed = hit.as_ref().map(|h| &h.guid)
                    != this.hovered_item.as_ref().map(|(_, h)| &h.guid);
                this.hovered_item = hit.map(|h| (ev.position, h));
                if changed {
                    cx.notify();
                }
            }
        }))
        .on_scroll(cx.listener(|this, ev: &gpui::ScrollEvent, _, cx| {
            let delta = ev.delta.pixel_delta(px(28.0));
            let dy = f32::from(delta.y);
            if dy.abs() > 0.01 {
                let factor = if dy > 0.0 { 1.15 } else { 0.87 };
                this.zoom_at_cursor(ev.position, factor, cx);
            }
        }))
        .child(
            canvas(
                move |bounds, _window, _cx| {
                    if let Ok(mut b) = stage_bounds_cell.lock() {
                        *b = Some(bounds);
                    }
                    bounds
                },
                move |bounds, _, window, _cx| {
                    let mut hit_list: Vec<HitMarker> = Vec::new();
                    let Some(ref terrain) = terrain_arc else {
                        if let Ok(mut m) = markers_cell.lock() {
                            m.clear();
                        }
                        return;
                    };

                    let [cx0, cy0] = terrain.island_center();
                    let cam = MapCamera {
                        center: [cx0 + pan[0], cy0 + pan[1]],
                        yaw,
                        pitch,
                        zoom,
                        bounds,
                    };

                    // Camera direction in (dx, dz) plane where dz = -(gy - cy).
                    // Camera sits at +rz = (sin(yaw), cos(yaw)).
                    let cy_v = yaw.cos();
                    let sy_v = yaw.sin();
                    let vis_w = sy_v < 0.12;   // West face (-X, normal -1,0)
                    let vis_e = sy_v > -0.12;  // East face (+X, normal +1,0)
                    let vis_s = cy_v > -0.12;  // South face (y-1, +dz, normal 0,+1)
                    let vis_n = cy_v < 0.12;   // North face (y+1, -dz, normal 0,-1)
                    let draw_cliffs = pitch < 1.48;

                    let left_lim = f32::from(bounds.origin.x) - 48.0;
                    let right_lim = f32::from(bounds.origin.x + bounds.size.width) + 48.0;
                    let top_lim = f32::from(bounds.origin.y) - 48.0;
                    let bot_lim = f32::from(bounds.origin.y + bounds.size.height) + 48.0;

                    // Adaptive LOD for huge home maps while keeping small islets full detail
                    let step: u32 = if terrain.width.max(terrain.height) > 220 && zoom < 6.5 {
                        2
                    } else {
                        1
                    };
                    let half = step as f32 * 0.5;

                    // Gather visible cells and sort back-to-front (Painter's algorithm)
                    let mut visible: Vec<(f32, &TerrainCell)> =
                        Vec::with_capacity(terrain.mesh_cells.len());
                    for cell in &terrain.mesh_cells {
                        if step > 1 && (cell.x % step != 0 || cell.y % step != 0) {
                            continue;
                        }
                        let (sx, sy, depth) = project_point(cell.gx + 0.5, cell.gy + 0.5, cell.h, &cam);
                        if sx < left_lim || sx > right_lim || sy < top_lim || sy > bot_lim {
                            continue;
                        }
                        visible.push((depth, cell));
                    }
                    visible.sort_by(|a, b| b.0.total_cmp(&a.0));

                    for &(_, cell) in &visible {
                        let gx = cell.gx + 0.5;
                        let gy = cell.gy + 0.5;
                        let h = cell.h;
                        // Top quad corners in (gx, gy): p0=SW, p1=SE, p2=NE, p3=NW
                        let p0 = project_point(gx - half, gy - half, h, &cam);
                        let p1 = project_point(gx + half, gy - half, h, &cam);
                        let p2 = project_point(gx + half, gy + half, h, &cam);
                        let p3 = project_point(gx - half, gy + half, h, &cam);

                        // Exposed back-face-culled cliff walls (grass lip + soil wall)
                        // neighbor_h order from terrain.rs: [0]=W(x-1), [1]=E(x+1), [2]=S(y-1), [3]=N(y+1)
                        if draw_cliffs && h > 0.25 {
                            if vis_w && cell.has_drop[0] {
                                let b0 = project_point(gx - half, gy - half, cell.neighbor_h[0], &cam);
                                let b3 = project_point(gx - half, gy + half, cell.neighbor_h[0], &cam);
                                if cell.is_waterfall[0] {
                                    paint_waterfall_wall(window, (p3.0, p3.1), (p0.0, p0.1), (b3.0, b3.1), (b0.0, b0.1), true);
                                } else {
                                    paint_cliff_wall(window, (p3.0, p3.1), (p0.0, p0.1), (b3.0, b3.1), (b0.0, b0.1), cell.turf_rgb_x, cell.soil_rgb_x);
                                }
                            }
                            if vis_e && cell.has_drop[1] {
                                let b1 = project_point(gx + half, gy - half, cell.neighbor_h[1], &cam);
                                let b2 = project_point(gx + half, gy + half, cell.neighbor_h[1], &cam);
                                if cell.is_waterfall[1] {
                                    paint_waterfall_wall(window, (p1.0, p1.1), (p2.0, p2.1), (b1.0, b1.1), (b2.0, b2.1), true);
                                } else {
                                    paint_cliff_wall(window, (p1.0, p1.1), (p2.0, p2.1), (b1.0, b1.1), (b2.0, b2.1), cell.turf_rgb_x, cell.soil_rgb_x);
                                }
                            }
                            if vis_s && cell.has_drop[2] {
                                let b0 = project_point(gx - half, gy - half, cell.neighbor_h[2], &cam);
                                let b1 = project_point(gx + half, gy - half, cell.neighbor_h[2], &cam);
                                if cell.is_waterfall[2] {
                                    paint_waterfall_wall(window, (p0.0, p0.1), (p1.0, p1.1), (b0.0, b0.1), (b1.0, b1.1), false);
                                } else {
                                    paint_cliff_wall(window, (p0.0, p0.1), (p1.0, p1.1), (b0.0, b0.1), (b1.0, b1.1), cell.turf_rgb_z, cell.soil_rgb_z);
                                }
                            }
                            if vis_n && cell.has_drop[3] {
                                let b3 = project_point(gx - half, gy + half, cell.neighbor_h[3], &cam);
                                let b2 = project_point(gx + half, gy + half, cell.neighbor_h[3], &cam);
                                if cell.is_waterfall[3] {
                                    paint_waterfall_wall(window, (p3.0, p3.1), (p2.0, p2.1), (b3.0, b3.1), (b2.0, b2.1), false);
                                } else {
                                    paint_cliff_wall(window, (p3.0, p3.1), (p2.0, p2.1), (b3.0, b3.1), (b2.0, b2.1), cell.turf_rgb_z, cell.soil_rgb_z);
                                }
                            }
                        }

                        // Seamless top quad (+0.58px expansion prevents AA gaps)
                        let top = expand_quad([(p0.0, p0.1), (p1.0, p1.1), (p2.0, p2.1), (p3.0, p3.1)], 0.58);
                        fill_quad_path(window, top, rgb_to_hsla(cell.top_rgb));

                        // Subtle crisp sunlit rim highlight on exposed cliff edges
                        if draw_cliffs && cell.cell_type == ppmap_core::TerrainCellType::Land && cell.has_drop.iter().any(|&d| d) {
                            let rim = rgb_to_hsla([
                                cell.top_rgb[0].saturating_add(16),
                                cell.top_rgb[1].saturating_add(16),
                                cell.top_rgb[2].saturating_add(12),
                            ]);
                            let mut rim_pb = PathBuilder::stroke(px(1.0));
                            if vis_s && cell.has_drop[2] {
                                rim_pb.move_to(point(px(p0.0), px(p0.1)));
                                rim_pb.line_to(point(px(p1.0), px(p1.1)));
                            }
                            if vis_e && cell.has_drop[1] {
                                rim_pb.move_to(point(px(p1.0), px(p1.1)));
                                rim_pb.line_to(point(px(p2.0), px(p2.1)));
                            }
                            if vis_w && cell.has_drop[0] {
                                rim_pb.move_to(point(px(p3.0), px(p3.1)));
                                rim_pb.line_to(point(px(p0.0), px(p0.1)));
                            }
                            if vis_n && cell.has_drop[3] {
                                rim_pb.move_to(point(px(p3.0), px(p3.1)));
                                rim_pb.line_to(point(px(p2.0), px(p2.1)));
                            }
                            if let Ok(path) = rim_pb.build() {
                                window.paint_path(path, rim);
                            }
                        }
                    }

                    // Collect & depth-sort markers (far -> near)
                    if let Some(ref snap) = snap_arc {
                        // Render wooden station dock/pier over the sea bay before entity markers.
                        paint_station_dock(window, snap, terrain, &cam, vis_w, vis_e, vis_s, vis_n, draw_cliffs);

                        // Map fish shadow GUID -> matched logical FishGroup (carries real species cfg, star, rainbow, king!)
                        let mut fish_by_guid: HashMap<&str, &FishGroup> = HashMap::new();
                        for fg in &snap.fish_groups {
                            for sg in &fg.shadow_guids {
                                fish_by_guid.insert(sg.as_str(), fg);
                            }
                        }

                        // Map player entity GUID -> PlayerState (carries real nickname & UID!)
                        let mut player_by_guid: HashMap<&str, &ppmap_core::PlayerState> = HashMap::new();
                        if !snap.player.guid.is_empty() {
                            player_by_guid.insert(snap.player.guid.as_str(), &snap.player);
                        }
                        for op in &snap.other_players {
                            if !op.guid.is_empty() {
                                player_by_guid.insert(op.guid.as_str(), op);
                            }
                        }

                        let mut markers: Vec<DrawnMarker> = Vec::with_capacity(snap.entities.len());
                        for e in &snap.entities {
                            // Never render unclassified/hidden internal categories (e.g. logical fish with empty asset_path).
                            if !EntityCategory::LEGEND_ORDER.contains(&e.category) {
                                continue;
                            }
                            if hidden_cats.contains(&e.category) {
                                continue;
                            }

                            let matched_fish = fish_by_guid.get(e.guid.as_str()).copied();
                            let is_fish_shadow = e.asset_path.to_ascii_lowercase().contains("3_fish")
                                && e.asset_path.to_ascii_lowercase().contains("shadow");
                            let effective_cfg = matched_fish
                                .and_then(|fg| fg.fish_config)
                                .unwrap_or(e.config_id);
                            let is_fish = matched_fish.is_some()
                                || is_fish_shadow
                                || (41000..=41500).contains(&effective_cfg);

                            let fish_star = if let Some(fg) = matched_fish {
                                fg.star
                            } else if is_fish {
                                ppmap_core::fish_star_from_scale(e.size_scale)
                            } else {
                                None
                            };
                            let is_rainbow = matched_fish.is_some_and(|fg| fg.rainbow)
                                || (is_fish && e.color_id != 0);
                            let is_king = matched_fish.is_some_and(|fg| fg.is_fish_king)
                                || (is_fish && e.is_fish_king);
                            let codex_star = codex_map.get(&effective_cfg).copied().unwrap_or(0);

                            // Creature filters apply cleanly to all Creature entities.
                            if e.category == EntityCategory::Creature {
                                if let Some(req_star) = filter_star {
                                    let st = fish_star.or_else(|| (codex_star > 0).then_some(codex_star));
                                    if st != Some(req_star) {
                                        continue;
                                    }
                                }
                                if filter_rainbow && !is_rainbow {
                                    continue;
                                }
                                if filter_king && !is_king {
                                    continue;
                                }
                                if filter_uncollected && codex_star > 0 {
                                    continue;
                                }
                            }

                            let (sx, sy, depth) = project_point(
                                e.grid_xy[0],
                                e.grid_xy[1],
                                e.world_xyz[1] * 1.45 + 1.15,
                                &cam,
                            );
                            if sx < left_lim || sx > right_lim || sy < top_lim || sy > bot_lim {
                                continue;
                            }

                            let preferred_kind = match e.category {
                                EntityCategory::Npc => Some("neighbor"),
                                EntityCategory::Furniture => Some("furniture"),
                                EntityCategory::Creature => Some("critter"),
                                EntityCategory::Crop => Some("crop"),
                                EntityCategory::Item => Some("item"),
                                _ => None,
                            };
                            let entry_meta = if e.category == EntityCategory::OtherPlayer {
                                None
                            } else {
                                miracle_arc.as_ref().and_then(|idx| {
                                    preferred_kind
                                        .and_then(|k| idx.lookup_kind_config(k, effective_cfg))
                                        .or_else(|| idx.lookup_by_config(effective_cfg))
                                        .or_else(|| {
                                            crate::app::asset_numeric_id(&e.asset_path).and_then(|aid| {
                                                preferred_kind
                                                    .and_then(|k| idx.lookup_kind_config(k, aid))
                                                    .or_else(|| idx.lookup_by_config(aid))
                                            })
                                        })
                                })
                            };
                            let icon_url = entry_meta.and_then(MiracleIndex::entry_icon_url);
                            let player_uid = if e.category == EntityCategory::OtherPlayer {
                                player_by_guid
                                    .get(e.guid.as_str())
                                    .map(|p| p.uid)
                                    .filter(|&u| u > 0)
                            } else {
                                None
                            };
                            let title = if e.category == EntityCategory::OtherPlayer {
                                if let Some(p) = player_by_guid.get(e.guid.as_str()) {
                                    if hide_privacy {
                                        "••••••".to_string()
                                    } else if !p.nickname.is_empty() {
                                        p.nickname.clone()
                                    } else if p.uid > 0 {
                                        format!("UID {}", p.uid)
                                    } else {
                                        category_label(e.category, locale).to_string()
                                    }
                                } else {
                                    category_label(e.category, locale).to_string()
                                }
                            } else {
                                entry_meta
                                    .map(|m| m.name.resolve(locale).to_string())
                                    .filter(|n| !n.is_empty())
                                    .unwrap_or_else(|| {
                                        if effective_cfg > 0 {
                                            format!("{} #{}", category_label(e.category, locale), effective_cfg)
                                        } else {
                                            category_label(e.category, locale).to_string()
                                        }
                                    })
                            };
                            let desc = entry_meta
                                .map(|m| m.description.resolve(locale).to_string())
                                .unwrap_or_default();
                            let star_val = fish_star.or_else(|| (codex_star > 0).then_some(codex_star));
                            let rarity_rank = if e.category == EntityCategory::Creature {
                                entry_meta
                                    .filter(|m| m.kind == "critter")
                                    .and_then(|m| m.rarity_stars())
                            } else {
                                None
                            };
                            let display_id = if e.category == EntityCategory::OtherPlayer {
                                None
                            } else if effective_cfg > 0 {
                                Some(effective_cfg)
                            } else {
                                crate::app::asset_numeric_id(&e.asset_path)
                            };
                            let is_special = is_king || is_rainbow;
                            let is_selected = selected_guid.as_deref() == Some(e.guid.as_str());
                            let is_hovered = hovered_guid.as_deref() == Some(e.guid.as_str());
                            let base_isz = if is_special { 36.0f32 } else { 30.0f32 };
                            let isz = if is_selected || is_hovered {
                                base_isz + 6.0
                            } else {
                                base_isz
                            };
                            let has_icon = icon_url.as_deref().is_some_and(|u| icon_lookup.contains_key(u));
                            let hit_r = if has_icon { isz * 0.54 } else { 10.0 };

                            markers.push(DrawnMarker {
                                depth,
                                sx,
                                sy,
                                isz,
                                hit_r,
                                color: rgb(category_color_hex(e.category)).into(),
                                rarity_rank,
                                is_npc: e.category == EntityCategory::Npc,
                                is_special,
                                is_selected,
                                is_hovered,
                                icon_url: icon_url.clone(),
                                item: SelectedItem {
                                    guid: e.guid.clone(),
                                    title,
                                    subtitle: format!(
                                        "{} · ({:.1}, {:.1})",
                                        category_label(e.category, locale),
                                        e.grid_xy[0],
                                        e.grid_xy[1]
                                    ),
                                    description: desc,
                                    stars: star_val,
                                    rainbow: is_rainbow,
                                    is_king,
                                    rarity_rank,
                                    config_id: display_id,
                                    uid: player_uid,
                                    icon_url,
                                },
                            });
                        }

                        markers.sort_by(|a, b| b.depth.total_cmp(&a.depth));

                        for m in markers {
                            hit_list.push(HitMarker {
                                x: m.sx,
                                y: m.sy,
                                radius: m.hit_r,
                                item: m.item,
                            });

                            // Shadow removed as requested.
                            if let Some(ref url) = m.icon_url
                                && let Some(ri) = icon_lookup.get(url)
                            {
                                let border_col: Hsla = if m.is_selected {
                                    brand_color
                                } else if m.is_hovered || m.is_special {
                                    rgb(0xffb84d).into()
                                } else {
                                    icon_badge_border
                                };
                                let bw = if m.is_selected || m.is_hovered || m.is_special {
                                    2.2
                                } else {
                                    1.0
                                };
                                if !m.is_npc {
                                    let badge_bg: Hsla = match m.rarity_rank {
                                        Some(2) => rgb(0x9f85a5).into(),
                                        Some(3) => rgb(0xd3a63c).into(),
                                        _ => icon_badge_bg,
                                    };
                                    window.paint_quad(gpui::quad(
                                        Bounds::new(
                                            point(px(m.sx - m.isz * 0.5 - 2.0), px(m.sy - m.isz * 0.5 - 2.0)),
                                            size(px(m.isz + 4.0), px(m.isz + 4.0)),
                                        ),
                                        Corners::all(px(9.0)),
                                        badge_bg,
                                        gpui::Edges::all(px(bw)),
                                        border_col,
                                        gpui::BorderStyle::Solid,
                                    ));
                                }
                                let _ = window.paint_image(
                                    bounds,
                                    Bounds::new(
                                        point(px(m.sx - m.isz * 0.5), px(m.sy - m.isz * 0.5)),
                                        size(px(m.isz), px(m.isz)),
                                    ),
                                    Corners::all(px(if m.is_npc { 0.0 } else { 7.0 })),
                                    ri.clone(),
                                    0,
                                    false,
                                );
                            } else {
                                let r = if m.is_special || m.is_selected || m.is_hovered {
                                    9.5
                                } else {
                                    7.0
                                };
                                let border: Hsla = if m.is_selected {
                                    brand_color
                                } else {
                                    rgba(0xffffffdd).into()
                                };
                                window.paint_quad(gpui::quad(
                                    Bounds::new(
                                        point(px(m.sx - r), px(m.sy - r)),
                                        size(px(r * 2.0), px(r * 2.0)),
                                    ),
                                    Corners::all(px(r)),
                                    m.color,
                                    gpui::Edges::all(px(if m.is_selected { 2.5 } else { 1.5 })),
                                    border,
                                    gpui::BorderStyle::Solid,
                                ));
                            }
                        }

                        // Local player pin (respects the Legend "Player" filter toggle)
                        if !hidden_cats.contains(&EntityCategory::OtherPlayer) {
                            let (px_s, py_s, _) = project_point(
                                snap.player.grid_xy[0],
                                snap.player.grid_xy[1],
                                snap.player.world_xyz[1] * 1.45 + 1.6,
                                &cam,
                            );
                            window.paint_quad(gpui::quad(
                                Bounds::new(
                                    point(px(px_s - 15.0), px(py_s - 15.0)),
                                    size(px(30.0), px(30.0)),
                                ),
                                Corners::all(px(15.0)),
                                rgba(0xff660044),
                                gpui::Edges::all(px(1.5)),
                                rgba(0xffffffaa),
                                gpui::BorderStyle::Solid,
                            ));
                            window.paint_quad(gpui::quad(
                                Bounds::new(
                                    point(px(px_s - 9.0), px(py_s - 9.0)),
                                    size(px(18.0), px(18.0)),
                                ),
                                Corners::all(px(9.0)),
                                rgb(0xff6600),
                                gpui::Edges::all(px(2.5)),
                                rgb(0xffffff),
                                gpui::BorderStyle::Solid,
                            ));
                        }
                    }

                    if let Ok(mut m) = markers_cell.lock() {
                        *m = hit_list;
                    }
                },
            )
            .size_full(),
        );

    // Remove top-left compass and bottom-left navigation pill as requested.
    let mut stage_with_overlay = if app.terrain.is_none() {
        map_stage.child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    card(&tokens)
                        .max_w(px(380.0))
                        .items_center()
                        .child(
                            div()
                                .text_size(px(font::T5))
                                .font_weight(FontWeight::BOLD)
                                .text_color(tokens.fg_neutral)
                                .child(s.app_title),
                        )
                        .child(
                            div()
                                .text_size(px(font::T2))
                                .text_color(tokens.fg_neutral_subtle)
                                .child(s.no_map_data),
                        )
                        .child(
                            action_button("empty-capture", s.capture_once, ButtonVariant::BrandSolid, &tokens)
                                .on_click(cx.listener(|this, _, _, cx| this.trigger_map_capture(cx))),
                        ),
                ),
        )
    } else {
        map_stage
    };

    // Hover tooltip following cursor inside map stage
    if let (Some((mpos, hitem)), Some(bounds)) = (
        app.hovered_item.as_ref(),
        app.last_stage_bounds.lock().ok().and_then(|b| *b),
    ) {
        let rel_x = (f32::from(mpos.x - bounds.origin.x) + 16.0)
            .clamp(8.0, (f32::from(bounds.size.width) - 210.0).max(8.0));
        let rel_y = (f32::from(mpos.y - bounds.origin.y) - 46.0)
            .clamp(8.0, (f32::from(bounds.size.height) - 64.0).max(8.0));
        let cat_only = hitem
            .subtitle
            .split(" · ")
            .next()
            .unwrap_or(&hitem.subtitle)
            .to_string();
        let mut tip = div()
            .absolute()
            .left(px(rel_x))
            .top(px(rel_y))
            .px(px(space::X2_5))
            .py(px(space::X1_5))
            .rounded(px(radius::R2_5))
            .bg(tokens.bg_layer_floating)
            .border_1()
            .border_color(tokens.stroke_neutral_muted)
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(
                div()
                    .text_size(px(font::T2))
                    .font_weight(FontWeight::BOLD)
                    .text_color(tokens.fg_neutral)
                    .child(hitem.title.clone()),
            )
            .child(
                div()
                    .text_size(px(font::T1))
                    .text_color(tokens.fg_neutral_subtle)
                    .child(cat_only),
            );
        if let Some(uid) = hitem.uid
            && !app.settings.hide_player_privacy
        {
            tip = tip.child(
                div()
                    .text_size(px(font::T1))
                    .text_color(tokens.fg_neutral_subtle)
                    .child(format!("UID {uid}")),
            );
        }
        if let Some(st) = hitem.stars
            && st > 0
        {
            tip = tip.child(render_stars(st, &tokens));
        }
        if hitem.rainbow || hitem.is_king {
            let mut tags = div().flex().gap(px(space::X1));
            if hitem.rainbow {
                tags = tags.child(badge(s.rainbow, Tone::Warning, &tokens));
            }
            if hitem.is_king {
                tags = tags.child(badge(s.fish_king, Tone::Brand, &tokens));
            }
            tip = tip.child(tags);
        }
        stage_with_overlay = stage_with_overlay.child(tip);
    }

    // Right sidebar cards
    let bio_card = card(&tokens)
        .child(card_header(
            s.creatures,
            Some(
                action_button("bio-reset", s.reset, ButtonVariant::Ghost, &tokens)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.filter_star = None;
                        this.filter_rainbow = false;
                        this.filter_king = false;
                        this.filter_uncollected = false;
                        cx.notify();
                    }))
                    .into_any_element(),
            ),
            &tokens,
        ))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(space::X1_5))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(space::X1_5))
                        .child(chip("star-all", s.all, app.filter_star.is_none(), &tokens).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.filter_star = None;
                                cx.notify();
                            }),
                        ))
                        .child(chip("star-1", "1★", app.filter_star == Some(1), &tokens).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.filter_star = Some(1);
                                cx.notify();
                            }),
                        ))
                        .child(chip("star-2", "2★", app.filter_star == Some(2), &tokens).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.filter_star = Some(2);
                                cx.notify();
                            }),
                        ))
                        .child(chip("star-3", "3★", app.filter_star == Some(3), &tokens).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.filter_star = Some(3);
                                cx.notify();
                            }),
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(space::X1_5))
                        .child(chip("f-rainbow", s.rainbow, app.filter_rainbow, &tokens).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.filter_rainbow = !this.filter_rainbow;
                                cx.notify();
                            }),
                        ))
                        .child(chip("f-king", s.fish_king, app.filter_king, &tokens).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.filter_king = !this.filter_king;
                                cx.notify();
                            }),
                        ))
                        .child(chip("f-uncol", s.uncollected, app.filter_uncollected, &tokens).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.filter_uncollected = !this.filter_uncollected;
                                cx.notify();
                            }),
                        )),
                ),
        );

    let mut legend_chips = div().flex().flex_wrap().gap(px(space::X1_5));
    for &cat in EntityCategory::LEGEND_ORDER {
        let active = !app.hidden_categories.contains(&cat);
        let cid = format!("leg-{}", cat.as_str());
        let lbl = category_label(cat, locale);
        legend_chips = legend_chips.child(chip(cid, lbl, active, &tokens).on_click(
            cx.listener(move |this, _, _, cx| {
                if !this.hidden_categories.remove(&cat) {
                    this.hidden_categories.insert(cat);
                }
                cx.notify();
            }),
        ));
    }
    let all_hidden = EntityCategory::LEGEND_ORDER
        .iter()
        .all(|c| app.hidden_categories.contains(c));
    let legend_card = card(&tokens)
        .child(card_header(
            s.legend,
            Some(
                action_button(
                    "legend-toggle-all",
                    if all_hidden { s.all } else { s.reset },
                    ButtonVariant::Ghost,
                    &tokens,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if all_hidden {
                        this.hidden_categories.clear();
                    } else {
                        for &c in EntityCategory::LEGEND_ORDER {
                            this.hidden_categories.insert(c);
                        }
                    }
                    cx.notify();
                }))
                .into_any_element(),
            ),
            &tokens,
        ))
        .child(legend_chips);

    // Player card
    let (player_name, player_grid, stamina_txt, stamina_ratio) = if let Some(ref snap) = app.snapshot
    {
        let name = if app.settings.hide_player_privacy {
            "••••••".to_string()
        } else if !snap.player.nickname.is_empty() {
            format!("{} ({})", snap.player.nickname, snap.player.uid)
        } else if snap.player.uid > 0 {
            format!("UID {}", snap.player.uid)
        } else {
            s.player.to_string()
        };
        let g = format!("Grid ({:.1}, {:.1})", snap.player.grid_xy[0], snap.player.grid_xy[1]);
        let (st_t, ratio) = match (snap.player.stamina, snap.player.max_stamina) {
            (Some(c), Some(m)) if m > 0.0 => (format!("{c:.0} / {m:.0}"), (c / m).clamp(0.0, 1.0)),
            _ => ("—".to_string(), 0.0),
        };
        (name, g, st_t, ratio)
    } else {
        ("—".to_string(), "—".to_string(), "—".to_string(), 0.0)
    };

    let player_card = card(&tokens)
        .child(card_header(
            s.player,
            Some(
                chip("privacy-toggle", s.privacy_hide, app.settings.hide_player_privacy, &tokens)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.settings.hide_player_privacy = !this.settings.hide_player_privacy;
                        this.save_settings();
                        cx.notify();
                    }))
                    .into_any_element(),
            ),
            &tokens,
        ))
        .child(
            div()
                .text_size(px(font::T3))
                .font_weight(FontWeight::BOLD)
                .text_color(tokens.fg_neutral)
                .child(player_name),
        )
        .child(
            div()
                .text_size(px(font::T2))
                .text_color(tokens.fg_neutral_subtle)
                .child(player_grid),
        )
        .child(
            div()
                .w_full()
                .flex()
                .justify_between()
                .text_size(px(font::T2))
                .text_color(tokens.fg_neutral_muted)
                .child(s.stamina)
                .child(stamina_txt),
        )
        .child(
            div()
                .w_full()
                .h(px(6.0))
                .rounded(px(radius::FULL))
                .bg(tokens.bg_neutral_weak)
                .child(
                    div()
                        .h_full()
                        .rounded(px(radius::FULL))
                        .bg(tokens.bg_positive_solid)
                        .w(gpui::relative(stamina_ratio)),
                ),
        );

    let other_players_card = {
        let count = app.snapshot.as_ref().map(|sn| sn.other_players.len()).unwrap_or(0);
        let mut c = card(&tokens).child(card_header(
            format!("{} ({count})", s.other_players),
            None,
            &tokens,
        ));
        if let Some(ref snap) = app.snapshot
            && !snap.other_players.is_empty()
        {
            for (idx, op) in snap.other_players.iter().enumerate() {
                let nm = if app.settings.hide_player_privacy {
                    "••••••".to_string()
                } else if !op.nickname.is_empty() {
                    op.nickname.clone()
                } else {
                    format!("UID {}", op.uid)
                };
                let is_active = app
                    .selected_item
                    .as_ref()
                    .is_some_and(|sel| sel.guid == op.guid);
                let op_guid = op.guid.clone();
                let op_xy = op.grid_xy;
                let op_title = nm.clone();
                let op_uid = (op.uid > 0).then_some(op.uid);
                let show_uid_sub = !app.settings.hide_player_privacy
                    && op.uid > 0
                    && !op.nickname.is_empty();
                let op_subtitle = format!(
                    "{} · ({:.1}, {:.1})",
                    category_label(EntityCategory::OtherPlayer, locale),
                    op.grid_xy[0],
                    op.grid_xy[1]
                );
                let mut left_info = div().flex().flex_col().min_w_0().child(div().child(nm));
                if show_uid_sub {
                    left_info = left_info.child(
                        div()
                            .text_size(px(font::T1))
                            .text_color(tokens.fg_neutral_subtle)
                            .child(format!("UID {}", op.uid)),
                    );
                }
                c = c.child(
                    div()
                        .id(("other-player", idx))
                        .w_full()
                        .px(px(space::X1_5))
                        .py(px(space::X1))
                        .rounded(px(radius::R2))
                        .flex()
                        .items_center()
                        .justify_between()
                        .text_size(px(font::T2))
                        .bg(if is_active {
                            tokens.bg_brand_weak
                        } else {
                            gpui::transparent_black()
                        })
                        .text_color(if is_active {
                            tokens.fg_brand_contrast
                        } else {
                            tokens.fg_neutral_muted
                        })
                        .cursor_pointer()
                        .hover(|st| st.bg(tokens.bg_neutral_weak).text_color(tokens.fg_neutral))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.hidden_categories.remove(&EntityCategory::OtherPlayer);
                            this.selected_item = Some(SelectedItem {
                                guid: op_guid.clone(),
                                title: op_title.clone(),
                                subtitle: op_subtitle.clone(),
                                description: String::new(),
                                stars: None,
                                rainbow: false,
                                is_king: false,
                                rarity_rank: None,
                                config_id: None,
                                uid: op_uid,
                                icon_url: None,
                            });
                            if let Some(ref terrain) = this.terrain {
                                let [cx0, cy0] = terrain.island_center();
                                this.target_pan = [op_xy[0] - cx0, op_xy[1] - cy0];
                                this.ensure_camera_anim(cx);
                            }
                            cx.notify();
                        }))
                        .child(left_info)
                        .child(format!("({:.0}, {:.0})", op.grid_xy[0], op.grid_xy[1])),
                );
            }
        } else {
            c = c.child(
                div()
                    .text_size(px(font::T2))
                    .text_color(tokens.fg_neutral_subtle)
                    .child(s.no_other_players),
            );
        }
        c
    };

    let detail_card = {
        let mut c = card(&tokens).child(card_header(s.selected_object, None, &tokens));
        if let Some(ref sel) = app.selected_item {
            let icon_el = if let Some(ref url) = sel.icon_url
                && let Some(ri) = app.render_images.get(url)
            {
                let image = img(ri.clone())
                    .w(px(44.0))
                    .h(px(44.0))
                    .rounded(px(radius::R2));
                match sel.rarity_rank {
                    Some(2) => div()
                        .w(px(44.0))
                        .h(px(44.0))
                        .rounded(px(radius::R2))
                        .bg(rgb(0x9f85a5))
                        .overflow_hidden()
                        .child(image)
                        .into_any_element(),
                    Some(3) => div()
                        .w(px(44.0))
                        .h(px(44.0))
                        .rounded(px(radius::R2))
                        .bg(rgb(0xd3a63c))
                        .overflow_hidden()
                        .child(image)
                        .into_any_element(),
                    _ => image.into_any_element(),
                }
            } else {
                content_placeholder(44.0, "?", &tokens).into_any_element()
            };
            c = c
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(space::X2))
                        .child(icon_el)
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .text_size(px(font::T3))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(tokens.fg_neutral)
                                        .child(sel.title.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(font::T1))
                                        .text_color(tokens.fg_neutral_subtle)
                                        .child(sel.subtitle.clone()),
                                )
                                .when_some(
                                    sel.config_id,
                                    |el, id| {
                                        el.child(
                                            div()
                                                .text_size(px(font::T1))
                                                .text_color(tokens.fg_neutral_subtle)
                                                .child(format!("ID {id}")),
                                        )
                                    },
                                )
                                .when_some(
                                    sel.uid.filter(|_| !app.settings.hide_player_privacy),
                                    |el, uid| {
                                        el.child(
                                            div()
                                                .text_size(px(font::T1))
                                                .text_color(tokens.fg_neutral_subtle)
                                                .child(format!("UID {uid}")),
                                        )
                                    },
                                ),
                        ),
                )
                .child(render_stars(sel.stars.unwrap_or(0), &tokens));
            if !sel.description.is_empty() {
                c = c.child(
                    div()
                        .text_size(px(font::T2))
                        .text_color(tokens.fg_neutral_muted)
                        .child(sel.description.clone()),
                );
            }
        } else {
            c = c.child(
                div()
                    .text_size(px(font::T2))
                    .text_color(tokens.fg_neutral_subtle)
                    .child(s.no_selection),
            );
        }
        c
    };

    let sidebar = div()
        .id("map-sidebar")
        .w(px(300.0))
        .h_full()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(px(space::X3))
        .child(bio_card)
        .child(legend_card)
        .child(detail_card)
        .child(player_card)
        .child(other_players_card);

    let body = div()
        .flex()
        .flex_1()
        .min_h_0()
        .gap(px(space::X3))
        .child(stage_with_overlay)
        .child(sidebar);

    root.child(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projection_north_up_south_closer_and_high_up() {
        let cam = MapCamera {
            center: [100.0, 100.0],
            yaw: 0.0,
            pitch: 0.88,
            zoom: 10.0,
            bounds: Bounds::new(point(px(0.0), px(0.0)), size(px(800.0), px(600.0))),
        };
        let (sx_e, _, _) = project_point(110.0, 100.0, 0.0, &cam);
        let (sx_w, _, _) = project_point(90.0, 100.0, 0.0, &cam);
        assert!(sx_e > sx_w, "East (+gx) must be to the RIGHT of West");

        let (_, sy_n, d_n) = project_point(100.0, 110.0, 0.0, &cam);
        let (_, sy_s, d_s) = project_point(100.0, 90.0, 0.0, &cam);
        assert!(sy_n < sy_s, "North (+gy) must be ABOVE South");
        assert!(d_n > d_s, "North must have LARGER depth (drawn FIRST/behind South)");

        let (_, sy_hi, d_hi) = project_point(100.0, 100.0, 5.0, &cam);
        let (_, sy_lo, d_lo) = project_point(100.0, 100.0, 0.0, &cam);
        assert!(sy_hi < sy_lo, "Higher elevation must project UP on screen");
        assert!(d_hi < d_lo, "Higher elevation must be CLOSER (drawn on top)");
    }
}
