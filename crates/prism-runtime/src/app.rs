#![allow(clippy::arc_with_non_send_sync)]

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use prism_core::{FrontendMode, PluginDeclaration, PrismConfig};
use prism_js::{DisplayInfo, JsEngine, SharedState, WakeCallback};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::window::{Theme, Window, WindowId};

use crate::app_actions::ManagedWindow;
use crate::error_overlay::show_error_overlay;
use crate::hotkeys::GlobalHotkeyManager;
use crate::input;
use crate::renderer::GpuRenderer;
use crate::transpile::load_entry_script;
use crate::tray::TrayManager;
use crate::watcher::{PrismEvent, spawn_hot_reload_watcher, spawn_network_watcher};
use crate::webview::{create_webview, dispatch_event as dispatch_webview_event};
use crate::window_ops::load_window_icon;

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

pub(crate) struct PrismApp {
    pub(crate) app_config: PrismAppConfig,
    pub(crate) windows: HashMap<WindowId, ManagedWindow>,
    pub(crate) js: JsEngine,
    pub(crate) state: Arc<Mutex<SharedState>>,
    modifiers: ModifiersState,
    pub(crate) tray: TrayManager,
    pub(crate) hotkeys: GlobalHotkeyManager,
    ready_emitted: bool,
    quit_emitted: bool,
}

impl PrismApp {
    fn new(app_config: PrismAppConfig, waker: WakeCallback) -> Result<Self, String> {
        let initial_state = SharedState {
            app_id: app_config.config.app_id.clone(),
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
        let virtual_modules = app_config.virtual_modules.clone();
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

        Self::configure_auto_updater(&js, &app_config.config.updater);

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

    pub(crate) fn asset_base_dir(&self) -> Option<PathBuf> {
        self.app_config
            .entry_path
            .as_ref()
            .and_then(|p| p.parent().map(PathBuf::from))
    }

    pub(crate) fn dispatch_runtime_event<T: serde::Serialize>(&self, name: &str, payload: &T) {
        self.js.dispatch_event(name, payload);
        let event_name = serde_json::to_string(name).unwrap_or_else(|_| "\"\"".to_string());
        let event_payload = serde_json::to_string(payload).unwrap_or_else(|_| "null".to_string());
        let script = format!("globalThis.prism?.events?.emit({event_name}, {event_payload});");
        for window in self.windows.values() {
            if let Some(webview) = &window._webview {
                dispatch_webview_event(webview, &script);
            }
        }
    }

    fn dispatch_quit(&mut self) {
        if !self.quit_emitted {
            self.quit_emitted = true;
            self.dispatch_runtime_event("app-quit", &serde_json::json!({}));
        }
    }

    pub(crate) fn request_redraw_all(&self) {
        for mw in self.windows.values() {
            mw.window.request_redraw();
        }
    }

    fn trim_memory_deep_sleep(&mut self) {
        self.js.run_gc();
        for mw in self.windows.values_mut() {
            if let Some(renderer) = &mut mw.renderer {
                renderer.trim_memory();
            }
        }
        #[cfg(target_os = "windows")]
        {
            unsafe extern "system" {
                fn GetCurrentProcess() -> isize;
                fn SetProcessWorkingSetSizeEx(
                    h_process: isize,
                    dw_min: usize,
                    dw_max: usize,
                    flags: u32,
                ) -> i32;
            }
            unsafe {
                let _ = SetProcessWorkingSetSizeEx(GetCurrentProcess(), usize::MAX, usize::MAX, 0);
            }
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
        let min_w = wcfg.min_width.min(wcfg.width).max(1.0);
        let min_h = wcfg.min_height.min(wcfg.height).max(1.0);
        let attrs = Window::default_attributes()
            .with_title(&wcfg.title)
            .with_window_icon(Some(load_window_icon(&self.app_config)))
            .with_inner_size(LogicalSize::new(wcfg.width, wcfg.height))
            .with_min_inner_size(LogicalSize::new(min_w, min_h));

        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .expect("Failed to create native window"),
        );
        let wid = window.id();
        let is_webview = self.app_config.config.frontend.mode == FrontendMode::Webview;
        let (renderer, webview) = if is_webview {
            (None, create_webview(&self.app_config, &self.state, &window))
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
                _menu: None,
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
        self.trim_memory_deep_sleep();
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
                let is_main = if let Some(mw) = self.windows.get(&window_id) {
                    // Hide before dropping the GPU surface / WebView so Windows never flashes an empty frame.
                    mw.window.set_visible(false);
                    mw.is_main
                } else {
                    true
                };
                if is_main || self.windows.len() <= 1 {
                    self.dispatch_runtime_event(
                        "window-close-requested",
                        &serde_json::json!({ "isMain": is_main }),
                    );
                    self.dispatch_quit();
                    self.windows.remove(&window_id);
                    event_loop.exit();
                } else {
                    self.windows.remove(&window_id);
                }
            }
            WindowEvent::Resized(new_size) => {
                if new_size.width == 0 || new_size.height == 0 {
                    self.trim_memory_deep_sleep();
                    return;
                }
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
                let mut guard = self.state.lock().unwrap();
                guard.tree.set_active_slider(None);
                guard.tree.set_active_text_drag(None);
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
                if self.app_config.hot_reload
                    && event.state == ElementState::Pressed
                    && matches!(event.logical_key, Key::Named(NamedKey::F12))
                {
                    let js_kb = self.js.memory_usage_bytes() / 1024;
                    let nodes = self.state.lock().unwrap().tree.paint_items().len();
                    let mut img_kb = 0usize;
                    let mut img_count = 0usize;
                    let mut text_cached = 0usize;
                    let mut enabled = false;
                    for mw in self.windows.values_mut() {
                        if let Some(renderer) = &mut mw.renderer {
                            renderer.inspector = !renderer.inspector;
                            enabled = renderer.inspector;
                            let (bytes, count, texts) = renderer.cache_stats();
                            img_kb += bytes / 1024;
                            img_count += count;
                            text_cached = texts;
                        }
                    }
                    if enabled {
                        println!(
                            "[Prism Inspector] nodes={nodes} | js_heap={js_kb} KB | img_cache={img_kb} KB ({img_count} textures) | text_cache={text_cached}"
                        );
                    }
                    self.request_redraw_all();
                    return;
                }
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

                let (updated_items, keep_animating) = {
                    let mut guard = self.state.lock().unwrap();
                    let animating = guard.tree.tick_animations();
                    let rendered = match mw.root_id {
                        Some(rid) => Some(guard.tree.compute_layout_for(rid, logical_w, logical_h)),
                        None => {
                            if guard.tree.is_dirty() {
                                guard.tree.compute_layout(logical_w, logical_h);
                                Some(guard.tree.paint_items().to_vec())
                            } else {
                                None
                            }
                        }
                    };
                    (rendered, animating)
                };

                if let Some(items) = updated_items {
                    mw.paint_items = items;
                }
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
