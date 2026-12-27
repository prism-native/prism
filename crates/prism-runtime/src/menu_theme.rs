//! Native menu bar and title bar theming (Windows Win32 `WM_UAHDRAWMENU*` + `uxtheme`).

use winit::window::{Theme, Window};

#[cfg(target_os = "windows")]
mod win {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicBool, Ordering};
    use winit::window::{Theme, Window};

    const WM_UAHDRAWMENU: u32 = 0x0091;
    const WM_UAHDRAWMENUITEM: u32 = 0x0092;
    const WM_NCPAINT: u32 = 0x0085;
    const WM_NCACTIVATE: u32 = 0x0086;

    const OBJID_MENU: i32 = -3; // 0xFFFFFFFD
    const MIIM_STRING: u32 = 0x0000_0040;
    const ODS_SELECTED: u32 = 0x0001;
    const ODS_GRAYED: u32 = 0x0002;
    const ODS_DISABLED: u32 = 0x0004;
    const ODS_HOTLIGHT: u32 = 0x0040;
    const ODS_INACTIVE: u32 = 0x0080;

    const TRANSPARENT: i32 = 1;
    const DT_CENTER: u32 = 0x0000_0001;
    const DT_VCENTER: u32 = 0x0000_0004;
    const DT_SINGLELINE: u32 = 0x0000_0020;
    const SUBCLASS_ID: usize = 0x5052_4953; // "PRIS"
    const SWP_NOSIZE: u32 = 0x0001;
    const SWP_NOMOVE: u32 = 0x0002;
    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_NOACTIVATE: u32 = 0x0010;
    const SWP_FRAMECHANGED: u32 = 0x0020;

    // Colors in COLORREF (0x00BBGGRR)
    const DARK_BG: u32 = 0x001E_1E1E; // #1e1e1e
    const DARK_HOVER: u32 = 0x0032_3232; // #323232
    const DARK_BORDER: u32 = 0x0038_3838; // #383838
    const DARK_TEXT: u32 = 0x00F0_F0F0; // #f0f0f0
    const DARK_TEXT_MUTED: u32 = 0x008C_8C8C; // #8c8c8c

    const LIGHT_BG: u32 = 0x00F3_F3F3; // #f3f3f3
    const LIGHT_HOVER: u32 = 0x00E0_E0E0; // #e0e0e0
    const LIGHT_BORDER: u32 = 0x00D8_D8D8; // #d8d8d8
    const LIGHT_TEXT: u32 = 0x0011_1111; // #111111
    const LIGHT_TEXT_MUTED: u32 = 0x0076_7676; // #767676

    static IS_DARK: AtomicBool = AtomicBool::new(false);

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    struct MenuBarInfo {
        cb_size: u32,
        rc_bar: Rect,
        h_menu: isize,
        hwnd_menu: isize,
        flags: u32,
    }

    #[repr(C)]
    struct UahMenu {
        hmenu: isize,
        hdc: isize,
        dw_flags: u32,
    }

    #[repr(C)]
    struct UahMenuItem {
        i_position: i32,
        _padding: u32,
    }

    #[repr(C)]
    struct DrawItemStruct {
        ctl_type: u32,
        ctl_id: u32,
        item_id: u32,
        item_action: u32,
        item_state: u32,
        hwnd_item: isize,
        hdc: isize,
        rc_item: Rect,
        item_data: usize,
    }

    #[repr(C)]
    struct UahDrawMenuItem {
        dis: DrawItemStruct,
        um: UahMenu,
        umi: UahMenuItem,
    }

    #[repr(C)]
    struct MenuItemInfoW {
        cb_size: u32,
        f_mask: u32,
        f_type: u32,
        f_state: u32,
        w_id: u32,
        h_sub_menu: isize,
        hbmp_checked: isize,
        hbmp_unchecked: isize,
        dw_item_data: usize,
        dw_type_data: *mut u16,
        cch: u32,
        hbmp_item: isize,
    }

    type SubclassProc = Option<
        unsafe extern "system" fn(
            hwnd: isize,
            msg: u32,
            wparam: usize,
            lparam: isize,
            id_subclass: usize,
            ref_data: usize,
        ) -> isize,
    >;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn DrawMenuBar(hwnd: isize) -> i32;
        fn SetWindowPos(
            hwnd: isize,
            hwnd_insert_after: isize,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> i32;
        fn GetWindowRect(hwnd: isize, lp_rect: *mut Rect) -> i32;
        fn GetWindowDC(hwnd: isize) -> isize;
        fn ReleaseDC(hwnd: isize, hdc: isize) -> i32;
        fn GetMenuBarInfo(hwnd: isize, id_object: i32, id_item: i32, pmbi: *mut MenuBarInfo)
        -> i32;
        fn GetMenuItemInfoW(
            hmenu: isize,
            item: u32,
            by_position: i32,
            lpmii: *mut MenuItemInfoW,
        ) -> i32;
        fn FillRect(hdc: isize, lprc: *const Rect, hbr: isize) -> i32;
        fn DrawTextW(
            hdc: isize,
            lpch_text: *const u16,
            cch_text: i32,
            lprc: *mut Rect,
            format: u32,
        ) -> i32;
    }

    #[link(name = "gdi32")]
    unsafe extern "system" {
        fn CreateSolidBrush(color: u32) -> isize;
        fn DeleteObject(ho: isize) -> i32;
        fn SetBkMode(hdc: isize, mode: i32) -> i32;
        fn SetTextColor(hdc: isize, color: u32) -> u32;
    }

    #[link(name = "comctl32")]
    unsafe extern "system" {
        fn SetWindowSubclass(
            hwnd: isize,
            pfn_subclass: SubclassProc,
            u_id_subclass: usize,
            dw_ref_data: usize,
        ) -> i32;
        fn DefSubclassProc(hwnd: isize, u_msg: u32, wparam: usize, lparam: isize) -> isize;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryA(lp_lib_file_name: *const u8) -> isize;
        fn GetProcAddress(h_module: isize, lp_proc_name: *const c_void) -> *const c_void;
    }

    fn set_uxtheme_app_mode(dark: bool) {
        // SetPreferredAppMode (ordinal 135): 2 = ForceDark, 3 = ForceLight
        // FlushMenuThemes (ordinal 136): refreshes native popup menu colors
        unsafe {
            let uxtheme = LoadLibraryA(c"uxtheme.dll".as_ptr().cast());
            if uxtheme == 0 {
                return;
            }
            let set_mode = GetProcAddress(uxtheme, 135usize as *const c_void);
            if !set_mode.is_null() {
                let func: extern "system" fn(i32) -> i32 = std::mem::transmute(set_mode);
                func(if dark { 2 } else { 3 });
            }
            let flush = GetProcAddress(uxtheme, 136usize as *const c_void);
            if !flush.is_null() {
                let func: extern "system" fn() = std::mem::transmute(flush);
                func();
            }
        }
    }

    unsafe fn paint_menu_bar_line(hwnd: isize, dark: bool) {
        let mut mbi = MenuBarInfo {
            cb_size: std::mem::size_of::<MenuBarInfo>() as u32,
            rc_bar: Rect {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            },
            h_menu: 0,
            hwnd_menu: 0,
            flags: 0,
        };
        if unsafe { GetMenuBarInfo(hwnd, OBJID_MENU, 0, &mut mbi) } == 0 {
            return;
        }
        let mut win_rect = Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if unsafe { GetWindowRect(hwnd, &mut win_rect) } == 0 {
            return;
        }
        let line_rect = Rect {
            left: mbi.rc_bar.left - win_rect.left,
            top: mbi.rc_bar.bottom - win_rect.top,
            right: mbi.rc_bar.right - win_rect.left,
            bottom: (mbi.rc_bar.bottom - win_rect.top) + 1,
        };
        let hdc = unsafe { GetWindowDC(hwnd) };
        if hdc == 0 {
            return;
        }
        let brush = unsafe { CreateSolidBrush(if dark { DARK_BORDER } else { LIGHT_BORDER }) };
        if brush != 0 {
            unsafe {
                FillRect(hdc, &line_rect, brush);
                DeleteObject(brush);
            }
        }
        unsafe { ReleaseDC(hwnd, hdc) };
    }

    unsafe extern "system" fn menu_subclass_proc(
        hwnd: isize,
        msg: u32,
        wparam: usize,
        lparam: isize,
        _id_subclass: usize,
        _ref_data: usize,
    ) -> isize {
        let dark = IS_DARK.load(Ordering::Relaxed);
        match msg {
            WM_UAHDRAWMENU => {
                if lparam == 0 {
                    return unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) };
                }
                let p_udm = unsafe { &*(lparam as *const UahMenu) };
                let mut mbi = MenuBarInfo {
                    cb_size: std::mem::size_of::<MenuBarInfo>() as u32,
                    rc_bar: Rect {
                        left: 0,
                        top: 0,
                        right: 0,
                        bottom: 0,
                    },
                    h_menu: 0,
                    hwnd_menu: 0,
                    flags: 0,
                };
                if unsafe { GetMenuBarInfo(hwnd, OBJID_MENU, 0, &mut mbi) } != 0 {
                    let mut win_rect = Rect {
                        left: 0,
                        top: 0,
                        right: 0,
                        bottom: 0,
                    };
                    if unsafe { GetWindowRect(hwnd, &mut win_rect) } != 0 {
                        let rc = Rect {
                            left: mbi.rc_bar.left - win_rect.left,
                            top: mbi.rc_bar.top - win_rect.top,
                            right: mbi.rc_bar.right - win_rect.left,
                            bottom: (mbi.rc_bar.bottom - win_rect.top) + 1,
                        };
                        let brush =
                            unsafe { CreateSolidBrush(if dark { DARK_BG } else { LIGHT_BG }) };
                        if brush != 0 {
                            unsafe {
                                FillRect(p_udm.hdc, &rc, brush);
                                DeleteObject(brush);
                            }
                        }
                    }
                }
                0
            }
            WM_UAHDRAWMENUITEM => {
                if lparam == 0 {
                    return unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) };
                }
                let p_udmi = unsafe { &mut *(lparam as *mut UahDrawMenuItem) };
                let mut buf = [0u16; 256];
                let mut mii = MenuItemInfoW {
                    cb_size: std::mem::size_of::<MenuItemInfoW>() as u32,
                    f_mask: MIIM_STRING,
                    f_type: 0,
                    f_state: 0,
                    w_id: 0,
                    h_sub_menu: 0,
                    hbmp_checked: 0,
                    hbmp_unchecked: 0,
                    dw_item_data: 0,
                    dw_type_data: buf.as_mut_ptr(),
                    cch: buf.len() as u32,
                    hbmp_item: 0,
                };
                unsafe {
                    GetMenuItemInfoW(p_udmi.um.hmenu, p_udmi.umi.i_position as u32, 1, &mut mii);
                }
                let state = p_udmi.dis.item_state;
                let is_hot = (state & (ODS_SELECTED | ODS_HOTLIGHT)) != 0;
                let is_muted = (state & (ODS_INACTIVE | ODS_GRAYED | ODS_DISABLED)) != 0;

                let bg_color = match (dark, is_hot) {
                    (true, true) => DARK_HOVER,
                    (true, false) => DARK_BG,
                    (false, true) => LIGHT_HOVER,
                    (false, false) => LIGHT_BG,
                };
                let text_color = match (dark, is_muted) {
                    (true, true) => DARK_TEXT_MUTED,
                    (true, false) => DARK_TEXT,
                    (false, true) => LIGHT_TEXT_MUTED,
                    (false, false) => LIGHT_TEXT,
                };

                let brush = unsafe { CreateSolidBrush(bg_color) };
                if brush != 0 {
                    unsafe {
                        FillRect(p_udmi.um.hdc, &p_udmi.dis.rc_item, brush);
                        DeleteObject(brush);
                    }
                }
                unsafe {
                    SetBkMode(p_udmi.um.hdc, TRANSPARENT);
                    SetTextColor(p_udmi.um.hdc, text_color);
                    let len = buf.iter().position(|&c| c == 0).unwrap_or(0) as i32;
                    DrawTextW(
                        p_udmi.um.hdc,
                        buf.as_ptr(),
                        len,
                        &mut p_udmi.dis.rc_item,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                    );
                }
                0
            }
            WM_NCPAINT | WM_NCACTIVATE => {
                let res = unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) };
                unsafe { paint_menu_bar_line(hwnd, dark) };
                res
            }
            _ => unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) },
        }
    }

    pub fn install_and_apply(window: &Window, dark: bool) {
        IS_DARK.store(dark, Ordering::Relaxed);
        set_uxtheme_app_mode(dark);

        if let Ok(handle) = window.window_handle()
            && let RawWindowHandle::Win32(win32) = handle.as_raw()
        {
            let hwnd = win32.hwnd.get();
            unsafe {
                SetWindowSubclass(hwnd, Some(menu_subclass_proc), SUBCLASS_ID, 0);
                SetWindowPos(
                    hwnd,
                    0,
                    0,
                    0,
                    0,
                    0,
                    SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
                DrawMenuBar(hwnd);
                paint_menu_bar_line(hwnd, dark);
            }
        }
    }

    pub fn effective_is_dark(window: &Window, theme: Option<Theme>) -> bool {
        match theme {
            Some(Theme::Dark) => true,
            Some(Theme::Light) => false,
            None => matches!(window.theme(), Some(Theme::Dark)),
        }
    }
}

pub fn apply_window_theme(window: &Window, theme: Option<Theme>) {
    window.set_theme(theme);
    #[cfg(target_os = "windows")]
    {
        let dark = win::effective_is_dark(window, theme);
        win::install_and_apply(window, dark);
    }
}

pub fn sync_menu_theme(window: &Window) {
    #[cfg(target_os = "windows")]
    {
        let dark = matches!(window.theme(), Some(Theme::Dark));
        win::install_and_apply(window, dark);
    }
    #[cfg(not(target_os = "windows"))]
    let _ = window;
}
