use crate::components::{SearchInput, Tone, callout, segmented_item, segmented_shell};
use crate::i18n::ui_strings;
use crate::theme::{SeedTokens, font, space};
use crate::views::{codex_view, map_view, settings_view};
use gpui::{
    AppContext, Bounds, Context, Entity, FontWeight, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, Pixels, Point, Render, RenderImage, StatefulInteractiveElement,
    Styled, Window, WindowControlArea, div, img, px,
};
use ppmap_api::{DataSource, DecodedImage, IconCache, Locale, MiracleClient, MiracleIndex};
use ppmap_core::{
    AppSettings, CaptureSnapshot, CodexMap, EntityCategory, OmnidexMap, RenderedTerrain,
    StateStore, build_terrain, diagnostics, updater,
};
use smallvec::smallvec;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppTab {
    Map,
    Codex,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OmnidexCategory {
    All,
    Furniture,
    Creatures,
    Cooking,
    Plants,
    Clothing,
    Misc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapExtent {
    Island,
    Plan,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum MouseDragMode {
    PanFirst,
    OrbitFirst,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiStatus {
    Loading,
    Live,
    Cache,
    Stale,
    Error,
}

#[derive(Debug, Clone)]
pub struct HitMarker {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub item: SelectedItem,
}

#[derive(Debug, Clone)]
pub struct SelectedItem {
    pub guid: String,
    pub title: String,
    pub subtitle: String,
    pub description: String,
    pub stars: Option<u8>,
    pub rainbow: bool,
    pub is_king: bool,
    pub rarity_rank: Option<u8>,
    pub config_id: Option<u32>,
    pub uid: Option<u64>,
    pub icon_url: Option<String>,
}

pub struct PpMapApp {
    pub rt: Arc<tokio::runtime::Runtime>,
    pub store: StateStore,
    pub settings: AppSettings,
    pub active_tab: AppTab,
    pub map_extent: MapExtent,
    pub mouse_mode: MouseDragMode,

    pub miracle_client: Arc<MiracleClient>,
    pub miracle_index: Option<Arc<MiracleIndex>>,
    pub api_status: ApiStatus,
    pub icon_cache: Arc<IconCache>,
    pub render_images: HashMap<String, Arc<RenderImage>>,
    pub app_icon: Arc<RenderImage>,

    pub game_pid: Option<u32>,
    pub capturing: bool,
    pub auto_enabled: bool,
    pub auto_gen: u64,
    pub snapshot: Option<Arc<CaptureSnapshot>>,
    pub terrain: Option<Arc<RenderedTerrain>>,
    pub codex: CodexMap,
    pub omnidex: OmnidexMap,
    pub current_uid: u64,
    pub last_error: Option<String>,
    pub status_message: Option<(String, Tone)>,
    pub toast_gen: u64,

    // Map camera state (smoothed current + target)
    pub map_yaw: f32,
    pub map_pitch: f32,
    pub map_zoom: f32,
    pub map_pan: [f32; 2],
    pub target_yaw: f32,
    pub target_pitch: f32,
    pub target_zoom: f32,
    pub target_pan: [f32; 2],
    pub cam_anim_running: bool,

    // Pointer interaction state with 5px click/drag deadzone
    pub dragging_rotate: bool,
    pub dragging_pan: bool,
    pub drag_moved: bool,
    pub pointer_down_pos: Option<Point<Pixels>>,
    pub last_mouse: Option<Point<Pixels>>,
    pub last_stage_bounds: Arc<Mutex<Option<Bounds<Pixels>>>>,
    pub last_markers: Arc<Mutex<Vec<HitMarker>>>,
    pub hovered_item: Option<(Point<Pixels>, SelectedItem)>,
    pub selected_item: Option<SelectedItem>,

    // Filters
    pub hidden_categories: HashSet<EntityCategory>,
    pub filter_star: Option<u8>,
    pub filter_rainbow: bool,
    pub filter_king: bool,
    pub filter_uncollected: bool,

    // Omnidex state
    pub codex_only_unlocked: bool,
    pub codex_only_locked: bool,
    pub omnidex_category: OmnidexCategory,
    pub omnidex_limit: usize,
    pub codex_search: Entity<SearchInput>,
    pub codex_query: String,
}

impl PpMapApp {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let rt = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .expect("tokio runtime"),
        );
        let store = StateStore::default_dirs().expect("app directories");
        let settings = store.load_settings();
        let codex = store.load_codex(0);
        let omnidex = store.load_omnidex(0);
        let codex_search = cx.new(SearchInput::new);
        cx.observe(&codex_search, |this, input, cx| {
            this.codex_query = input.read(cx).value().to_string();
            this.omnidex_limit = 240;
            cx.notify();
        })
        .detach();
        let miracle_client =
            Arc::new(MiracleClient::new(store.cache_dir.clone()).expect("miracle client"));
        let icon_cache =
            Arc::new(IconCache::new(store.cache_dir.clone(), 512).expect("icon cache"));

        // Match original PPMap diorama default angle (yaw 32°, pitch 58°)
        // so the island reads immediately in 3D without Necker-cube ambiguity.
        let default_pitch = 58.0f32.to_radians();
        let default_yaw = 32.0f32.to_radians();
        let mut app = Self {
            rt,
            store,
            settings,
            active_tab: AppTab::Map,
            map_extent: MapExtent::Island,
            mouse_mode: MouseDragMode::PanFirst,
            miracle_client,
            miracle_index: None,
            api_status: ApiStatus::Loading,
            icon_cache,
            render_images: HashMap::new(),
            app_icon: build_app_icon(),
            game_pid: None,
            capturing: false,
            auto_enabled: false,
            auto_gen: 0,
            snapshot: None,
            terrain: None,
            codex,
            omnidex,
            current_uid: 0,
            last_error: None,
            status_message: None,
            toast_gen: 0,
            map_yaw: default_yaw,
            map_pitch: default_pitch,
            map_zoom: 6.5,
            map_pan: [0.0, 0.0],
            target_yaw: default_yaw,
            target_pitch: default_pitch,
            target_zoom: 6.5,
            target_pan: [0.0, 0.0],
            cam_anim_running: false,
            dragging_rotate: false,
            dragging_pan: false,
            drag_moved: false,
            pointer_down_pos: None,
            last_mouse: None,
            last_stage_bounds: Arc::new(Mutex::new(None)),
            last_markers: Arc::new(Mutex::new(Vec::new())),
            hovered_item: None,
            selected_item: None,
            hidden_categories: HashSet::new(),
            filter_star: None,
            filter_rainbow: false,
            filter_king: false,
            filter_uncollected: false,
            codex_only_unlocked: false,
            codex_only_locked: false,
            omnidex_category: OmnidexCategory::All,
            omnidex_limit: 240,
            codex_search,
            codex_query: String::new(),
        };

        app.start_miracle_sync(false, cx);
        app.start_game_poll(cx);
        app
    }

    pub fn tokens(&self, window: &Window) -> SeedTokens {
        SeedTokens::for_mode(self.settings.theme, window.appearance())
    }

    pub fn locale(&self) -> Locale {
        Locale::from_code(&self.settings.locale)
    }

    pub fn save_settings(&self) {
        let _ = self.store.save_settings(&self.settings);
    }

    pub fn ensure_camera_anim(&mut self, cx: &mut Context<Self>) {
        if self.cam_anim_running {
            return;
        }
        self.cam_anim_running = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
                let keep = this
                    .update(cx, |app, cx| {
                        let k = 0.24f32;
                        app.map_yaw += (app.target_yaw - app.map_yaw) * k;
                        app.map_pitch += (app.target_pitch - app.map_pitch) * k;
                        app.map_zoom += (app.target_zoom - app.map_zoom) * k;
                        app.map_pan[0] += (app.target_pan[0] - app.map_pan[0]) * k;
                        app.map_pan[1] += (app.target_pan[1] - app.map_pan[1]) * k;

                        let done = (app.target_yaw - app.map_yaw).abs() < 0.0015
                            && (app.target_pitch - app.map_pitch).abs() < 0.0015
                            && (app.target_zoom - app.map_zoom).abs() < 0.015
                            && (app.target_pan[0] - app.map_pan[0]).abs() < 0.02
                            && (app.target_pan[1] - app.map_pan[1]).abs() < 0.02;
                        if done {
                            app.map_yaw = app.target_yaw;
                            app.map_pitch = app.target_pitch;
                            app.map_zoom = app.target_zoom;
                            app.map_pan = app.target_pan;
                            app.cam_anim_running = false;
                        }
                        cx.notify();
                        !done
                    })
                    .unwrap_or(false);
                if !keep {
                    break;
                }
            }
        })
        .detach();
    }

    pub fn fit_camera_to_terrain(&mut self, animate: bool, cx: &mut Context<Self>) {
        let zoom = if let Some(ref t) = self.terrain {
            let (vw, vh) = self
                .last_stage_bounds
                .lock()
                .ok()
                .and_then(|b| b.map(|r| (f32::from(r.size.width), f32::from(r.size.height))))
                .unwrap_or((900.0, 650.0));
            t.compute_fit_zoom(vw.max(300.0), vh.max(240.0))
        } else {
            6.5
        };
        let (yaw, pitch) = match self.map_extent {
            MapExtent::Island => (32.0f32.to_radians(), 58.0f32.to_radians()),
            MapExtent::Plan => (0.0, std::f32::consts::FRAC_PI_2 - 0.01),
        };
        self.target_yaw = yaw;
        self.target_pitch = pitch;
        self.target_zoom = zoom;
        self.target_pan = [0.0, 0.0];
        if animate {
            self.ensure_camera_anim(cx);
        } else {
            self.map_yaw = self.target_yaw;
            self.map_pitch = self.target_pitch;
            self.map_zoom = self.target_zoom;
            self.map_pan = self.target_pan;
            cx.notify();
        }
    }

    #[allow(dead_code)]
    pub fn snap_yaw(&mut self, yaw: f32, cx: &mut Context<Self>) {
        // Choose shortest angular path to target yaw.
        let mut diff = yaw - self.target_yaw;
        while diff > std::f32::consts::PI {
            diff -= std::f32::consts::TAU;
        }
        while diff < -std::f32::consts::PI {
            diff += std::f32::consts::TAU;
        }
        self.target_yaw += diff;
        self.ensure_camera_anim(cx);
    }

    /// Exact pitch-compensated 1:1 panning with North-up grid (dz = -(gy - cy)).
    pub fn pan_by_screen_delta(&mut self, dx: f32, dy: f32) {
        let z = self.map_zoom.max(0.5);
        let sp = self.map_pitch.sin().max(0.28);
        let cy = self.map_yaw.cos();
        let sy = self.map_yaw.sin();
        let rx = dx / z;
        let rz = dy / (z * sp);
        let d_gx = rx * cy + rz * sy;
        let d_dz = -rx * sy + rz * cy;
        self.map_pan[0] -= d_gx;
        self.map_pan[1] += d_dz;
        self.target_pan = self.map_pan;
    }

    /// Zoom toward the cursor position so the ground point under the pointer remains stationary.
    pub fn zoom_at_cursor(&mut self, cursor: Point<Pixels>, factor: f32, cx: &mut Context<Self>) {
        let old_zoom = self.target_zoom;
        let new_zoom = (old_zoom * factor).clamp(1.6, 42.0);
        if (new_zoom - old_zoom).abs() < 0.001 {
            return;
        }
        let stage_opt = self.last_stage_bounds.lock().ok().and_then(|b| *b);
        if let Some(bounds) = stage_opt {
            let cx_px = f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
            let cy_px = f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;
            let sx = f32::from(cursor.x) - cx_px;
            let sy = f32::from(cursor.y) - cy_px;
            let sp = self.map_pitch.sin().max(0.28);
            let cy = self.map_yaw.cos();
            let syaw = self.map_yaw.sin();

            // World delta under cursor before vs after zoom (dz = -(gy - cy))
            let inv_delta = (1.0 / old_zoom) - (1.0 / new_zoom);
            let rx = sx * inv_delta;
            let rz = (sy / sp) * inv_delta;
            let d_gx = rx * cy + rz * syaw;
            let d_dz = -rx * syaw + rz * cy;
            self.target_pan[0] += d_gx;
            self.target_pan[1] -= d_dz;
        }
        self.target_zoom = new_zoom;
        self.ensure_camera_anim(cx);
    }

    pub fn end_drag(&mut self) {
        self.dragging_rotate = false;
        self.dragging_pan = false;
        self.pointer_down_pos = None;
        self.last_mouse = None;
        self.drag_moved = false;
    }

    pub fn handle_key_down(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        if self.active_tab != AppTab::Map {
            return;
        }
        let key = ev.keystroke.key.as_str();
        let pan_step = 42.0;
        match key {
            "w" | "up" => {
                self.pan_by_screen_delta(0.0, pan_step);
                cx.notify();
            }
            "s" | "down" => {
                self.pan_by_screen_delta(0.0, -pan_step);
                cx.notify();
            }
            "a" | "left" => {
                self.pan_by_screen_delta(pan_step, 0.0);
                cx.notify();
            }
            "d" | "right" => {
                self.pan_by_screen_delta(-pan_step, 0.0);
                cx.notify();
            }
            "q" => {
                self.target_yaw -= std::f32::consts::FRAC_PI_4;
                self.ensure_camera_anim(cx);
            }
            "e" => {
                self.target_yaw += std::f32::consts::FRAC_PI_4;
                self.ensure_camera_anim(cx);
            }
            "=" | "+" => {
                self.target_zoom = (self.target_zoom * 1.25).clamp(1.6, 42.0);
                self.ensure_camera_anim(cx);
            }
            "-" => {
                self.target_zoom = (self.target_zoom * 0.8).clamp(1.6, 42.0);
                self.ensure_camera_anim(cx);
            }
            "r" => self.fit_camera_to_terrain(true, cx),
            _ => {}
        }
    }

    pub fn hit_test_marker(&self, pos: Point<Pixels>) -> Option<SelectedItem> {
        let mx = f32::from(pos.x);
        let my = f32::from(pos.y);
        let markers = self.last_markers.lock().ok()?;
        let mut best: Option<(f32, &SelectedItem)> = None;
        for m in markers.iter() {
            let d = ((mx - m.x).powi(2) + (my - m.y).powi(2)).sqrt();
            let hit_r = m.radius.max(12.0);
            if d <= hit_r && best.as_ref().is_none_or(|(bd, _)| d < *bd) {
                best = Some((d, &m.item));
            }
        }
        best.map(|(_, item)| item.clone())
    }

    pub fn show_toast(&mut self, msg: impl Into<String>, tone: Tone, cx: &mut Context<Self>) {
        self.toast_gen = self.toast_gen.wrapping_add(1);
        let my_gen = self.toast_gen;
        self.status_message = Some((msg.into(), tone));
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(3500))
                .await;
            let _ = this.update(cx, |app, cx| {
                if app.toast_gen == my_gen {
                    app.status_message = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn prefetch_snapshot_icons(&mut self, cx: &mut Context<Self>) {
        let (Some(idx), Some(snap)) = (self.miracle_index.clone(), self.snapshot.clone()) else {
            return;
        };
        let mut unique: HashSet<String> = HashSet::new();
        for e in &snap.entities {
            if !EntityCategory::LEGEND_ORDER.contains(&e.category) {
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
            let entry = preferred_kind
                .and_then(|k| idx.lookup_kind_config(k, e.config_id))
                .or_else(|| idx.lookup_by_config(e.config_id))
                .or_else(|| {
                    asset_numeric_id(&e.asset_path).and_then(|aid| {
                        preferred_kind
                            .and_then(|k| idx.lookup_kind_config(k, aid))
                            .or_else(|| idx.lookup_by_config(aid))
                    })
                });
            if let Some(m) = entry
                && let Some(url) = MiracleIndex::entry_icon_url(m)
            {
                unique.insert(url);
            }
        }
        // Also fetch icons for matched logical fish from fish_groups!
        for fg in &snap.fish_groups {
            if let Some(cfg) = fg.fish_config
                && let Some(m) = idx
                    .lookup_kind_config("critter", cfg)
                    .or_else(|| idx.lookup_by_config(cfg))
                && let Some(url) = MiracleIndex::entry_icon_url(m)
            {
                unique.insert(url);
            }
        }
        for u in unique {
            self.request_icon(u, cx);
        }
    }

    pub fn start_miracle_sync(&mut self, force: bool, cx: &mut Context<Self>) {
        self.api_status = ApiStatus::Loading;
        let client = self.miracle_client.clone();
        let rt = self.rt.clone();
        let (tx, rx) = tokio::sync::oneshot::channel();
        rt.spawn(async move {
            let _ = tx.send(client.load_index(force).await);
        });
        cx.spawn(async move |this, cx| {
            let res = rx.await;
            let _ = this.update(cx, |app, cx| {
                match res {
                    Ok(Ok((idx, src))) => {
                        app.api_status = match src {
                            DataSource::Live => ApiStatus::Live,
                            DataSource::Cache => ApiStatus::Cache,
                            DataSource::StaleCache => ApiStatus::Stale,
                        };
                        app.miracle_index = Some(Arc::new(idx));
                        app.prefetch_snapshot_icons(cx);
                        if force {
                            app.show_toast("Data synced.", Tone::Positive, cx);
                        }
                    }
                    Ok(Err(err)) => {
                        app.api_status = ApiStatus::Error;
                        app.last_error = Some(format!("MiracleParade API error: {err}"));
                    }
                    Err(_) => {
                        app.api_status = ApiStatus::Error;
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn request_icon(&mut self, url: String, cx: &mut Context<Self>) {
        if self.render_images.contains_key(&url) {
            return;
        }
        if !self.icon_cache.mark_inflight(&url) {
            return;
        }
        let cache = self.icon_cache.clone();
        let rt = self.rt.clone();
        let url_bg = url.clone();
        let (tx, rx) = tokio::sync::oneshot::channel();
        rt.spawn(async move {
            let res = cache.fetch(&url_bg).await;
            cache.clear_inflight(&url_bg);
            let _ = tx.send(res);
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(decoded)) = rx.await {
                let ri = decoded_to_render_image(&decoded);
                let _ = this.update(cx, |app, cx| {
                    app.render_images.insert(url, ri);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn start_game_poll(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                let pid = ppmap_capture::find_game_process().ok().map(|i| i.pid);
                let cont = this
                    .update(cx, |app, cx| {
                        if app.game_pid != pid {
                            app.game_pid = pid;
                            cx.notify();
                        }
                    })
                    .is_ok();
                if !cont {
                    break;
                }
                cx.background_executor()
                    .timer(Duration::from_secs(3))
                    .await;
            }
        })
        .detach();
    }

    pub fn trigger_map_capture(&mut self, cx: &mut Context<Self>) {
        if self.capturing {
            return;
        }
        self.capturing = true;
        self.last_error = None;
        let profile = self.settings.profile;
        let uid = self.current_uid;
        let (tx, rx) = tokio::sync::oneshot::channel();
        std::thread::spawn(move || {
            let _ = tx.send(ppmap_capture::run_worker_map(profile, uid));
        });
        cx.notify();
        cx.spawn(async move |this, cx| {
            if let Ok(res) = rx.await {
                let _ = this.update(cx, |app, cx| {
                    app.capturing = false;
                    match res {
                        Ok((snap, maybe_codex)) => {
                            let is_first = app.terrain.is_none();
                            if snap.player.uid > 0 && snap.player.uid != app.current_uid {
                                app.current_uid = snap.player.uid;
                                app.codex = app.store.load_codex(app.current_uid);
                                app.omnidex = app.store.load_omnidex(app.current_uid);
                            }
                            if let Some(codex_res) = maybe_codex {
                                if !codex_res.entries.is_empty()
                                    && let Ok(merged) = app
                                        .store
                                        .save_and_merge_codex(app.current_uid, &codex_res.entries)
                                {
                                    app.codex = merged;
                                }
                                if !codex_res.omnidex.is_empty()
                                    && let Ok(merged) = app
                                        .store
                                        .save_and_merge_omnidex(app.current_uid, &codex_res.omnidex)
                                {
                                    app.omnidex = merged;
                                }
                            }
                            if let Some(ref raw) = snap.terrain
                                && let Ok(rendered) = build_terrain(raw)
                            {
                                app.terrain = Some(Arc::new(rendered));
                            }
                            app.snapshot = Some(Arc::new(snap));
                            app.prefetch_snapshot_icons(cx);
                            if is_first {
                                app.fit_camera_to_terrain(false, cx);
                            }
                        }
                        Err(err) => {
                            app.last_error = Some(err.to_string());
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn toggle_auto_capture(&mut self, cx: &mut Context<Self>) {
        self.auto_enabled = !self.auto_enabled;
        self.auto_gen = self.auto_gen.wrapping_add(1);
        let my_gen = self.auto_gen;
        if self.auto_enabled {
            self.trigger_map_capture(cx);
            let interval = self.settings.auto_interval_secs.max(5);
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor()
                        .timer(Duration::from_secs(interval))
                        .await;
                    let keep = this
                        .update(cx, |app, cx| {
                            if !app.auto_enabled || app.auto_gen != my_gen {
                                return false;
                            }
                            app.trigger_map_capture(cx);
                            true
                        })
                        .unwrap_or(false);
                    if !keep {
                        break;
                    }
                }
            })
            .detach();
        }
        cx.notify();
    }

    pub fn set_auto_interval(&mut self, secs: u64, cx: &mut Context<Self>) {
        self.settings.auto_interval_secs = secs;
        self.save_settings();
        cx.notify();
    }

    #[allow(dead_code)]
    pub fn cache_size_bytes(&self) -> u64 {
        self.miracle_client.cache_size_bytes() + self.icon_cache.disk_size_bytes()
    }

    #[allow(dead_code)]
    pub fn clear_runtime_cache(&mut self, cx: &mut Context<Self>) {
        self.miracle_client.clear_cache();
        let _ = self.icon_cache.clear_disk();
        self.render_images.clear();
        self.show_toast("Runtime cache cleared.", Tone::Positive, cx);
    }

    pub fn export_omnidex(&mut self, cx: &mut Context<Self>) {
        if self.omnidex.is_empty() && self.codex.is_empty() {
            self.show_toast("No Omnidex data to export yet. Capture the map first.", Tone::Warning, cx);
            return;
        }
        let locale = self.locale();
        let file_name = if self.current_uid > 0 {
            format!("omnidex_export_{}.json", self.current_uid)
        } else {
            "omnidex_export.json".to_string()
        };
        let out = self.store.state_dir.join(file_name);

        let category_key = |dc: u32| -> Option<&'static str> {
            match dc {
                1000 => Some("creatures"),
                1001 => Some("furniture"),
                1003 => Some("clothing"),
                1004 => Some("cooking"),
                1005..=1008 => Some("plants"),
                1009 => Some("misc"),
                _ => None,
            }
        };

        let mut summary = serde_json::Map::new();
        let mut counts: std::collections::BTreeMap<&'static str, (usize, usize)> =
            std::collections::BTreeMap::new();
        let mut items: Vec<serde_json::Value> = Vec::new();

        for (&id, entry) in &self.omnidex {
            let Some(cat) = category_key(entry.detail_case) else {
                continue;
            };
            let stars = if cat == "creatures" {
                entry.stars.max(self.codex.get(&id).copied().unwrap_or(0))
            } else {
                0
            };
            let unlocked = entry.unlocked || stars > 0;
            let c = counts.entry(cat).or_insert((0, 0));
            c.1 += 1;
            if unlocked {
                c.0 += 1;
            }
            let name = self
                .miracle_index
                .as_ref()
                .and_then(|idx| match entry.detail_case {
                    1000 => idx.lookup_kind_config("critter", id),
                    1001 => idx.lookup_kind_config("furniture", id),
                    1003 => idx.lookup_kind_config("clothing", id),
                    1004 => idx.lookup_kind_config("recipe", id),
                    1005..=1008 => idx
                        .lookup_kind_config("crop", id)
                        .or_else(|| idx.lookup_kind_config("forage", id)),
                    1009 => idx
                        .lookup_kind_config("forage", id)
                        .or_else(|| idx.lookup_kind_config("item", id)),
                    _ => None,
                }.or_else(|| idx.lookup_by_config(id)))
                .map(|m| m.name.resolve(locale).to_string())
                .unwrap_or_default();
            items.push(serde_json::json!({
                "id": id,
                "category": cat,
                "name": name,
                "unlocked": unlocked,
                "stars": stars,
                "obtained": entry.obtained,
            }));
        }

        for (cat, (unlocked, total)) in counts {
            summary.insert(
                cat.to_string(),
                serde_json::json!({ "unlocked": unlocked, "total": total }),
            );
        }

        let payload = serde_json::json!({
            "exported_at": chrono::Local::now().to_rfc3339(),
            "uid": self.current_uid,
            "locale": locale.code(),
            "summary": summary,
            "items": items,
        });

        match ppmap_core::state_store::write_json_atomic(&out, &payload) {
            Ok(()) => {
                self.show_toast(format!("Exported: {}", out.display()), Tone::Positive, cx);
                let _ = open::that(&out);
            }
            Err(e) => {
                self.last_error = Some(format!("Omnidex export failed: {e}"));
                self.show_toast(format!("Omnidex export failed: {e}"), Tone::Critical, cx);
            }
        }
    }

    pub fn export_diagnostics(&mut self, cx: &mut Context<Self>) {
        let out = self.store.state_dir.join("diagnostic_report.txt");
        let api_state = format!("{:?}", self.api_status);
        match diagnostics::export_diagnostic_report(
            &out,
            env!("CARGO_PKG_VERSION"),
            self.snapshot.as_deref(),
            self.last_error.as_deref(),
            &api_state,
        ) {
            Ok(()) => {
                self.show_toast(format!("Exported: {}", out.display()), Tone::Positive, cx);
                let _ = open::that(&out);
            }
            Err(e) => {
                self.last_error = Some(format!("Diagnostics export failed: {e}"));
                self.show_toast(format!("Diagnostics export failed: {e}"), Tone::Critical, cx);
            }
        }
    }

    #[allow(dead_code)] // Temporarily disabled in Settings UI.
    pub fn check_updates(&mut self, cx: &mut Context<Self>) {
        let rt = self.rt.clone();
        let (tx, rx) = tokio::sync::oneshot::channel();
        let ver = env!("CARGO_PKG_VERSION").to_string();
        rt.spawn(async move {
            let _ = tx.send(updater::check_latest_release(&ver).await);
        });
        cx.spawn(async move |this, cx| {
            if let Ok(res) = rx.await {
                let _ = this.update(cx, |app, cx| {
                    match res {
                        Ok(Some(info)) => {
                            app.show_toast(
                                format!("New version available: {}", info.version),
                                Tone::Informative,
                                cx,
                            );
                            let _ = open::that(&info.html_url);
                        }
                        Ok(None) => {
                            app.show_toast("You are on the latest version.", Tone::Positive, cx);
                        }
                        Err(e) => {
                            app.last_error = Some(format!("Update check failed: {e}"));
                            app.show_toast(format!("Update check failed: {e}"), Tone::Critical, cx);
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }
}

pub fn asset_numeric_id(asset: &str) -> Option<u32> {
    let file = asset.rsplit('/').next()?;
    let prefix: String = file.chars().take_while(|c| c.is_ascii_digit()).collect();
    if prefix.is_empty() {
        return None;
    }
    prefix.parse::<u32>().ok().filter(|&n| n > 0)
}

fn build_app_icon() -> Arc<RenderImage> {
    let bgra = include_bytes!(concat!(env!("OUT_DIR"), "/ppmap_icon_64.bgra")).to_vec();
    let buf = image::RgbaImage::from_raw(64, 64, bgra).expect("64x64 titlebar icon dims");
    Arc::new(RenderImage::new(smallvec![image::Frame::new(buf)]))
}

fn decoded_to_render_image(decoded: &DecodedImage) -> Arc<RenderImage> {
    let mut bgra = decoded.rgba.clone();
    for px_chunk in bgra.as_chunks_mut::<4>().0 {
        px_chunk.swap(0, 2); // RGBA -> BGRA for GPUI
    }
    let buf = image::RgbaImage::from_raw(decoded.width, decoded.height, bgra)
        .expect("image buffer dims match");
    Arc::new(RenderImage::new(smallvec![image::Frame::new(buf)]))
}

impl Render for PpMapApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = self.tokens(window);
        let s = ui_strings(self.locale());

        let is_maximized = window.is_maximized();
        let drag_brand = div()
            .id("titlebar-drag")
            .window_control_area(WindowControlArea::Drag)
            .flex()
            .items_center()
            .flex_1()
            .min_w_0()
            .h_full()
            .gap(px(space::X2_5))
            .child(img(self.app_icon.clone()).w(px(22.0)).h(px(22.0)))
            .child(
                div()
                    .text_size(px(font::T3))
                    .font_weight(FontWeight::BOLD)
                    .text_color(tokens.fg_neutral)
                    .child("PPMap"),
            )
            .child(
                div()
                    .text_size(px(font::T1))
                    .text_color(tokens.fg_neutral_subtle)
                    .child(format!("v{}", env!("CARGO_PKG_VERSION"))),
            );

        let win_controls = div()
            .flex()
            .items_center()
            .h_full()
            .child(
                div()
                    .id("win-min")
                    .w(px(38.0))
                    .h(px(32.0))
                    .rounded(px(6.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(font::T3))
                    .text_color(tokens.fg_neutral_muted)
                    .cursor_pointer()
                    .hover(|st| st.bg(tokens.bg_neutral_weak).text_color(tokens.fg_neutral))
                    .on_click(|_, window, _| window.minimize_window())
                    .child("—"),
            )
            .child(
                div()
                    .id("win-max")
                    .w(px(38.0))
                    .h(px(32.0))
                    .rounded(px(6.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(font::T2))
                    .text_color(tokens.fg_neutral_muted)
                    .cursor_pointer()
                    .hover(|st| st.bg(tokens.bg_neutral_weak).text_color(tokens.fg_neutral))
                    .on_click(|_, window, _| window.zoom_window())
                    .child(if is_maximized { "❐" } else { "□" }),
            )
            .child(
                div()
                    .id("win-close")
                    .w(px(38.0))
                    .h(px(32.0))
                    .rounded(px(6.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(font::T4))
                    .text_color(tokens.fg_neutral_muted)
                    .cursor_pointer()
                    .hover(|st| st.bg(tokens.bg_critical_solid).text_color(gpui::white()))
                    .on_click(|_, window, _| window.remove_window())
                    .child("×"),
            );

        let top_nav = div()
            .w_full()
            .h(px(46.0))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(space::X3))
            .pl(px(space::X4))
            .pr(px(space::X2))
            .bg(tokens.bg_layer_default)
            .border_b_1()
            .border_color(tokens.stroke_neutral_subtle)
            .child(drag_brand)
            .child(
                segmented_shell(&tokens)
                    .child(
                        segmented_item("nav-map", s.tab_map, self.active_tab == AppTab::Map, &tokens)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.active_tab = AppTab::Map;
                                cx.notify();
                            })),
                    )
                    .child(
                        segmented_item("nav-codex", s.tab_codex, self.active_tab == AppTab::Codex, &tokens)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.active_tab = AppTab::Codex;
                                cx.notify();
                            })),
                    )
                    .child(
                        segmented_item("nav-settings", s.tab_settings, self.active_tab == AppTab::Settings, &tokens)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.active_tab = AppTab::Settings;
                                cx.notify();
                            })),
                    ),
            )
            .child(win_controls);

        let content = match self.active_tab {
            AppTab::Map => map_view::render_map_view(self, window, cx).into_any_element(),
            AppTab::Codex => codex_view::render_codex_view(self, window, cx).into_any_element(),
            AppTab::Settings => settings_view::render_settings_view(self, window, cx).into_any_element(),
        };

        let mut root = div()
            .id("app-root")
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(tokens.bg_layer_basement)
            .text_color(tokens.fg_neutral)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                this.handle_key_down(ev, cx);
            }))
            .child(top_nav)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .p(px(space::X3))
                    .child(content),
            );

        if let Some((ref msg, tone)) = self.status_message {
            root = root.child(
                div()
                    .absolute()
                    .bottom(px(space::X6))
                    .left_0()
                    .right_0()
                    .flex()
                    .justify_center()
                    .child(
                        div()
                            .max_w(px(460.0))
                            .rounded(px(crate::theme::radius::R3))
                            .bg(tokens.bg_layer_floating)
                            .border_1()
                            .border_color(tokens.stroke_neutral_muted)
                            .child(callout(msg.clone(), tone, &tokens)),
                    ),
            );
        }

        root
    }
}
