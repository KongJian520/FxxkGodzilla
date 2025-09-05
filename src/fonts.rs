use eframe::egui::{FontData, FontDefinitions};
use eframe::epaint;
use std::sync::Arc;

pub fn load_fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();

    // 示例：添加一个自定义字体（假设有 "my_font.ttf" 文件）
    fonts.font_data.insert(
        "kaiti".to_owned(),
        Arc::from(FontData::from_owned(
            include_bytes!("assest/fonts/simkai.ttf").to_vec(),
        )),
    );

    // 可以设置字体优先级
    fonts
        .families
        .get_mut(&epaint::text::FontFamily::Proportional)
        .unwrap()
        .push("kaiti".to_owned());
    fonts
}
