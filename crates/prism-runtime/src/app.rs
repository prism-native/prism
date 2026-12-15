use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use muda::{Menu, MenuEvent};
use prism_core::PrismConfig;
use prism_js::{JsEngine, SharedState};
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

struct PrismApp {
    app_config: PrismAppConfig,
    window: Option<Arc<Window>>,
    renderer: Option<GpuRenderer>,
    js: JsEngine,
    state: Arc<Mutex<SharedState>>,
    cursor_logical: (f32, f32),
    modifiers: ModifiersState,
    _menu: Option<Menu>,
}

impl PrismApp {
    fn new(app_config: PrismAppConfig) -> Result<Self, String> {
        let mut initial_state = SharedState::default();
        initial_state.permissions = app_config.config.permissions.clone();
        let state = Arc::new(Mutex::new(initial_state));

        let js = JsEngine::new(Arc::clone(&state))?;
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
            window: None,
            renderer: None,
            js,
            state,
            cursor_logical: (0.0, 0.0),
            modifiers: ModifiersState::empty(),
            _menu: None,
        })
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
                if let Some(win) = &self.window {
                    win.request_redraw();
                }
                return;
            }
        };

        println!("[Prism] Hot-reloading {}...", path.display());
        self.state.lock().unwrap().tree.reset();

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
                if let Some(win) = &self.window {
                    win.request_redraw();
                }
            }
            Err(err) => eprintln!("[Prism] Failed to recreate JS engine: {err}"),
        }
    }

    fn sync_window_actions(&self, event_loop: &ActiveEventLoop) {
        let (title, should_quit) = {
            let mut guard = self.state.lock().unwrap();
            (guard.pending_title.take(), guard.should_quit)
        };

        if let (Some(win), Some(new_title)) = (&self.window, title) {
            win.set_title(&new_title);
        }
        if should_quit {
            event_loop.exit();
        }
    }

    fn poll_menu_events(&self, event_loop: &ActiveEventLoop) {
        while let Ok(event) = MenuEvent::receiver().try_recv() {
            self.js.dispatch_menu(event.id.as_ref());
            self.sync_window_actions(event_loop);
            if let Some(win) = &self.window {
                win.request_redraw();
            }
        }
    }
}

impl ApplicationHandler<PrismEvent> for PrismApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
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

        let asset_base = self
            .app_config
            .entry_path
            .as_ref()
            .and_then(|p| p.parent().map(PathBuf::from));
        self._menu = build_native_menu(&window, &self.app_config.config.menu);
        self.renderer = Some(GpuRenderer::new(Arc::clone(&window), asset_base));
        self.window = Some(window);

        self.sync_window_actions(event_loop);
        if let Some(win) = &self.window {
            win.request_redraw();
        }
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: PrismEvent) {
        match event {
            PrismEvent::ReloadScript => self.reload_script(),
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.poll_menu_events(event_loop);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        self.poll_menu_events(event_loop);

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(new_size) => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(new_size.width, new_size.height);
                }
                self.state.lock().unwrap().tree.mark_dirty();
                if let Some(win) = &self.window {
                    win.request_redraw();
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let Some(win) = &self.window else { return };
                let scale = win.scale_factor() as f32;
                let lx = position.x as f32 / scale;
                let ly = position.y as f32 / scale;
                self.cursor_logical = (lx, ly);

                if input::handle_cursor_moved(win, &self.state, &self.js, lx, ly) {
                    win.request_redraw();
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
                let (lx, ly) = self.cursor_logical;
                input::handle_mouse_left_pressed(&self.state, &self.js, lx, ly);
                self.sync_window_actions(event_loop);
                if let Some(win) = &self.window {
                    win.request_redraw();
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (lx, ly) = self.cursor_logical;
                if input::handle_mouse_wheel(&self.state, lx, ly, delta) {
                    if let Some(win) = &self.window {
                        win.request_redraw();
                    }
                }
            }
            WindowEvent::ModifiersChanged(new_mods) => {
                self.modifiers = new_mods.state();
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if input::handle_keyboard(&self.state, &self.js, &event, self.modifiers) {
                    self.sync_window_actions(event_loop);
                    if let Some(win) = &self.window {
                        win.request_redraw();
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                let (Some(win), Some(renderer)) = (&self.window, &mut self.renderer) else {
                    return;
                };
                let scale = win.scale_factor() as f32;
                let phys = win.inner_size();
                let logical_w = (phys.width as f32 / scale).max(1.0);
                let logical_h = (phys.height as f32 / scale).max(1.0);

                let items = {
                    let mut guard = self.state.lock().unwrap();
                    if guard.tree.is_dirty() {
                        guard.tree.compute_layout(logical_w, logical_h);
                    }
                    guard.tree.paint_items().to_vec()
                };

                renderer.render(&items, scale);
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

    if app_config.hot_reload {
        if let Some(path) = app_config.entry_path.clone() {
            spawn_hot_reload_watcher(path, event_loop.create_proxy());
        }
    }

    let mut app = PrismApp::new(app_config)?;
    event_loop
        .run_app(&mut app)
        .map_err(|e| format!("App loop error: {e}"))?;
    Ok(())
}
