#![allow(clippy::arc_with_non_send_sync)]

#[cfg(feature = "webview")]
use std::borrow::Cow;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use muda::{Menu, MenuEvent};
use prism_core::{ElementId, FrontendMode, PaintItem, PluginDeclaration, PrismConfig};
use prism_js::{
    DisplayInfo, GlobalShortcutAction, JsEngine, SharedState, TrayAction, WakeCallback,
    WindowAction, frontend_modules,
};
#[cfg(feature = "webview")]
use prism_js::{apply_webview_storage_message, webview_storage_snapshot};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalPosition, LogicalSize};
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::ModifiersState;
use winit::window::{Fullscreen, Icon, Theme, Window, WindowId};
#[cfg(feature = "webview")]
use wry::http::Response;
#[cfg(feature = "webview")]
use wry::{WebView, WebViewBuilder};

#[cfg(feature = "webview")]
type WebViewHandle = WebView;
#[cfg(not(feature = "webview"))]
type WebViewHandle = ();

use crate::error_overlay::show_error_overlay;
use crate::hotkeys::GlobalHotkeyManager;
use crate::input;
use crate::menu::{build_native_menu, show_context_menu};
use crate::renderer::GpuRenderer;
use crate::transpile::load_entry_script;
use crate::tray::TrayManager;
use crate::watcher::{PrismEvent, spawn_hot_reload_watcher, spawn_network_watcher};

pub struct PrismAppConfig {
    pub config: PrismConfig,
    pub app_dir: Option<PathBuf>,
    pub entry_script: String,
    pub entry_path: Option<PathBuf>,
    pub entry_module: Option<String>,
    pub virtual_modules: HashMap<String, String>,
    pub preload_modules: Vec<String>,
    pub frontend_assets: HashMap<String, Vec<u8>>,
    pub icon_bytes: Option<Vec<u8>>,
    pub hot_reload: bool,
}

impl PrismAppConfig {
    pub fn from_directory(dir: impl Into<PathBuf>, hot_reload: bool) -> Result<Self, String> {
        let dir = dir.into();
        let config = PrismConfig::load_from_dir(&dir)?;
        let entry_path = if config.frontend.mode == FrontendMode::Webview {
            None
        } else {
            Some(dir.join(&config.entry))
        };
        let entry_script = if config.frontend.mode == FrontendMode::Webview {
            String::new()
        } else {
            load_entry_script(entry_path.as_ref().expect("native entry path is present"))?
        };

        Ok(Self {
            config,
            app_dir: Some(dir),
            entry_script,
            entry_path,
            entry_module: None,
            virtual_modules: HashMap::new(),
            preload_modules: Vec::new(),
            frontend_assets: HashMap::new(),
            icon_bytes: None,
            hot_reload,
        })
    }
}

/// Loads enabled TypeScript/JS plugins declared in `prism.config.json` relative to `app_dir`.
pub fn load_configured_plugins(
    js: &JsEngine,
    app_dir: &std::path::Path,
    plugins: &[PluginDeclaration],
) {
    for decl in plugins {
        if !decl.enabled {
            continue;
        }
        if let Some(rel_path) = &decl.path {
            let plugin_path = app_dir.join(rel_path);
            match load_entry_script(&plugin_path) {
                Ok(src) => {
                    if let Err(err) = js.eval_module(&plugin_path.display().to_string(), &src) {
                        eprintln!("[Prism] Plugin '{}' error: {err}", decl.name);
                    }
                }
                Err(err) => eprintln!("[Prism] Failed to load plugin '{}': {err}", decl.name),
            }
        }
    }
}

struct ManagedWindow {
    key: String,
    is_main: bool,
    root_id: Option<ElementId>,
    window: Arc<Window>,
    renderer: Option<GpuRenderer>,
    _webview: Option<WebViewHandle>,
    pending_resize: Option<(u32, u32)>,
    resize_deadline: Option<Instant>,
    cursor_logical: (f32, f32),
    paint_items: Vec<PaintItem>,
    _menu: Option<Menu>,
}

struct PrismApp {
    app_config: PrismAppConfig,
    windows: HashMap<WindowId, ManagedWindow>,
    js: JsEngine,
    state: Arc<Mutex<SharedState>>,
    modifiers: ModifiersState,
    tray: TrayManager,
    hotkeys: GlobalHotkeyManager,
    ready_emitted: bool,
    quit_emitted: bool,
}

