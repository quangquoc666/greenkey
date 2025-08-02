use eframe;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([600.0, 700.0])
            .with_min_inner_size([500.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "GreenKey - Password Generator",
        options,
        Box::new(|_cc| Box::new(greenkey::SuperPassApp::default())),
    )
}