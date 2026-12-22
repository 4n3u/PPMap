#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod components;
mod i18n;
mod theme;
mod views;

use app::PpMapApp;
use gpui::{AppContext, Bounds, WindowBounds, WindowOptions, px, size};
use std::path::PathBuf;

fn main() {
    // Subprocess mode: short-lived isolated PSS snapshot worker.
    let args: Vec<String> = std::env::args().collect();
    if let Some(pos) = args.iter().position(|a| a == "--capture-worker") {
        let mode = args.get(pos + 1).map(String::as_str).unwrap_or("map");
        let out_path = args
            .iter()
            .position(|a| a == "--output")
            .and_then(|i| args.get(i + 1))
            .map(PathBuf::from)
            .expect("--output required");
        let profile = args
            .iter()
            .position(|a| a == "--profile")
            .and_then(|i| args.get(i + 1))
            .map(String::as_str)
            .unwrap_or("auto");
        let uid: u64 = args
            .iter()
            .position(|a| a == "--uid")
            .and_then(|i| args.get(i + 1))
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let code = ppmap_capture::run_worker_main(mode, &out_path, profile, uid);
        std::process::exit(code);
    }

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let platform = std::rc::Rc::new(
        gpui_platform_windows::WindowsPlatform::new(false)
            .expect("failed to initialize Windows platform"),
    );
    gpui::Application::with_platform(platform).run(|cx| {
        let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_decorations: Some(gpui::WindowDecorations::Client),
            titlebar: Some(gpui::TitlebarOptions {
                title: Some("PPMap".into()),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            ..Default::default()
        };
        cx.open_window(options, |_, cx| cx.new(PpMapApp::new))
            .detach();
    });
}
