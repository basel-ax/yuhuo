use crate::config::Config;
use egui;
use egui::Widget;

#[derive(Debug, Default)]
pub struct SettingsWindow {
    pub open: bool,
}

impl SettingsWindow {
    pub fn show(&mut self, ctx: &egui::Context, config: &mut Config) -> bool {
        let mut changed = false;
        let mut close = false;

        egui::Window::new("Yuhuo Settings")
            .open(&mut self.open)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.heading("Configuration");
                ui.separator();

                ui.label("YouTube API Key");
                egui::TextEdit::singleline(&mut config.youtube_api_key)
                    .password(true)
                    .hint_text("AIzaSy...")
                    .ui(ui);

                ui.label("Video ID or URL");
                egui::TextEdit::singleline(&mut config.video_id)
                    .hint_text("dQw4w9WgXcQ")
                    .ui(ui);

                ui.separator();

                ui.label("Allowed Symbols (characters to watch)");
                egui::TextEdit::singleline(&mut config.allowed_symbols)
                    .hint_text("?!.wha")
                    .ui(ui);

                ui.label("Consecutive Count (minimum run length)");
                let mut count = config.consecutive_count as i32;
                ui.add(egui::Slider::new(&mut count, 1..=10).text("chars"));
                config.consecutive_count = count.max(1) as u32;

                ui.separator();

                ui.horizontal(|ui| {
                    if ui.button("Save").clicked() {
                        changed = true;
                        close = true;
                    }
                    if ui.button("Cancel").clicked() {
                        close = true;
                    }
                });
            });

        if close {
            self.open = false;
        }
        changed
    }
}
