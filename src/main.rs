#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod dbml;
mod export;
mod model;
mod sql;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Schema Designer")
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([1024.0, 680.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Schema Designer",
        options,
        Box::new(|creation_context| Ok(Box::new(app::SchemaApp::new(creation_context)))),
    )
}
