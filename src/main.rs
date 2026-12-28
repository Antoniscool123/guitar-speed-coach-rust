fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([430.0, 880.0])
            .with_min_inner_size([360.0, 640.0])
            .with_title("Guitar Speed Coach — Liquid Glass"),
        ..Default::default()
    };

    eframe::run_native(
        "Guitar Speed Coach",
        options,
        Box::new(|cc| Ok(Box::new(guitar_speed_coach::GuitarCoachApp::new(cc)))),
    )
}
