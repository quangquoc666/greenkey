use eframe::egui::{Context, FontDefinitions, FontFamily};
use std::sync::Arc;

pub fn setup_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();

    fonts.font_data.insert(
        "noto_sans".to_owned(),
        Arc::from(eframe::egui::FontData::from_static(include_bytes!(
            "../assets/NotoSans-Regular.ttf"
        ))),
    );

    // Thêm font Noto Sans Bold
    fonts.font_data.insert(
        "noto_sans_bold".to_owned(),
        Arc::from(eframe::egui::FontData::from_static(include_bytes!(
            "../assets/NotoSans-Bold.ttf"
        ))),
    );

    // Ưu tiên font Noto Sans cho Proportional
    if let Some(proportional) = fonts.families.get_mut(&FontFamily::Proportional) {
        proportional.insert(0, "noto_sans".to_owned());
    }

    // Ưu tiên font Noto Sans Bold cho Monospace
    if let Some(monospace) = fonts.families.get_mut(&FontFamily::Monospace) {
        monospace.insert(0, "noto_sans_bold".to_owned());
    }

    ctx.set_fonts(fonts);
}
