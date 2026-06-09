use tray::{Icon, MouseButton, TrayIcon, TrayIconBuilder, TrayIconEvent};
use std::sync::Mutex;

/// Manages the system tray icon lifecycle and event polling.
///
/// The tray icon shows the application status and supports left-click
/// (toggle main window) and right-click (context menu) via event polling.
pub struct TrayManager {
    icon: Mutex<TrayIcon>,
}

pub enum TrayAction {
    OpenSettings,
    None,
}

impl TrayManager {
    /// Creates a new tray icon with a default blue circle icon.
    pub fn new() -> anyhow::Result<Self> {
        let icon = create_default_icon();
        let tray_icon = TrayIconBuilder::new()
            .with_icon(icon)
            .with_tooltip("Yuhuo — Disconnected")
            .build()?;
        Ok(Self {
            icon: Mutex::new(tray_icon),
        })
    }

    /// Updates the tray tooltip to reflect the current status.
    pub fn set_status(&self, status: &str) {
        if let Ok(icon) = self.icon.lock() {
            let _ = icon.set_tooltip(Some(format!("Yuhuo — {status}")));
        }
    }

    /// Polls for a tray event and returns the corresponding action.
    ///
    /// Must be called regularly from the event loop to process input.
    pub fn poll_action(&self) -> TrayAction {
        let receiver = TrayIconEvent::receiver();
        while let Ok(event) = receiver.try_recv() {
            match event {
                TrayIconEvent::Click {
                    button: MouseButton::Right,
                    ..
                } => {
                    // Right-click: show context menu options.
                    // We return OpenSettings to let the app show a popup.
                    // The caller can display a small menu via egui.
                    return TrayAction::OpenSettings;
                }
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    ..
                } => {
                    return TrayAction::OpenSettings;
                }
                _ => {}
            }
        }
        TrayAction::None
    }
}

fn create_default_icon() -> Icon {
    let size = 32u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let cx = size as f32 / 2.0;
    let cy = size as f32 / 2.0;
    let r = size as f32 / 2.0 - 1.0;
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            let idx = ((y * size + x) * 4) as usize;
            if dist <= r {
                rgba[idx] = 0x44;
                rgba[idx + 1] = 0xAA;
                rgba[idx + 2] = 0xFF;
                rgba[idx + 3] = 0xFF;
            } else {
                rgba[idx + 3] = 0x00;
            }
        }
    }
    Icon::from_rgba(rgba, size, size).expect("valid icon dimensions")
}
