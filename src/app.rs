use crate::config::Config;
use crate::debug::DebugConsole;
use crate::input;
use crate::processor::{self, CommentMatch};
use crate::settings::SettingsWindow;
use crate::tray::{TrayAction, TrayManager};
use crate::youtube::YouTubeClient;
use eframe::egui;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use tokio::runtime::Builder;
use tokio::sync::mpsc;

pub struct YuhuoApp {
    config: Config,
    settings: SettingsWindow,
    debug_console: DebugConsole,
    tray: TrayManager,
    comment_rx: Option<mpsc::Receiver<String>>,
    comment_tx: Option<mpsc::Sender<String>>,
    cancel_polling: Option<Arc<AtomicBool>>,
    polling_thread: Option<thread::JoinHandle<()>>,
    comments_processed: u64,
    keys_triggered: u64,
    last_match: Option<CommentMatch>,
    monitoring: bool,
}

impl YuhuoApp {
    pub fn new(config: Config, tray: TrayManager) -> Self {
        Self {
            config,
            settings: SettingsWindow::default(),
            debug_console: DebugConsole::default(),
            tray,
            comment_rx: None,
            comment_tx: None,
            cancel_polling: None,
            polling_thread: None,
            comments_processed: 0,
            keys_triggered: 0,
            last_match: None,
            monitoring: false,
        }
    }

    fn start_monitoring(&mut self) {
        if self.monitoring {
            return;
        }
        let api_key = self.config.youtube_api_key.clone();
        let video_id = self.config.video_id.clone();
        if api_key.is_empty() || video_id.is_empty() {
            self.tray.set_status("Misconfigured");
            return;
        }
        let (tx, rx) = mpsc::channel::<String>(256);
        let tx_for_thread = tx.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let cancel_clone = cancel.clone();
        let client = YouTubeClient::new(api_key);

        let handle = thread::spawn(move || {
            let rt = match Builder::new_current_thread().enable_all().build() {
                Ok(rt) => rt,
                Err(e) => {
                    tracing::event!(
                        tracing::Level::ERROR,
                        event.name = "youtube.runtime_error",
                        error.message = e.to_string(),
                    );
                    return;
                }
            };
            rt.block_on(async {
                let result: Result<(), crate::errors::YoutubeError> =
                    client.poll_comments(&video_id, tx_for_thread, cancel_clone).await;
                if let Err(e) = result {
                    tracing::event!(
                        tracing::Level::ERROR,
                        event.name = "youtube.poll_error",
                        error.message = e.to_string(),
                    );
                }
            });
        });

        self.comment_rx = Some(rx);
        self.comment_tx = Some(tx);
        self.cancel_polling = Some(cancel);
        self.polling_thread = Some(handle);
        self.monitoring = true;
        self.tray.set_status("Monitoring");
    }

    fn stop_monitoring(&mut self) {
        if let Some(cancel) = self.cancel_polling.take() {
            cancel.store(true, Ordering::Relaxed);
        }
        if let Some(handle) = self.polling_thread.take() {
            let _ = handle.join();
        }
        self.comment_rx = None;
        self.comment_tx = None;
        self.monitoring = false;
        self.tray.set_status("Disconnected");
    }

    fn process_incoming_comments(&mut self) {
        let Some(rx) = &mut self.comment_rx else {
            return;
        };
        loop {
            match rx.try_recv() {
                Ok(comment) => {
                    self.comments_processed += 1;
                    let threshold = self.config.consecutive_count;
                    let allowed = &self.config.allowed_symbols;
                    let match_result = processor::process_comment(&comment, allowed, threshold);

                    self.debug_console.push(
                        comment.clone(),
                        match_result.is_some(),
                        match_result.as_ref().map(|m| m.symbol),
                        match_result.as_ref().map(|m| m.run_length),
                    );

                    if let Some(m) = match_result {
                        self.keys_triggered += 1;
                        self.last_match = Some(m.clone());
                        tracing::event!(
                            tracing::Level::INFO,
                            event.name = "comment.match",
                            comment_text = comment,
                            match_symbol = m.symbol.to_string(),
                            match_run_length = m.run_length,
                            stats_total_keys = self.keys_triggered,
                        );
                        if let Err(e) = input::simulate_key_press(m.symbol) {
                            tracing::event!(
                                tracing::Level::ERROR,
                                event.name = "input.error",
                                error.message = e.to_string(),
                            );
                        }
                    }
                }
                Err(mpsc::error::TryRecvError::Empty) => break,
                Err(mpsc::error::TryRecvError::Disconnected) => {
                    self.monitoring = false;
                    self.tray.set_status("Disconnected");
                    break;
                }
            }
        }
    }
}

impl eframe::App for YuhuoApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        match self.tray.poll_action() {
            TrayAction::OpenSettings => self.settings.open = true,
            TrayAction::None => {}
        }

        self.process_incoming_comments();

        if !self.monitoring
            && !self.config.youtube_api_key.is_empty()
            && !self.config.video_id.is_empty()
        {
            self.start_monitoring();
        }

        let mut settings_changed = false;
        if self.settings.open {
            let config = &mut self.config;
            settings_changed = self.settings.show(&ctx, config);
        }
        if settings_changed {
            let _ = self.config.save();
            self.stop_monitoring();
        }

        egui::Panel::top("status_bar").show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                let status = if self.monitoring { "●" } else { "○" };
                ui.label(format!(
                    "{status} {}",
                    if self.monitoring { "Monitoring" } else { "Idle" }
                ));
                ui.separator();
                ui.label(format!("Comments: {}", self.comments_processed));
                ui.label(format!("Keys: {}", self.keys_triggered));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let debug_label = if self.debug_console.open {
                        "Debug ▾"
                    } else {
                        "Debug ▸"
                    };
                    if ui.button(debug_label).clicked() {
                        self.debug_console.open = !self.debug_console.open;
                    }
                    if ui.button("⚙ Settings").clicked() {
                        self.settings.open = !self.settings.open;
                    }
                    if ui.button("Quit").clicked() {
                        self.stop_monitoring();
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
        });

        ui.heading("Yuhuo");
        ui.label("YouTube comment to keyboard event proxy.");
        ui.separator();
        if let Some(m) = &self.last_match {
            ui.label(format!("Last trigger: '{}' (x{})", m.symbol, m.run_length));
        } else {
            ui.label("No triggers yet.");
        }
        if !self.monitoring {
            ui.separator();
            ui.colored_label(
                egui::Color32::RED,
                "Not monitoring. Configure API key and video ID in Settings.",
            );
        }
        ui.separator();
        ui.label("Tray icon: click to open Settings");
        ui.label("Right-click tray: quick menu");

        if self.debug_console.open {
            ui.separator();
            self.debug_console.ui(ui);
        }
    }
}
