use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use prism_core::{MenuBarItemConfig, NodeKind, PrismConfig};
use prism_js::{JsEngine, SharedState};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::{Key, NamedKey};
use winit::window::{CursorIcon, Window, WindowId};

use crate::renderer::GpuRenderer;

#[derive(Debug, Clone)]
enum PrismEvent {
    ReloadScript,
}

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
        let entry_script = std::fs::read_to_string(&entry_path)
            .map_err(|e| format!("Failed to read entry script {}: {e}", entry_path.display()))?;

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
    _menu: Option<Menu>,
}

impl PrismApp {
    fn new(app_config: PrismAppConfig) -> Result<Self, String> {
        let mut initial_state = SharedState::default();
        initial_state.permissions = app_config.config.permissions.clone();
        let state = Arc::new(Mutex::new(initial_state));

        let js = JsEngine::new(Arc::clone(&state))?;
        js.eval_script(&app_config.entry_script)?;

        Ok(Self {
            app_config,
            window: None,
            renderer: None,
            js,
            state,
            cursor_logical: (0.0, 0.0),
            _menu: None,
        })
    }

    fn reload_script(&mut self) {
        let Some(path) = &self.app_config.entry_path else {
            return;
        };
        let Ok(source) = std::fs::read_to_string(path) else {
            return;
        };

        println!("[Prism] Hot-reloading {}...", path.display());
        {
            let mut guard = self.state.lock().unwrap();
            guard.tree.reset();
        }
        match JsEngine::new(Arc::clone(&self.state)) {
            Ok(new_js) => {
                if let Err(err) = new_js.eval_script(&source) {
                    eprintln!("[Prism] Reload error: {err}");
                }
                self.js = new_js;
                if let Some(win) = &self.window {
                    win.request_redraw();
                }
            }
            Err(err) => eprintln!("[Prism] Failed to recreate JS engine: {err}"),
        }
    }

    fn build_native_menu(window: &Window, menu_cfg: &[MenuBarItemConfig]) -> Option<Menu> {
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
        if let Ok(handle) = window.window_handle() {
            if let RawWindowHandle::Win32(win32) = handle.as_raw() {
                unsafe {
                    let _ = menu.init_for_hwnd(win32.hwnd.get() as isize);
                }
            }
        }

        #[cfg(target_os = "macos")]
        {
            let _ = window;
            menu.init_for_nsapp();
        }

        Some(menu)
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

        let menu = Self::build_native_menu(&window, &self.app_config.config.menu);
        let renderer = GpuRenderer::new(Arc::clone(&window));

        self.window = Some(window);
        self.renderer = Some(renderer);
        self._menu = menu;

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
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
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

                // Active slider drag
                let slider_update = {
                    let mut guard = self.state.lock().unwrap();
                    if let Some(slider_id) = guard.tree.active_slider() {
                        guard
                            .tree
                            .update_slider_from_x(slider_id, lx)
                            .map(|val| (slider_id, val))
                    } else {
                        None
                    }
                };
                if let Some((slider_id, val)) = slider_update {
                    self.js.dispatch_change_num(slider_id, val);
                    win.request_redraw();
                    return;
                }

                let (hit_kind, changed) = {
                    let mut guard = self.state.lock().unwrap();
                    let hit = guard.tree.hit_test_clickable(lx, ly);
                    let changed = guard.tree.set_hovered(hit);
                    let kind = hit.and_then(|id| guard.tree.node_kind(id));
                    (kind, changed)
                };

                win.set_cursor(match hit_kind {
                    Some(NodeKind::Input) => CursorIcon::Text,
                    Some(_) => CursorIcon::Pointer,
                    None => CursorIcon::Default,
                });

                if changed {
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
                let (hit_id, hit_kind) = {
                    let guard = self.state.lock().unwrap();
                    let hit = guard.tree.hit_test_clickable(lx, ly);
                    let kind = hit.and_then(|id| guard.tree.node_kind(id));
                    (hit, kind)
                };

                // Update focus
                {
                    let mut guard = self.state.lock().unwrap();
                    if hit_kind == Some(NodeKind::Input) {
                        guard.tree.set_focused(hit_id);
                    } else {
                        guard.tree.set_focused(None);
                    }
                }

                if let (Some(id), Some(kind)) = (hit_id, hit_kind) {
                    match kind {
                        NodeKind::Checkbox | NodeKind::Switch => {
                            let toggled = self.state.lock().unwrap().tree.toggle_checked(id);
                            if let Some(checked) = toggled {
                                self.js.dispatch_change_bool(id, checked);
                            }
                        }
                        NodeKind::Slider => {
                            let val = {
                                let mut guard = self.state.lock().unwrap();
                                guard.tree.set_active_slider(Some(id));
                                guard.tree.update_slider_from_x(id, lx)
                            };
                            if let Some(v) = val {
                                self.js.dispatch_change_num(id, v);
                            }
                        }
                        NodeKind::Input => {}
                        _ => {
                            self.js.dispatch_click(id);
                        }
                    }
                    self.sync_window_actions(event_loop);
                }

                if let Some(win) = &self.window {
                    win.request_redraw();
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let dy = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y * 36.0,
                    MouseScrollDelta::PixelDelta(pos) => pos.y as f32,
                };
                let (lx, ly) = self.cursor_logical;
                let scrolled = self.state.lock().unwrap().tree.scroll_at(lx, ly, dy);
                if scrolled {
                    if let Some(win) = &self.window {
                        win.request_redraw();
                    }
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state != ElementState::Pressed {
                    return;
                }

                let mut needs_redraw = false;

                match &event.logical_key {
                    Key::Named(NamedKey::Backspace) => {
                        let res = self.state.lock().unwrap().tree.input_backspace();
                        if let Some((id, val)) = res {
                            self.js.dispatch_change_str(id, &val);
                            needs_redraw = true;
                        }
                    }
                    Key::Named(NamedKey::Enter) => {
                        let focused = {
                            let guard = self.state.lock().unwrap();
                            guard.tree.focused().map(|id| (id, guard.tree.get_text(id)))
                        };
                        if let Some((id, val)) = focused {
                            self.js.dispatch_submit(id, &val);
                            self.sync_window_actions(event_loop);
                            needs_redraw = true;
                        }
                    }
                    Key::Named(NamedKey::Tab) => {
                        if self.state.lock().unwrap().tree.focus_next() {
                            needs_redraw = true;
                        }
                    }
                    Key::Named(NamedKey::Escape) => {
                        if self.state.lock().unwrap().tree.set_focused(None) {
                            needs_redraw = true;
                        }
                    }
                    _ => {
                        if let Some(text) = &event.text {
                            let res = self.state.lock().unwrap().tree.input_insert_text(text.as_str());
                            if let Some((id, val)) = res {
                                self.js.dispatch_change_str(id, &val);
                                needs_redraw = true;
                            }
                        }
                    }
                }

                if needs_redraw {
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

fn spawn_hot_reload_watcher(path: PathBuf, proxy: EventLoopProxy<PrismEvent>) {
    std::thread::spawn(move || {
        let mut last_mod: Option<SystemTime> = std::fs::metadata(&path)
            .ok()
            .and_then(|m| m.modified().ok());
        loop {
            std::thread::sleep(Duration::from_millis(350));
            let current = std::fs::metadata(&path)
                .ok()
                .and_then(|m| m.modified().ok());
            if current.is_some() && current != last_mod {
                last_mod = current;
                if proxy.send_event(PrismEvent::ReloadScript).is_err() {
                    break;
                }
            }
        }
    });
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
