use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use muda::{Menu, MenuEvent};
use prism_core::{ElementId, PaintItem, PrismConfig};
use prism_js::{JsEngine, SharedState, WakeCallback};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::ModifiersState;
use winit::window::{Window, WindowId};

use crate::error_overlay::show_error_overlay;
use crate::input;
use crate::menu::build_native_menu;
use crate::renderer::GpuRenderer;
use crate::transpile::load_entry_script;
use crate::watcher::{spawn_hot_reload_watcher, PrismEvent};

pub struct PrismAppConfig {
    pub config: PrismConfig,
    pub entry_script: String,
    pub entry_path: Option<PathBuf>,
    pub hot_reload: bool,
}

impl PrismAppConfig {
    pub fn from_directory(dir: impl Into<PathBuf>, hot_reload: bool) -> Result<Self, String> {
        let dir = dir.into();
        let config_path = dir.join("prism.config.json");
        let config: PrismConfig = if config_path.exists() {
            let raw = std::fs::read_to_string(&config_path)
                .map_err(|e| format!("Failed to read {}: {e}", config_path.display()))?;
            serde_json::from_str(&raw)
                .map_err(|e| format!("Invalid {}: {e}", config_path.display()))?
        } else {
            PrismConfig::default()
        };

        let entry_path = dir.join(&config.entry);
        let entry_script = load_entry_script(&entry_path)?;

        Ok(Self {
            config,
            entry_script,
            entry_path: Some(entry_path),
            hot_reload,
        })
    }
}

struct ManagedWindow {
    key: String,
    is_main: bool,
    root_id: Option<ElementId>,
    window: Arc<Window>,
    renderer: GpuRenderer,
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
}

impl PrismApp {
    fn new(app_config: PrismAppConfig, waker: WakeCallback) -> Result<Self, String> {
        let mut initial_state = SharedState::default();
        initial_state.app_name = app_config.config.name.clone();
        initial_state.app_version = app_config.config.version.clone();
        initial_state.permissions = app_config.config.permissions.clone();
        initial_state.async_queue.lock().unwrap().set_waker(waker);
        let state = Arc::new(Mutex::new(initial_state));

        let js = JsEngine::new(Arc::clone(&state))?;

        // Load any config-declared JS plugins before running the app entry script
        if let Some(base_dir) = app_config.entry_path.as_ref().and_then(|p| p.parent()) {
            for decl in &app_config.config.plugins {
                if !decl.enabled {
                    continue;
                }
                if let Some(rel_path) = &decl.path {
                    let plugin_path = base_dir.join(rel_path);
                    match load_entry_script(&plugin_path) {
                        Ok(src) => {
                            if let Err(err) = js.eval_script(&src) {
                                eprintln!("[Prism] Plugin '{}' error: {err}", decl.name);
                            }
                        }
                        Err(err) => eprintln!("[Prism] Failed to load plugin '{}': {err}", decl.name),
                    }
                }
            }
        }

        if let Err(err) = js.eval_script(&app_config.entry_script) {
            if app_config.hot_reload {
                let label = app_config
                    .entry_path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "app.js".to_string());
                eprintln!("[Prism] Startup error: {err}");
                show_error_overlay(&mut state.lock().unwrap().tree, &label, &err);
            } else {
                return Err(err);
            }
        }

        Ok(Self {
            app_config,
            windows: HashMap::new(),
            js,
            state,
            modifiers: ModifiersState::empty(),
        })
    }

    fn asset_base_dir(&self) -> Option<PathBuf> {
        self.app_config
            .entry_path
            .as_ref()
            .and_then(|p| p.parent().map(PathBuf::from))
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

        println!("[Prism] Hot-reloading {}...", path.display());
        {
            let mut guard = self.state.lock().unwrap();
            guard.tree.reset();
            guard.async_queue.lock().unwrap().clear();
        }

        match JsEngine::new(Arc::clone(&self.state)) {
            Ok(new_js) => {
                if let Err(err) = new_js.eval_script(&source) {
                    eprintln!("[Prism] Reload error: {err}");
                    show_error_overlay(
                        &mut self.state.lock().unwrap().tree,
                        &path.display().to_string(),
                        &err,
                    );
                }
                self.js = new_js;
                self.request_redraw_all();
            }
            Err(err) => eprintln!("[Prism] Failed to recreate JS engine: {err}"),
        }
    }

    fn sync_window_actions(&mut self, event_loop: &ActiveEventLoop) {
        let (title, should_quit, to_spawn, to_close) = {
            let mut guard = self.state.lock().unwrap();
            (
                guard.pending_title.take(),
                guard.should_quit,
                std::mem::take(&mut guard.pending_windows),
                std::mem::take(&mut guard.pending_close_windows),
            )
        };

        if let Some(new_title) = title {
            if let Some(main_win) = self.windows.values().find(|w| w.is_main) {
                main_win.window.set_title(&new_title);
            }
        }

        for close_key in to_close {
            self.windows.retain(|_, mw| mw.key != close_key);
        }

        let asset_base = self.asset_base_dir();
        for req in to_spawn {
            let attrs = Window::default_attributes()
                .with_title(&req.title)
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
                        renderer,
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
        let (due_timers, http_results) = {
            let guard = self.state.lock().unwrap();
            let mut q = guard.async_queue.lock().unwrap();
            (q.take_due_timers(), q.take_http_results())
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
    }
}

impl ApplicationHandler<PrismEvent> for PrismApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if !self.windows.is_empty() {
            return;
        }

        let wcfg = &self.app_config.config.window;
        let attrs = Window::default_attributes()
            .with_title(&wcfg.title)
            .with_inner_size(LogicalSize::new(wcfg.width, wcfg.height));

        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .expect("Failed to create native window"),
        );
        let wid = window.id();
        let menu = build_native_menu(&window, &self.app_config.config.menu);
        let renderer = GpuRenderer::new(Arc::clone(&window), self.asset_base_dir());
        window.request_redraw();

        self.windows.insert(
            wid,
            ManagedWindow {
                key: "main".to_string(),
                is_main: true,
                root_id: None,
                window,
                renderer,
                cursor_logical: (0.0, 0.0),
                paint_items: Vec::new(),
                _menu: menu,
            },
        );

        self.sync_window_actions(event_loop);
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: PrismEvent) {
        match event {
            PrismEvent::ReloadScript => self.reload_script(),
            PrismEvent::WakeAsync => {
                self.sync_window_actions(event_loop);
                self.pump_async_events(event_loop);
            }
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.poll_menu_events(event_loop);
        self.pump_async_events(event_loop);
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
                    event_loop.exit();
                }
            }
            WindowEvent::Resized(new_size) => {
                if let Some(mw) = self.windows.get_mut(&window_id) {
                    mw.renderer.resize(new_size.width, new_size.height);
                    mw.window.request_redraw();
                }
                self.state.lock().unwrap().tree.mark_dirty();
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
                mw.renderer.render(&mw.paint_items, scale);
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
    if app_config.hot_reload {
        if let Some(path) = app_config.entry_path.clone() {
            spawn_hot_reload_watcher(path, proxy.clone());
        }
    }

    let waker: WakeCallback = Arc::new(move || {
        let _ = proxy.send_event(PrismEvent::WakeAsync);
    });

    let mut app = PrismApp::new(app_config, waker)?;
    event_loop
        .run_app(&mut app)
        .map_err(|e| format!("App loop error: {e}"))?;
    Ok(())
}
