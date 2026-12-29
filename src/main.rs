#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use micosim5186::app::MicoSimApp;

fn main() -> eframe::Result<()> {
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("MicoSIM5186 — Official MIDAS MDA-8086 & MDA-8051 Simulator")
        .with_inner_size([1240.0, 740.0])
        .with_min_inner_size([800.0, 520.0])
        .with_decorations(true)
        .with_resizable(true)
        .with_minimize_button(true)
        .with_maximize_button(true)
        .with_close_button(true)
        .with_maximized(false);

    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/logo.png")) {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        persist_window: false,
        ..Default::default()
    };

    let res = eframe::run_native(
        "MicoSIM5186",
        options,
        Box::new(|cc| Ok(Box::new(MicoSimApp::new(cc)))),
    );
    if res.is_ok() {
        std::process::exit(0);
    }
    res
}
