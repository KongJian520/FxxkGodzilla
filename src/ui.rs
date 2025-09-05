use crate::godzilla_decoder::phpdecode::{php_request_decode, php_response_decode};

use crate::enums::{
    AspEncoderType, CSharpEncoderType, DecodeErrorType, JavaEncoderType, PayloadType,
    PhpEncoderType,
};
use eframe::egui;
use egui::Widget;

pub struct CenterUi {
    request_error_types: DecodeErrorType,
    response_error_types: DecodeErrorType,
    request_input: String,
    request_output: String,
    response_input: String,
    response_output: String,
    password: String,
    key: String,
    payload_type: PayloadType,
    php_encoder_type: PhpEncoderType,
    asp_encoder_type: AspEncoderType,
    java_encoder_type: JavaEncoderType,
    csharp_encoder_type: CSharpEncoderType,
}
#[derive(Default)]
pub struct TopUi {
    main_menu: MyMenu,
}
#[derive(Default)]
pub struct MyMenu {}

impl TopUi {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        ui.menu_button("菜单", |ui| {
            if ui.button("选项1").clicked() {}
            if ui.button("选项2").clicked() {
                ui.close()
            }
        });
    }
}
impl Default for CenterUi {
    fn default() -> Self {
        Self {
            request_error_types: DecodeErrorType::Ok,
            password: "flag2is91dc".to_owned(), // Set the initial value here
            key: "90b340cbee163dfe".to_owned(),
            payload_type: PayloadType::PHP,
            php_encoder_type: PhpEncoderType::PhpXorBase64,
            asp_encoder_type: AspEncoderType::AspBase64,
            csharp_encoder_type: CSharpEncoderType::CSharpAesBase64,
            java_encoder_type: JavaEncoderType::JavaAesBase64,
            response_input: Default::default(),
            response_output: Default::default(),
            request_input: Default::default(),
            request_output: Default::default(),
            response_error_types: DecodeErrorType::Ok,
        }
    }
}
impl CenterUi {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let ui_width = ui.available_width();
        let input_rows = 10;

