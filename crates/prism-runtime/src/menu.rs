#[cfg(any(target_os = "windows", target_os = "macos"))]
use muda::ContextMenu;
use muda::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use prism_core::MenuBarItemConfig;
#[cfg(any(target_os = "windows", target_os = "macos"))]
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

pub fn show_context_menu(window: &Window, items: &[(String, String)]) {
    if items.is_empty() {
        return;
    }
    let menu = Menu::new();
    for (id, label) in items {
        if label == "---" {
            let _ = menu.append(&PredefinedMenuItem::separator());
        } else {
            let mi = MenuItem::with_id(id, label, true, None);
            let _ = menu.append(&mi);
        }
    }

    #[cfg(target_os = "windows")]
    if let Ok(handle) = window.window_handle()
        && let RawWindowHandle::Win32(win32) = handle.as_raw()
    {
        unsafe {
            let _ = menu.show_context_menu_for_hwnd(win32.hwnd.get(), None);
        }
    }

    #[cfg(target_os = "macos")]
    if let Ok(handle) = window.window_handle() {
        if let RawWindowHandle::AppKit(appkit) = handle.as_raw() {
            unsafe {
                let _ = menu.show_context_menu_for_nsview(appkit.ns_view.as_ptr() as _, None);
            }
        }
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = window;
    }
}

pub fn build_native_menu(window: &Window, menu_cfg: &[MenuBarItemConfig]) -> Option<Menu> {
    if menu_cfg.is_empty() {
        return None;
    }

    let menu = Menu::new();
    for top in menu_cfg {
        let submenu = Submenu::new(&top.label, true);
        for item in &top.items {
            if item.separator {
                let _ = submenu.append(&PredefinedMenuItem::separator());
            } else {
                let mi = MenuItem::with_id(&item.id, &item.label, true, None);
                let _ = submenu.append(&mi);
            }
        }
        let _ = menu.append(&submenu);
    }

    #[cfg(target_os = "windows")]
    if let Ok(handle) = window.window_handle()
        && let RawWindowHandle::Win32(win32) = handle.as_raw()
    {
        unsafe {
            let _ = menu.init_for_hwnd(win32.hwnd.get());
        }
        crate::menu_theme::sync_menu_theme(window);
    }

    #[cfg(target_os = "macos")]
    {
        let _ = window;
        menu.init_for_nsapp();
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = window;
    }

    Some(menu)
}
