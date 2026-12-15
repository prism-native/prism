use tray_icon::menu::{Menu, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

#[derive(Default)]
pub struct TrayManager {
    icon: Option<TrayIcon>,
}

impl TrayManager {
    pub fn create(&mut self, tooltip: &str, items: &[(String, String)]) {
        self.icon = None;

        let menu = Menu::new();
        for (id, label) in items {
            if label == "---" {
                let _ = menu.append(&PredefinedMenuItem::separator());
            } else {
                let item = MenuItem::with_id(id, label, true, None);
                let _ = menu.append(&item);
            }
        }

        let Some(rgba_icon) = default_prism_icon() else {
            return;
        };

        let mut builder = TrayIconBuilder::new()
            .with_tooltip(tooltip)
            .with_icon(rgba_icon);

        if !items.is_empty() {
            builder = builder.with_menu(Box::new(menu));
        }

        match builder.build() {
            Ok(tray) => self.icon = Some(tray),
            Err(e) => eprintln!("[Prism] Failed to create system tray: {e}"),
        }
    }

    pub fn set_tooltip(&self, tooltip: &str) {
        if let Some(tray) = &self.icon {
            let _ = tray.set_tooltip(Some(tooltip));
        }
    }

    pub fn destroy(&mut self) {
        self.icon = None;
    }
}

/// Generates a crisp 16x16 Prism blue diamond icon in RGBA format.
fn default_prism_icon() -> Option<Icon> {
    const SIZE: u32 = 16;
    let mut rgba = vec![0u8; (SIZE * SIZE * 4) as usize];
    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = (x as i32 - 7).abs();
            let dy = (y as i32 - 7).abs();
            let idx = ((y * SIZE + x) * 4) as usize;
            if dx + dy <= 6 {
                // Prism Indigo (#6366F1) with bright center
                let boost = ((6 - (dx + dy)) * 14) as u8;
                rgba[idx] = 99u8.saturating_add(boost);
                rgba[idx + 1] = 102u8.saturating_add(boost);
                rgba[idx + 2] = 241;
                rgba[idx + 3] = 255;
            }
        }
    }
    Icon::from_rgba(rgba, SIZE, SIZE).ok()
}
