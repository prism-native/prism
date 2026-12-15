use std::sync::{Arc, Mutex};

use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use prism_js::{JsEngine, SharedState};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{CursorIcon, Window, WindowId};

use crate::renderer::GpuRenderer;

pub struct PrismAppConfig {
    pub title: String,
    pub width: f64,
    pub height: f64,
    pub entry_script: String,
}

struct PrismApp {
    config: PrismAppConfig,
    window: Option<Arc<Window>>,
    renderer: Option<GpuRenderer>,
    js: JsEngine,
    state: Arc<Mutex<SharedState>>,
    cursor_logical: (f32, f32),
    _menu: Option<Menu>,
}

impl PrismApp {
    fn new(config: PrismAppConfig) -> Result<Self, String> {
        let state = Arc::new(Mutex::new(SharedState::default()));
        let js = JsEngine::new(Arc::clone(&state))?;
        js.eval_script(&config.entry_script)?;

        Ok(Self {
            config,
            window: None,
            renderer: None,
            js,
            state,
            cursor_logical: (0.0, 0.0),
            _menu: None,
        })
    }

    fn build_native_menu(window: &Window) -> Option<Menu> {
        let menu = Menu::new();
        let file_menu = Submenu::new("&File", true);
        let open_item = MenuItem::with_id("file.open", "Open File...", true, None);
        let quit_item = MenuItem::with_id("file.quit", "Quit", true, None);
        let _ = file_menu.append(&open_item);
        let _ = file_menu.append(&PredefinedMenuItem::separator());
        let _ = file_menu.append(&quit_item);

        let help_menu = Submenu::new("&Help", true);
        let about_item = MenuItem::with_id("help.about", "About Prism", true, None);
        let _ = help_menu.append(&about_item);

        let _ = menu.append(&file_menu);
        let _ = menu.append(&help_menu);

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

impl ApplicationHandler for PrismApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let attrs = Window::default_attributes()
            .with_title(&self.config.title)
            .with_inner_size(LogicalSize::new(self.config.width, self.config.height));

        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .expect("Failed to create native window"),
        );

        let menu = Self::build_native_menu(&window);
        let renderer = GpuRenderer::new(Arc::clone(&window));

        self.window = Some(window);
        self.renderer = Some(renderer);
        self._menu = menu;

        self.sync_window_actions(event_loop);
        if let Some(win) = &self.window {
            win.request_redraw();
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
                {
                    let mut guard = self.state.lock().unwrap();
                    guard.tree.mark_dirty();
                }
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

                let (hovered, changed) = {
                    let mut guard = self.state.lock().unwrap();
                    let hit = guard.tree.hit_test_clickable(lx, ly);
                    let changed = guard.tree.set_hovered(hit);
                    (hit, changed)
                };

                win.set_cursor(if hovered.is_some() {
                    CursorIcon::Pointer
                } else {
                    CursorIcon::Default
                });

                if changed {
                    win.request_redraw();
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                let (lx, ly) = self.cursor_logical;
                let hit = {
                    let guard = self.state.lock().unwrap();
                    guard.tree.hit_test_clickable(lx, ly)
                };

                if let Some(id) = hit {
                    self.js.dispatch_click(id);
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

pub fn run(config: PrismAppConfig) -> Result<(), String> {
    let event_loop = EventLoop::new().map_err(|e| format!("EventLoop error: {e}"))?;
    event_loop.set_control_flow(ControlFlow::Wait);

    let mut app = PrismApp::new(config)?;
    event_loop
        .run_app(&mut app)
        .map_err(|e| format!("App loop error: {e}"))?;
    Ok(())
}
