#![windows_subsystem = "windows"]

extern crate core;

mod enums;
mod fonts;
mod godzilla_decoder;
mod ui;

use crate::ui::{CenterUi, TopUi};
use eframe::egui;

// 定义我们的应用结构体
#[derive(Default)]
struct MyApp {
    // 我们可以给应用添加一些状态，比如一个数字
    my_number: f32,
    center_panel_ui: CenterUi,
    top_panel_ui: TopUi,
}

// 为 MyApp 实现 eframe::App trait
impl eframe::App for MyApp {
    // 这个方法会被 egui 自动调用，用于渲染和更新 UI
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("my_top_panel").show(ctx, |ui| {
            self.top_panel_ui.show(ui);
        });
        // 创建一个中央面板

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                self.center_panel_ui.show(ui);
            });
        });
    }
}

// 主函数
fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([700.0, 500.0]),
        ..Default::default()
    };
    eframe::run_native(
        "哥斯拉流量解析器", // 窗口标题
        options,
        Box::new(|cc| {
            // 加载并设置字体
            let fonts = fonts::load_fonts();
            cc.egui_ctx.set_fonts(fonts);
            Ok(Box::<MyApp>::default())
        }),
    )
}