impl PrismApp {
    fn new(app_config: PrismAppConfig, waker: WakeCallback) -> Result<Self, String> {
        let initial_state = SharedState {
            app_name: app_config.config.name.clone(),
            app_version: app_config.config.version.clone(),
            permissions: app_config.config.permissions.clone(),
            ..SharedState::default()
        };
        initial_state.async_queue.lock().unwrap().set_waker(waker);
        let state = Arc::new(Mutex::new(initial_state));

        let base_dir = app_config
            .entry_path
            .as_ref()
            .and_then(|p| p.parent().map(PathBuf::from));
        let mut virtual_modules = app_config.virtual_modules.clone();
        for (name, source) in frontend_modules(
            &app_config.config.frontend.adapters,
            app_config.config.frontend.enabled,
        ) {
            virtual_modules.entry(name).or_insert(source);
        }
        let js =
            JsEngine::with_virtual_modules(Arc::clone(&state), base_dir.clone(), virtual_modules)?;

        for vplug in &app_config.preload_modules {
            if let Some(code) = app_config.virtual_modules.get(vplug)
                && let Err(err) = js.eval_module(vplug, code)
            {
                eprintln!("[Prism] Embedded plugin '{vplug}' error: {err}");
            }
        }

        let plugin_root = app_config.app_dir.clone().or_else(|| base_dir.clone());
        if let Some(root) = &plugin_root {
            load_configured_plugins(&js, root, &app_config.config.plugins);
        }

        let eval_res = if app_config.config.frontend.mode == FrontendMode::Webview {
            Ok(())
        } else if let Some(path) = &app_config.entry_path {
            js.eval_module(&path.display().to_string(), &app_config.entry_script)
        } else if let Some(vmod) = &app_config.entry_module {
            js.eval_module(vmod, &app_config.entry_script)
        } else {
            js.eval_script(&app_config.entry_script)
        };
        if let Err(err) = eval_res {
            let label = app_config
                .entry_path
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| app_config.config.entry.clone());
            eprintln!("[Prism] Startup error: {err}");
            // Keep a packaged GUI alive long enough to show a useful native-rendered
            // error screen. In dev mode this also preserves hot reload recovery.
            show_error_overlay(&mut state.lock().unwrap().tree, &label, &err);
        }

        // Forward any deep-link URL passed on the CLI (e.g. `myapp://open/123`)
        for arg in std::env::args().skip(1) {
            if arg.contains("://") && !arg.starts_with("http://") && !arg.starts_with("https://") {
                js.dispatch_deep_link(&arg);
            }
        }

