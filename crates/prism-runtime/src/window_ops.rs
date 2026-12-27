use prism_js::WindowAction;
use winit::dpi::{LogicalPosition, LogicalSize, PhysicalPosition};
use winit::window::{Fullscreen, Icon, Window, WindowLevel};

use crate::app::PrismAppConfig;
use crate::menu::show_context_menu;

pub(crate) fn apply_window_action(window: &Window, action: WindowAction) {
    match action {
        WindowAction::SetTitle(t) => window.set_title(&t),
        WindowAction::Minimize => window.set_minimized(true),
        WindowAction::Maximize => window.set_maximized(true),
        WindowAction::Unmaximize => window.set_maximized(false),
        WindowAction::SetFullscreen(on) => {
            window.set_fullscreen(on.then_some(Fullscreen::Borderless(None)));
        }
        WindowAction::SetAlwaysOnTop(on) => {
            window.set_window_level(if on {
                WindowLevel::AlwaysOnTop
            } else {
                WindowLevel::Normal
            });
        }
        WindowAction::SetDecorations(on) => window.set_decorations(on),
        WindowAction::SetResizable(on) => window.set_resizable(on),
        WindowAction::SetSize(w, h) => {
            let _ = window.request_inner_size(LogicalSize::new(w, h));
        }
        WindowAction::SetPosition(x, y) => {
            window.set_outer_position(LogicalPosition::new(x, y));
        }
        WindowAction::Center => {
            if let Some(mon) = window
                .current_monitor()
                .or_else(|| window.primary_monitor())
            {
                let m_pos = mon.position();
                let m_size = mon.size();
                let w_size = window.outer_size();
                let cx = m_pos.x + (m_size.width as i32 - w_size.width as i32) / 2;
                let cy = m_pos.y + (m_size.height as i32 - w_size.height as i32) / 2;
                window.set_outer_position(PhysicalPosition::new(cx, cy));
            }
        }
        WindowAction::Show => window.set_visible(true),
        WindowAction::Hide => window.set_visible(false),
        WindowAction::Focus => window.focus_window(),
        WindowAction::SetTheme(theme_name) => {
            let theme = match theme_name.as_deref() {
                Some("dark") => Some(winit::window::Theme::Dark),
                Some("light") => Some(winit::window::Theme::Light),
                _ => None,
            };
            crate::menu_theme::apply_window_theme(window, theme);
        }
        WindowAction::PopupContextMenu(items) => show_context_menu(window, &items),
        WindowAction::SetMenuBar(_) => {}
    }
}

pub(crate) fn load_window_icon(app_config: &PrismAppConfig) -> Icon {
    let bytes = app_config.icon_bytes.clone().or_else(|| {
        app_config
            .config
            .icon
            .as_ref()
            .and_then(|path| app_config.app_dir.as_ref().map(|dir| dir.join(path)))
            .and_then(|path| std::fs::read(path).ok())
    });

    if let Some(bytes) = bytes {
        if let Ok(icon) = icon_from_bytes(&bytes) {
            return icon;
        }
        eprintln!("[Prism] Failed to decode configured app icon; using default icon");
    }
    default_window_icon()
}

fn icon_from_bytes(bytes: &[u8]) -> Result<Icon, String> {
    let image = image::load_from_memory(bytes)
        .map_err(|err| format!("invalid icon image: {err}"))?
        .into_rgba8();
    let (width, height) = image.dimensions();
    Icon::from_rgba(image.into_raw(), width, height).map_err(|err| err.to_string())
}

fn default_window_icon() -> Icon {
    let size = 64u32;
    let mut pixels = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let dx = x as i32 - 32;
            let dy = y as i32 - 32;
            let inside = dx * dx + dy * dy <= 29 * 29;
            let i = ((y * size + x) * 4) as usize;
            if inside {
                pixels[i..i + 4].copy_from_slice(&[37, 99, 235, 255]);
                if (20..=44).contains(&x) && (18..=45).contains(&y) && (x + y) % 7 < 3 {
                    pixels[i..i + 4].copy_from_slice(&[147, 197, 253, 255]);
                }
            }
        }
    }
    Icon::from_rgba(pixels, size, size).expect("generated default icon is valid")
}
