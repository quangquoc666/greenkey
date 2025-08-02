#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use eframe::{
    egui::{IconData, ViewportBuilder},
    NativeOptions,
};

use std::sync::Arc;

fn main() -> eframe::Result<()> {
    let icon = load_icon();

    let mut viewport = ViewportBuilder::default()
        .with_inner_size([600.0, 700.0])
        .with_min_inner_size([500.0, 600.0]);

    if let Some(icon) = icon {
        viewport = viewport.with_icon(icon);
    }

    let options = NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "GreenKey - Password Generator",
        options,
        Box::new(|_cc| Ok(Box::new(greenkey::SuperPassApp::default()))),
    )
}

fn load_icon() -> Option<Arc<IconData>> {
    let img = image::open("assets/logo.png").ok()?.into_rgba8();
    let (w, h) = img.dimensions();

    Some(Arc::new(IconData {
        rgba: img.into_raw(),
        width: w as u32,
        height: h as u32,
    }))
}
