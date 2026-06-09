//! Debug console — live log of incoming YouTube comments and processing results.
//!
//! Provides a scrollable panel that displays every incoming comment with
//! timestamp and whether it triggered a key press. Color-coded for quick
//! visual scanning.

use chrono::Local;
use std::collections::VecDeque;

/// A single event in the debug log.
#[derive(Debug, Clone)]
pub struct DebugEvent {
    /// Formatted wall-clock time when the comment was received.
    pub time: String,
    /// The raw comment text.
    pub comment: String,
    /// Whether this comment triggered a key press.
    pub matched: bool,
    /// The symbol that matched, if any.
    pub symbol: Option<char>,
    /// The run length (consecutive count) that matched, if any.
    pub run_length: Option<u32>,
}

/// A scrollable debug log that stores recent comment processing events.
///
/// Maintains a ring buffer of [`DebugEvent`]s. When the buffer reaches
/// `max_events`, the oldest entry is dropped (FIFO).
#[derive(Debug)]
pub struct DebugConsole {
    /// Whether the debug panel is visible in the UI.
    pub open: bool,
    /// Ring buffer of recent events (newest last).
    events: VecDeque<DebugEvent>,
    /// Maximum number of events to keep.
    max_events: usize,
}

impl Default for DebugConsole {
    fn default() -> Self {
        Self {
            open: false,
            events: VecDeque::with_capacity(1000),
            max_events: 1000,
        }
    }
}

impl DebugConsole {
    /// Pushes a new event onto the log, trimming old entries if at capacity.
    pub fn push(&mut self, comment: String, matched: bool, symbol: Option<char>, run_length: Option<u32>) {
        let event = DebugEvent {
            time: Local::now().format("%H:%M:%S").to_string(),
            comment,
            matched,
            symbol,
            run_length,
        };
        if self.events.len() >= self.max_events {
            self.events.pop_front();
        }
        self.events.push_back(event);
    }

    /// Renders the debug log panel into the given [`egui::Ui`].
    ///
    /// Draws a header row (label + Clear button) followed by a scrollable,
    /// auto-scrolling list of events. Matched entries are highlighted in
    /// green; unmatched entries use the default text color.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        // --- Header ---
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Debug Console").strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Clear").clicked() {
                    self.events.clear();
                }
            });
        });
        ui.separator();

        if self.events.is_empty() {
            ui.label("No events yet.");
            return;
        }

        // Monospace font for a console-like feel
        ui.style_mut()
            .text_styles
            .insert(egui::TextStyle::Body, egui::FontId::monospace(12.0));

        let row_height = 16.0;
        let total = self.events.len();

        egui::ScrollArea::vertical()
            .auto_shrink([false; 2])
            .stick_to_bottom(true)
            .max_height(200.0)
            .show_rows(ui, row_height, total, |ui, range| {
                for i in range {
                    let Some(event) = self.events.get(i) else {
                        continue;
                    };

                    // Truncate very long comments to keep the layout tidy
                    let display = if event.comment.len() > 200 {
                        format!("{}…", &event.comment[..200])
                    } else {
                        event.comment.clone()
                    };

                    ui.horizontal(|ui| {
                        // Dimmed timestamp
                        ui.label(
                            egui::RichText::new(format!("{}  ", event.time))
                                .color(egui::Color32::GRAY),
                        );

                        if event.matched {
                            let symbol = event.symbol.unwrap_or('?');
                            let run = event.run_length.unwrap_or(0);
                            ui.label(
                                egui::RichText::new(format!("[MATCH] '{}' x{}  ", symbol, run))
                                    .color(egui::Color32::LIGHT_GREEN)
                                    .strong(),
                            );
                        }

                        ui.label(display);
                    });
                }
            });
    }
}