        Ok(Self {
            app_config,
            windows: HashMap::new(),
            js,
            state,
            modifiers: ModifiersState::empty(),
            tray: TrayManager::default(),
            hotkeys: GlobalHotkeyManager::default(),
            ready_emitted: false,
            quit_emitted: false,
        })
    }

    fn asset_base_dir(&self) -> Option<PathBuf> {
        self.app_config
            .entry_path
            .as_ref()
            .and_then(|p| p.parent().map(PathBuf::from))
    }

    fn dispatch_runtime_event<T: serde::Serialize>(&self, name: &str, payload: &T) {
        self.js.dispatch_event(name, payload);
        let event_name = serde_json::to_string(name).unwrap_or_else(|_| "\"\"".to_string());
        let event_payload = serde_json::to_string(payload).unwrap_or_else(|_| "null".to_string());
        #[cfg(feature = "webview")]
        let script = format!("globalThis.prism?.events?.emit({event_name}, {event_payload});");
        #[cfg(not(feature = "webview"))]
        let _ = (&event_name, &event_payload);
        #[cfg(feature = "webview")]
        for window in self.windows.values() {
            #[cfg(feature = "webview")]
            if let Some(webview) = &window._webview
                && let Err(error) = webview.evaluate_script(&script)
            {
                eprintln!("[Prism] lifecycle event dispatch failed: {error}");
            }
        }
    }

    fn dispatch_quit(&mut self) {
        if !self.quit_emitted {
            self.quit_emitted = true;
            self.dispatch_runtime_event("app-quit", &serde_json::json!({}));
        }
    }

    #[cfg(feature = "webview")]
    fn webview_url(&self) -> Result<String, String> {
        let frontend = &self.app_config.config.frontend;
        if self.app_config.hot_reload
            && let Some(url) = &frontend.dev_url
        {
            return Ok(url.clone());
        }
        let root = self
            .app_config
            .app_dir
            .as_ref()
            .ok_or("WebView production mode requires an app directory")?;
        let index = root.join(&frontend.build_dir).join("index.html");
        if !index.is_file() {
            return Err(format!(
                "WebView frontend entry not found: {} (run your frontend build first)",
                index.display()
            ));
        }
        let path = index.to_string_lossy().replace('\\', "/");
        Ok(if path.starts_with('/') {
            format!("file://{path}")
        } else {
            format!("file:///{path}")
        })
    }

    #[cfg(feature = "webview")]
    fn create_webview(&self, window: &Window) -> Option<WebViewHandle> {
            let frontend = &self.app_config.config.frontend;
            let packaged_frontend_root = if !self.app_config.hot_reload
                && self.app_config.frontend_assets.is_empty()
            {
                self.app_config
                    .app_dir
                    .as_ref()
                    .map(|dir| dir.join(&frontend.build_dir))
            } else {
                None
            };
            let url = self
                .embedded_frontend_url()
                .or_else(|| packaged_frontend_root.as_ref().map(|_| "prism://frontend/index.html".to_string()))
                .or_else(|| self.webview_url().ok())
                .unwrap_or_else(|| "about:blank".to_string());
            let mut builder = WebViewBuilder::new();
            let disable_context_menu =
                r#"document.addEventListener('contextmenu', (event) => event.preventDefault());"#;
            builder = builder.with_initialization_script(disable_context_menu);
            let storage = webview_storage_snapshot(&self.state);
            let storage_script = format!(
                r#"(() => {{
                    const values = {storage};
                    globalThis.__PRISM_STORAGE = values;
                    globalThis.prism = globalThis.prism || {{}};
                    globalThis.prism.storage = {{
                      get: (key) => Object.prototype.hasOwnProperty.call(values, key) ? values[key] : null,
                      set: (key, value) => {{ values[key] = String(value); window.ipc.postMessage(JSON.stringify({{ op: 'set', key, value: String(value) }})); }},
                      remove: (key) => {{ delete values[key]; window.ipc.postMessage(JSON.stringify({{ op: 'remove', key }})); }},
                      clear: () => {{ for (const key of Object.keys(values)) delete values[key]; window.ipc.postMessage(JSON.stringify({{ op: 'clear' }})); }},
                      keys: () => Object.keys(values),
                    }};
                    const eventHandlers = new Map();
                    globalThis.prism.events = {{
                      on(name, handler) {{
                        if (typeof handler !== 'function') return () => {{}};
                        const key = String(name);
                        let handlers = eventHandlers.get(key);
                        if (!handlers) {{ handlers = new Set(); eventHandlers.set(key, handlers); }}
                        handlers.add(handler);
                        return () => {{ handlers.delete(handler); }};
                      }},
                      off(name, handler) {{ eventHandlers.get(String(name))?.delete(handler); }},
                      emit(name, payload = null) {{
                        for (const handler of eventHandlers.get(String(name)) || []) handler(payload);
                      }},
                    }};
                }})();"#
            );
            builder = builder
                .with_initialization_script(&storage_script)
                .with_ipc_handler({
                    let state = Arc::clone(&self.state);
                    move |request| apply_webview_storage_message(&state, request.body())
                });
            if !self.app_config.frontend_assets.is_empty() {
                let assets = self.app_config.frontend_assets.clone();
                builder = builder.with_custom_protocol("prism".to_string(), move |_id, request| {
                    let key = request.uri().path().trim_start_matches('/');
                    let Some(bytes) = assets.get(key) else {
                        return Response::builder()
                            .status(404)
                            .body(Cow::Owned(b"Not found".to_vec()))
                            .unwrap();
                    };
                    Response::builder()
                        .header("Content-Type", frontend_content_type(key))
                        .body(Cow::Owned(bytes.clone()))
                        .unwrap()
                });
            } else if let Some(frontend_root) = packaged_frontend_root {
                builder = builder.with_custom_protocol("prism".to_string(), move |_id, request| {
                    let key = request.uri().path().trim_start_matches('/');
                    if key.is_empty() || key.contains("..") {
                        return Response::builder()
                            .status(400)
                            .body(Cow::Owned(b"Invalid frontend path".to_vec()))
                            .unwrap();
                    }
                    let path = frontend_root.join(key);
                    let Ok(bytes) = std::fs::read(&path) else {
                        return Response::builder()
                            .status(404)
                            .body(Cow::Owned(b"Not found".to_vec()))
                            .unwrap();
                    };
                    Response::builder()
                        .header("Content-Type", frontend_content_type(key))
                        .body(Cow::Owned(bytes))
                        .unwrap()
                });
            }
            let built = builder
                .with_url(&url)
                .with_devtools(frontend.devtools)
                .build(window)
                .map_err(|err| format!("Failed to create WebView: {err}"));
            match built {
                Ok(view) => Some(view),
                Err(err) => {
                    eprintln!("[Prism] {err}");
                    None
                }
            }
    }

    #[cfg(not(feature = "webview"))]
    fn create_webview(&self, _window: &Window) -> Option<WebViewHandle> {
        eprintln!("[Prism] This runtime was built without WebView support. Rebuild with: cargo build --release -p prism-cli --features webview");
        None
    }

    #[cfg(feature = "webview")]
    fn embedded_frontend_url(&self) -> Option<String> {
        self.app_config
            .frontend_assets
            .contains_key("index.html")
            .then(|| "prism://frontend/index.html".to_string())
    }

    fn window_icon(&self) -> Icon {
        let bytes = self.app_config.icon_bytes.clone().or_else(|| {
            self.app_config
                .config
                .icon
                .as_ref()
                .and_then(|path| self.app_config.app_dir.as_ref().map(|dir| dir.join(path)))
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

    fn request_redraw_all(&self) {
        for mw in self.windows.values() {
            mw.window.request_redraw();
        }
    }

    fn reload_script(&mut self) {
        let Some(path) = &self.app_config.entry_path else {
            return;
        };
        let source = match load_entry_script(path) {
            Ok(s) => s,
            Err(err) => {
                eprintln!("[Prism] Transpile/load error: {err}");
                show_error_overlay(
                    &mut self.state.lock().unwrap().tree,
                    &path.display().to_string(),
                    &err,
                );
                self.request_redraw_all();
                return;
            }
        };

        let base_dir = path.parent().map(PathBuf::from);
        let plugin_root = self.app_config.app_dir.clone().or_else(|| base_dir.clone());
        let (app_name, app_version, permissions, waker) = {
            let guard = self.state.lock().unwrap();
            let app_name = guard.app_name.clone();
            let app_version = guard.app_version.clone();
            let permissions = guard.permissions.clone();
            let waker = guard.async_queue.lock().unwrap().waker();
            (app_name, app_version, permissions, waker)
        };
        let staged_state = Arc::new(Mutex::new(SharedState {
            app_name,
            app_version,
            permissions,
            ..SharedState::default()
        }));
        if let Some(waker) = waker {
            staged_state
                .lock()
                .unwrap()
                .async_queue
                .lock()
                .unwrap()
                .set_waker(waker);
        }

        println!("[Prism] Hot-reloading {}...", path.display());
        match JsEngine::with_base_dir(Arc::clone(&staged_state), base_dir) {
            Ok(new_js) => {
                if let Some(root) = &plugin_root {
                    load_configured_plugins(&new_js, root, &self.app_config.config.plugins);
                }
                if let Err(err) = new_js.eval_module(&path.display().to_string(), &source) {
                    eprintln!("[Prism] Reload rejected; keeping previous app: {err}");
                    return;
                }
                let old_state = std::mem::replace(&mut self.state, staged_state);
                {
                    let guard = old_state.lock().unwrap();
                    guard.fs_watchers.lock().unwrap().clear();
                    let mut queue = guard.async_queue.lock().unwrap();
                    queue.clear();
                    queue.clear_waker();
                }
                self.js = new_js;
                self.request_redraw_all();
            }
            Err(err) => eprintln!("[Prism] Reload rejected; keeping previous app: {err}"),
        }
    }

    fn sync_window_actions(&mut self, event_loop: &ActiveEventLoop) {
        let (actions, tray_actions, hotkey_actions, pending_fonts, should_quit, to_spawn, to_close) = {
            let mut guard = self.state.lock().unwrap();
            (
                std::mem::take(&mut guard.pending_window_actions),
                std::mem::take(&mut guard.pending_tray_actions),
                std::mem::take(&mut guard.pending_global_shortcuts),
                std::mem::take(&mut guard.pending_fonts),
                guard.should_quit,
                std::mem::take(&mut guard.pending_windows),
                std::mem::take(&mut guard.pending_close_windows),
            )
        };

        if !pending_fonts.is_empty() {
            let base = self.asset_base_dir();
            let mut updated_families = None;
            for mw in self.windows.values_mut() {
                if let Some(renderer) = &mut mw.renderer {
                    for font_rel in &pending_fonts {
                        let candidate = std::path::Path::new(font_rel);
                        let resolved = if candidate.is_absolute() || base.is_none() {
                            candidate.to_path_buf()
                        } else {
                            base.as_ref().unwrap().join(candidate)
                        };
                        renderer.load_font_file(&resolved);
                    }
                    if updated_families.is_none() {
                        updated_families = Some(renderer.font_families());
                    }
                }
            }
            if let Some(fams) = updated_families {
                let mut g = self.state.lock().unwrap();
                g.loaded_font_families = fams;
                g.tree.mark_dirty();
            }
        }

        for act in tray_actions {
            match act {
                TrayAction::Create { tooltip, items } => self.tray.create(&tooltip, &items),
                TrayAction::SetTooltip(t) => self.tray.set_tooltip(&t),
                TrayAction::Destroy => self.tray.destroy(),
            }
        }

        for act in hotkey_actions {
            match act {
                GlobalShortcutAction::Register(combo) => self.hotkeys.register(&combo),
                GlobalShortcutAction::UnregisterAll => self.hotkeys.unregister_all(),
            }
        }

        if let Some(main_win) = self.windows.values().find(|w| w.is_main) {
            for act in actions {
                match act {
                    WindowAction::SetTitle(t) => main_win.window.set_title(&t),
                    WindowAction::Minimize => main_win.window.set_minimized(true),
                    WindowAction::Maximize => main_win.window.set_maximized(true),
                    WindowAction::Unmaximize => main_win.window.set_maximized(false),
                    WindowAction::SetFullscreen(on) => {
                        main_win.window.set_fullscreen(if on {
                            Some(Fullscreen::Borderless(None))
                        } else {
                            None
                        });
                    }
                    WindowAction::SetAlwaysOnTop(on) => {
                        main_win.window.set_window_level(if on {
                            winit::window::WindowLevel::AlwaysOnTop
                        } else {
                            winit::window::WindowLevel::Normal
                        });
                    }
                    WindowAction::SetDecorations(on) => main_win.window.set_decorations(on),
                    WindowAction::SetResizable(on) => main_win.window.set_resizable(on),
                    WindowAction::SetSize(w, h) => {
                        let _ = main_win.window.request_inner_size(LogicalSize::new(w, h));
                    }
                    WindowAction::SetPosition(x, y) => {
                        main_win
                            .window
                            .set_outer_position(LogicalPosition::new(x, y));
                    }
                    WindowAction::Center => {
                        if let Some(mon) = main_win
                            .window
                            .current_monitor()
                            .or_else(|| main_win.window.primary_monitor())
                        {
                            let m_pos = mon.position();
                            let m_size = mon.size();
                            let w_size = main_win.window.outer_size();
                            let cx = m_pos.x + (m_size.width as i32 - w_size.width as i32) / 2;
                            let cy = m_pos.y + (m_size.height as i32 - w_size.height as i32) / 2;
                            main_win
                                .window
                                .set_outer_position(winit::dpi::PhysicalPosition::new(cx, cy));
                        }
                    }
                    WindowAction::Show => main_win.window.set_visible(true),
                    WindowAction::Hide => main_win.window.set_visible(false),
                    WindowAction::Focus => main_win.window.focus_window(),
                    WindowAction::PopupContextMenu(items) => {
                        show_context_menu(&main_win.window, &items);
                    }
                }
            }
        }

        for close_key in to_close {
            self.windows.retain(|_, mw| mw.key != close_key);
        }

        let asset_base = self.asset_base_dir();
        for req in to_spawn {
            let attrs = Window::default_attributes()
                .with_title(&req.title)
                .with_window_icon(Some(self.window_icon()))
                .with_inner_size(LogicalSize::new(req.width, req.height));
            if let Ok(win) = event_loop.create_window(attrs) {
                let win = Arc::new(win);
                let wid = win.id();
                let renderer = GpuRenderer::new(Arc::clone(&win), asset_base.clone());
                win.request_redraw();
                self.windows.insert(
                    wid,
                    ManagedWindow {
                        key: req.id,
                        is_main: false,
                        root_id: Some(req.root_id),
                        window: win,
                        renderer: Some(renderer),
                        _webview: None,
                        pending_resize: None,
                        resize_deadline: None,
                        cursor_logical: (0.0, 0.0),
                        paint_items: Vec::new(),
                        _menu: None,
                    },
                );
            }
        }

        if should_quit || self.windows.is_empty() {
            event_loop.exit();
        }
    }

    fn pump_async_events(&mut self, event_loop: &ActiveEventLoop) {
        let (
            due_timers,
            http_results,
            process_results,
            process_stream_events,
            fs_events,
            ws_events,
            notification_events,
        ) = {
            let guard = self.state.lock().unwrap();
            let mut q = guard.async_queue.lock().unwrap();
            (
                q.take_due_timers(),
                q.take_http_results(),
                q.take_process_results(),
                q.take_process_stream_events(),
                q.take_fs_events(),
                q.take_ws_events(),
                q.take_notification_events(),
            )
        };

        let mut ran_any = false;
        for timer_id in due_timers {
            self.js.dispatch_timer(timer_id);
            ran_any = true;
        }
        for res in http_results {
            self.js.dispatch_http_result(&res);
            ran_any = true;
        }
        for res in process_results {
            self.js.dispatch_process_result(&res);
            ran_any = true;
        }
        for ev in process_stream_events {
            self.js.dispatch_process_stream(&ev);
            ran_any = true;
        }
        for ev in fs_events {
            self.js.dispatch_fs_watch(ev.id, &ev.path);
            ran_any = true;
        }
        for ev in ws_events {
            self.js.dispatch_ws_event(&ev);
            ran_any = true;
        }
        for ev in notification_events {
            self.dispatch_runtime_event(
                "notification-click",
                &serde_json::json!({
                    "title": ev.title,
                    "body": ev.body,
                    "action": ev.action,
                }),
            );
            for managed in self.windows.values() {
                if managed.is_main {
                    managed.window.set_visible(true);
                    managed.window.set_minimized(false);
                    managed.window.focus_window();
                    break;
                }
            }
            self.dispatch_runtime_event("app-activate", &serde_json::json!({}));
            ran_any = true;
        }

        if ran_any {
            self.js.run_pending_jobs();
            self.sync_window_actions(event_loop);
            self.request_redraw_all();
        }

        let next_due = self
            .state
            .lock()
            .unwrap()
            .async_queue
            .lock()
            .unwrap()
            .next_due();
        match next_due {
            Some(due) => event_loop.set_control_flow(ControlFlow::WaitUntil(due)),
            None => event_loop.set_control_flow(ControlFlow::Wait),
        }
    }

    fn poll_menu_events(&mut self, event_loop: &ActiveEventLoop) {
        while let Ok(event) = MenuEvent::receiver().try_recv() {
            self.js.dispatch_menu(event.id.as_ref());
            self.sync_window_actions(event_loop);
            self.request_redraw_all();
        }
        for combo in self.hotkeys.poll_triggered() {
            self.js.dispatch_global_shortcut(&combo);
            self.sync_window_actions(event_loop);
            self.request_redraw_all();
        }
    }
}

impl ApplicationHandler<PrismEvent> for PrismApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.dispatch_runtime_event("app-resume", &serde_json::json!({}));
        if !self.windows.is_empty() {
            return;
        }

        let wcfg = &self.app_config.config.window;
        let attrs = Window::default_attributes()
            .with_title(&wcfg.title)
            .with_window_icon(Some(self.window_icon()))
            .with_inner_size(LogicalSize::new(wcfg.width, wcfg.height));

        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .expect("Failed to create native window"),
        );
        let wid = window.id();
        let is_webview = self.app_config.config.frontend.mode == FrontendMode::Webview;
        let menu = if is_webview {
            None
        } else {
            build_native_menu(&window, &self.app_config.config.menu)
        };
        let (renderer, webview) = if is_webview {
            (None, self.create_webview(&window))
        } else {
            window.request_redraw();
            (
                Some(GpuRenderer::new(Arc::clone(&window), self.asset_base_dir())),
                None,
            )
        };

        self.windows.insert(
            wid,
            ManagedWindow {
                key: "main".to_string(),
                is_main: true,
                root_id: None,
                window: Arc::clone(&window),
                renderer,
                _webview: webview,
                pending_resize: None,
                resize_deadline: None,
                cursor_logical: (0.0, 0.0),
                paint_items: Vec::new(),
                _menu: menu,
            },
        );

        // Populate connected monitor metadata & loaded font families into SharedState
        {
            let primary_pos = window.primary_monitor().map(|m| m.position());
            let displays: Vec<DisplayInfo> = window
                .available_monitors()
                .map(|m| {
                    let pos = m.position();
                    let size = m.size();
                    DisplayInfo {
                        name: m.name().unwrap_or_else(|| "Display".to_string()),
                        width: size.width,
                        height: size.height,
                        scale_factor: m.scale_factor(),
                        x: pos.x,
                        y: pos.y,
                        is_primary: primary_pos == Some(pos),
                    }
                })
                .collect();
            let families = self
                .windows
                .get(&wid)
                .and_then(|mw| mw.renderer.as_ref())
                .map(|r| r.font_families())
                .unwrap_or_default();
            let mut g = self.state.lock().unwrap();
            g.displays = displays;
            g.loaded_font_families = families;
        }

        self.sync_window_actions(event_loop);
        if !self.ready_emitted {
            self.ready_emitted = true;
            self.dispatch_runtime_event("app-ready", &serde_json::json!({}));
            if let Ok(marker) = std::env::var("PRISM_UPDATE_HEALTH_MARKER") {
                let _ = std::fs::remove_file(marker);
            }
        }
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        self.dispatch_runtime_event("app-suspend", &serde_json::json!({}));
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: PrismEvent) {
        match event {
            PrismEvent::ReloadScript => self.reload_script(),
            PrismEvent::WakeAsync => {
                self.sync_window_actions(event_loop);
                self.pump_async_events(event_loop);
            }
            PrismEvent::SecondInstance(args) => {
                self.dispatch_runtime_event("second-instance", &args);
                if let Some(window) = self.windows.values().find(|window| window.is_main) {
                    window.window.focus_window();
                    window.window.request_redraw();
                }
            }
            PrismEvent::NetworkStatus(online) => {
                self.dispatch_runtime_event(
                    "network-status",
                    &serde_json::json!({ "online": online }),
                );
            }
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.poll_menu_events(event_loop);
        self.pump_async_events(event_loop);

        let now = Instant::now();
        let mut next_resize: Option<Instant> = None;
        for window in self.windows.values_mut() {
            let Some(deadline) = window.resize_deadline else {
                continue;
            };
            if deadline <= now {
                // Wait for the resize burst to settle before painting. This prevents a
                // maximize/restore operation from presenting a sequence of intermediate
                // surfaces while the compositor is still changing the window size.
                window.resize_deadline = None;
                window.window.request_redraw();
            } else {
                next_resize = Some(next_resize.map_or(deadline, |next| next.min(deadline)));
            }
        }
        if let Some(deadline) = next_resize {
            event_loop.set_control_flow(ControlFlow::WaitUntil(deadline));
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        self.poll_menu_events(event_loop);

        match event {
            WindowEvent::CloseRequested => {
                let is_main = self
                    .windows
                    .get(&window_id)
                    .map(|w| w.is_main)
                    .unwrap_or(true);
                self.windows.remove(&window_id);
                if is_main || self.windows.is_empty() {
                    self.dispatch_runtime_event(
                        "window-close-requested",
                        &serde_json::json!({ "isMain": is_main }),
                    );
                    self.dispatch_quit();
                    event_loop.exit();
                }
            }
            WindowEvent::Resized(new_size) => {
                let mut resized_logical = None;
                if let Some(mw) = self.windows.get_mut(&window_id) {
                    mw.pending_resize = Some((new_size.width, new_size.height));
                    mw.resize_deadline = Some(Instant::now() + Duration::from_millis(50));
                    if mw.is_main {
                        let scale = mw.window.scale_factor() as f32;
                        resized_logical = Some((
                            new_size.width as f32 / scale,
                            new_size.height as f32 / scale,
                        ));
                    }
                }
                self.state.lock().unwrap().tree.mark_dirty();
                if let Some((lw, lh)) = resized_logical {
                    self.js.dispatch_resize(lw, lh);
                }
            }
            WindowEvent::ThemeChanged(theme) => {
                let name = match theme {
                    Theme::Light => "light",
                    Theme::Dark => "dark",
                };
                self.state.lock().unwrap().theme = name.to_string();
                self.js.dispatch_theme_change(name);
                self.request_redraw_all();
            }
            WindowEvent::Focused(focused) => {
                let is_main = self
                    .windows
                    .get(&window_id)
                    .map(|window| window.is_main)
                    .unwrap_or(false);
                self.dispatch_runtime_event(
                    if focused {
                        "window-focus"
                    } else {
                        "window-blur"
                    },
                    &serde_json::json!({ "isMain": is_main }),
                );
                if focused {
                    self.dispatch_runtime_event("app-activate", &serde_json::json!({}));
                }
            }
            WindowEvent::Moved(position) => {
                self.dispatch_runtime_event(
                    "display-changed",
                    &serde_json::json!({ "x": position.x, "y": position.y }),
                );
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                self.dispatch_runtime_event(
                    "display-changed",
                    &serde_json::json!({ "scaleFactor": scale_factor }),
                );
            }
            WindowEvent::CursorMoved { position, .. } => {
                let Some(mw) = self.windows.get_mut(&window_id) else {
                    return;
                };
                let scale = mw.window.scale_factor() as f32;
                let lx = position.x as f32 / scale;
                let ly = position.y as f32 / scale;
                mw.cursor_logical = (lx, ly);

                if mw.is_main {
                    if input::handle_cursor_moved(&mw.window, &self.state, &self.js, lx, ly) {
                        mw.window.request_redraw();
                    }
                } else {
                    let hit = prism_core::UiTree::hit_test_clickable_in(&mw.paint_items, lx, ly);
                    if self.state.lock().unwrap().tree.set_hovered(hit) {
                        mw.window.request_redraw();
                    }
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => {
                self.state.lock().unwrap().tree.set_active_slider(None);
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                let Some(mw) = self.windows.get(&window_id) else {
                    return;
                };
                let (lx, ly) = mw.cursor_logical;
                if mw.is_main {
                    input::handle_mouse_left_pressed(&self.state, &self.js, lx, ly);
                } else if let Some(hit) =
                    prism_core::UiTree::hit_test_clickable_in(&mw.paint_items, lx, ly)
                {
                    self.js.dispatch_click(hit);
                }
                self.sync_window_actions(event_loop);
                self.request_redraw_all();
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Right,
                ..
            } => {
                let Some(mw) = self.windows.get(&window_id) else {
                    return;
                };
                let (lx, ly) = mw.cursor_logical;
                if mw.is_main {
                    input::handle_mouse_right_pressed(&self.state, &self.js, lx, ly);
                } else {
                    for hit in prism_core::UiTree::hit_test_stack_in(&mw.paint_items, lx, ly) {
                        if self.js.dispatch_context_menu(hit, lx, ly) {
                            break;
                        }
                    }
                }
                self.sync_window_actions(event_loop);
                self.request_redraw_all();
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let Some(mw) = self.windows.get(&window_id) else {
                    return;
                };
                let (lx, ly) = mw.cursor_logical;
                if input::handle_mouse_wheel(&self.state, lx, ly, delta) {
                    mw.window.request_redraw();
                }
            }
            WindowEvent::ModifiersChanged(new_mods) => {
                self.modifiers = new_mods.state();
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if input::handle_keyboard(&self.state, &self.js, &event, self.modifiers) {
                    self.sync_window_actions(event_loop);
                    self.request_redraw_all();
                }
            }
            WindowEvent::DroppedFile(path) => {
                self.js.dispatch_file_drop(&path.display().to_string());
                self.sync_window_actions(event_loop);
                self.request_redraw_all();
            }
            WindowEvent::RedrawRequested => {
                let Some(mw) = self.windows.get_mut(&window_id) else {
                    return;
                };
                let scale = mw.window.scale_factor() as f32;
                let phys = mw.window.inner_size();
                if let Some((width, height)) = mw.pending_resize.take()
                    && let Some(renderer) = &mut mw.renderer
                {
                    renderer.resize(width, height);
                }
                let logical_w = (phys.width as f32 / scale).max(1.0);
                let logical_h = (phys.height as f32 / scale).max(1.0);

                let (items, keep_animating) = {
                    let mut guard = self.state.lock().unwrap();
                    let animating = guard.tree.tick_animations();
                    let rendered = match mw.root_id {
                        Some(rid) => guard.tree.compute_layout_for(rid, logical_w, logical_h),
                        None => {
                            if guard.tree.is_dirty() {
                                guard.tree.compute_layout(logical_w, logical_h);
                            }
                            guard.tree.paint_items().to_vec()
                        }
                    };
                    (rendered, animating)
                };

                mw.paint_items = items;
                if let Some(renderer) = &mut mw.renderer {
                    renderer.render(&mw.paint_items, scale);
                }
                if keep_animating {
                    mw.window.request_redraw();
                }
            }
            _ => {}
        }
    }
}

#[cfg(feature = "webview")]
fn frontend_content_type(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or_default() {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "woff" | "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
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

pub fn run(app_config: PrismAppConfig) -> Result<(), String> {
    let event_loop = EventLoop::<PrismEvent>::with_user_event()
        .build()
        .map_err(|e| format!("EventLoop error: {e}"))?;
    event_loop.set_control_flow(ControlFlow::Wait);

    let proxy = event_loop.create_proxy();
    if app_config.config.single_instance {
        let app_dir = app_config
            .app_dir
            .clone()
            .or_else(|| std::env::current_exe().ok())
            .unwrap_or_else(|| PathBuf::from("."));
        let args = std::env::args().skip(1).collect();
        if !crate::instance::acquire(&app_config.config.name, &app_dir, args, proxy.clone())? {
            return Ok(());
        }
    }
    if app_config.hot_reload
        && let Some(path) = app_config.entry_path.clone()
    {
        spawn_hot_reload_watcher(path, proxy.clone());
    }
    spawn_network_watcher(proxy.clone());

    let waker: WakeCallback = Arc::new(move || {
        let _ = proxy.send_event(PrismEvent::WakeAsync);
    });

    let mut app = PrismApp::new(app_config, waker)?;
    event_loop
        .run_app(&mut app)
        .map_err(|e| format!("App loop error: {e}"))?;
    Ok(())
}
