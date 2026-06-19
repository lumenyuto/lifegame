mod lifegame;
mod lifegame_config;
mod app;
mod cell;

use eframe::egui;

use app::LifegameApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1300.0, 800.0])
            .with_min_inner_size([1300.0, 800.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Lifegame",
        options,
        Box::new(|cc| Ok(Box::new(LifegameApp::new(cc)))),
    )
}