        ui.horizontal(|ui| {
            ui.label("密码:");
            ui.add(egui::TextEdit::singleline(&mut self.password).desired_width(ui_width * 0.15));
            ui.label("密钥:");
            ui.add(egui::TextEdit::singleline(&mut self.key).desired_width(ui_width * 0.15));
            ui.label("编码:");
            egui::ComboBox::from_id_salt("payload_type")
                .selected_text(format!("{:?}", self.payload_type))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.payload_type, PayloadType::PHP, "PHP");
                    ui.selectable_value(&mut self.payload_type, PayloadType::ASP, "ASP");
                    ui.selectable_value(&mut self.payload_type, PayloadType::CSharp, "CSharp");
                    ui.selectable_value(&mut self.payload_type, PayloadType::Java, "Java");
                });
            ui.label("加密器:");
            match self.payload_type {
                PayloadType::PHP => {
                    egui::ComboBox::from_id_salt("php_encoder_type")
                        .selected_text(format!("{:?}", self.php_encoder_type))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.php_encoder_type,
                                PhpEncoderType::PhpEvalXorBase64,
                                "PhpEvalXorBase64",
                            );
                            ui.selectable_value(
                                &mut self.php_encoder_type,
                                PhpEncoderType::PhpXorRaw,
                                "PhpXorRaw",
                            );
                            ui.selectable_value(
                                &mut self.php_encoder_type,
                                PhpEncoderType::PhpXorBase64,
                                "PhpEvalBase64",
                            );
                        });
                }
                PayloadType::ASP => {
                    egui::ComboBox::from_id_salt("asp_encoder_type")
                        .selected_text(format!("{:?}", self.asp_encoder_type))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.asp_encoder_type,
                                AspEncoderType::AspEvalXorBase64,
                                "AspEvalXorBase64",
                            );
                            ui.selectable_value(
                                &mut self.asp_encoder_type,
                                AspEncoderType::AspEvalBase64,
                                "AspEvalBase64",
                            );
                            ui.selectable_value(
                                &mut self.asp_encoder_type,
                                AspEncoderType::AspBase64,
                                "AspBase64",
                            );
                            ui.selectable_value(
                                &mut self.asp_encoder_type,
                                AspEncoderType::AspXorRaw,
                                "AspXorRaw",
                            );
                        });
                }
                PayloadType::CSharp => {
                    egui::ComboBox::from_id_salt("csharp_encoder_type")
                        .selected_text(format!("{:?}", self.csharp_encoder_type))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.csharp_encoder_type,
                                CSharpEncoderType::CsharpAsmxAesBase64,
                                "CsharpAsmxAesBase64",
                            );
                            ui.selectable_value(
                                &mut self.csharp_encoder_type,
                                CSharpEncoderType::CSharpEvalAesBase64,
                                "CSharpEvalAesBase64",
                            );
                            ui.selectable_value(
                                &mut self.csharp_encoder_type,
                                CSharpEncoderType::CSharpAesBase64,
                                "CSharpAesBase64",
                            );
                            ui.selectable_value(
                                &mut self.csharp_encoder_type,
                                CSharpEncoderType::CSharpAesRaw,
                                "CSharpAesRaw",
                            );
                        });
                }
                PayloadType::Java => {
                    egui::ComboBox::from_id_salt("java_encoder_type")
                        .selected_text(format!("{:?}", self.java_encoder_type))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.java_encoder_type,
                                JavaEncoderType::JavaAesBase64,
                                "JavaAesBase64",
                            );
                            ui.selectable_value(
                                &mut self.java_encoder_type,
                                JavaEncoderType::JavaAesRaw,
                                "JavaAesRaw",
                            );
                        });
                }
            }
        });
        ui.vertical_centered(|ui| {
            ui.heading(match self.response_error_types {
                DecodeErrorType::Ok => "一切正常",
                DecodeErrorType::EmptyInput => {
                    self.response_output = String::from("");
                    "写点什么吧"
                }
                DecodeErrorType::NotEnoughLength => "长度不够",
                DecodeErrorType::CantDecodeErrFromUtf8 => "无法使用UTF-8解码",
                DecodeErrorType::Base64DecodeErr => "Base64解码失败",
                DecodeErrorType::XorErr => "Xor解密失败",
                _ => "未知错误",
            });
        });
        ui.vertical_centered(|ui| {
            ui.heading("响应数据解码");
        });
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                egui::Label::new("输入:").ui(ui);
                let response_input = ui.add(
                    egui::TextEdit::multiline(&mut self.response_input)
                        .desired_width(ui_width / 2.0)
                        .desired_rows(input_rows),
                );
                if response_input.changed() {
                    match php_response_decode(
                        &self.php_encoder_type,
                        &self.response_input,
                        &self.password,
                        &self.key,
                    ) {
                        Ok(decoded_string) => {
                            self.response_output = decoded_string;
                            self.response_error_types = DecodeErrorType::Ok
                        }
                        Err(error_type) => self.response_error_types = error_type,
                    }
                }
            });

            ui.vertical(|ui| {
                egui::Label::new("输出:").ui(ui);
                ui.add(
                    egui::TextEdit::multiline(&mut self.response_output)
                        .desired_width(ui_width / 2.0)
                        .desired_rows(input_rows),
                );
            });
        });
        ui.vertical_centered(|ui| {
            ui.heading(match self.request_error_types {
                DecodeErrorType::Ok => "一切正常",
                DecodeErrorType::EmptyInput => {
                    self.response_output = String::from("");
                    "写点什么吧"
                }
                DecodeErrorType::NotEnoughLength => "长度不够",
                DecodeErrorType::CantDecodeErrFromUtf8 => "无法使用UTF-8解码",
                DecodeErrorType::Base64DecodeErr => "Base64解码失败",
                DecodeErrorType::XorErr => "Xor解密失败",
                DecodeErrorType::GZipDecodeErr => {"GZip解压失败"}
            });
        });
        ui.vertical_centered(|ui| {
            ui.heading("请求数据解码");
        });
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                egui::Label::new("输入:").ui(ui);
                let request_input = ui.add(
                    egui::TextEdit::multiline(&mut self.request_input)
                        .desired_width(ui_width / 2.0)
                        .desired_rows(input_rows),
                );
                if request_input.changed() {
                    match php_request_decode(
                        &self.php_encoder_type,
                        &self.request_input,
                        &self.password,
                        &self.key,
                    ) {
                        Ok(decoded_string) => {
                            self.request_output = decoded_string;
                            self.request_error_types = DecodeErrorType::Ok
                        }
                        Err(error_type) => self.request_error_types = error_type,
                    }
                }
            });

            ui.vertical(|ui| {
                egui::Label::new("输出:").ui(ui);
                ui.add(
                    egui::TextEdit::multiline(&mut self.request_output)
                        .desired_width(ui_width / 2.0)
                        .desired_rows(input_rows),
                );
            });
        });
    }
}
