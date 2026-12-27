#![allow(clippy::arc_with_non_send_sync)]

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use muda::{Menu, MenuEvent};
use prism_core::{ElementId, PaintItem, UpdaterConfig};
use prism_js::{GlobalShortcutAction, JsEngine, SharedState, TrayAction};
use winit::dpi::LogicalSize;
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::window::{Window, WindowId};

use crate::app::{PrismApp, load_configured_plugins};
use crate::error_overlay::show_error_overlay;
use crate::menu::build_native_menu;
use crate::renderer::GpuRenderer;
use crate::transpile::load_entry_script;
use crate::webview::WebViewHandle;
use crate::window_ops::{apply_window_action, load_window_icon};

pub(crate) struct ManagedWindow {
    pub(crate) key: String,
    pub(crate) is_main: bool,
    pub(crate) root_id: Option<ElementId>,
    pub(crate) window: Arc<Window>,
    pub(crate) renderer: Option<GpuRenderer>,
    pub(crate) _webview: Option<WebViewHandle>,
    pub(crate) pending_resize: Option<(u32, u32)>,
    pub(crate) resize_deadline: Option<std::time::Instant>,
    pub(crate) cursor_logical: (f32, f32),
    pub(crate) paint_items: Vec<PaintItem>,
    pub(crate) _menu: Option<Menu>,
}

impl PrismApp {
    pub(crate) fn configure_auto_updater(js: &JsEngine, config: &UpdaterConfig) {
        let Some(manifest_url) = config.manifest_url.as_deref() else {
            return;
        };
        if !config.enabled || manifest_url.trim().is_empty() {
            return;
        }

        let settings = serde_json::json!({
            "manifestUrl": manifest_url,
            "checkOnLaunch": config.check_on_launch,
            "checkIntervalHours": config.check_interval_hours.max(0.0),
            "autoDownload": config.auto_download,
            "autoInstall": config.auto_install,
        });
        let settings = serde_json::to_string(&settings).unwrap_or_else(|_| "{}".to_string());
        let script = format!(
            r#"(() => {{
                const cfg = {settings};
                let checking = false;
                let lastVersion = "";
                const check = async () => {{
                    if (checking) return;
                    checking = true;
                    try {{
                        const update = await prism.updater.check(cfg.manifestUrl);
                        if (!update.available || update.latestVersion === lastVersion) return;
                        lastVersion = update.latestVersion;
                        let stagedPath = "";
                        if (cfg.autoDownload) {{
                            stagedPath = prism.updater.stage(update.url, update.sha256);
                        }}
                        const payload = Object.assign({{}}, update, {{ stagedPath }});
                        prism.events.emit(stagedPath ? "update-ready" : "update-available", payload);
                        if (stagedPath && cfg.autoInstall) {{
                            prism.updater.relaunch(stagedPath);
                        }} else if (prism.notifications && prism.notifications.show) {{
                            prism.notifications.show({{
                                title: "Update available",
                                body: "Version " + update.latestVersion + " is ready to install."
                            }});
                        }}
                    }} catch (error) {{
                        prism.events.emit("update-error", {{ message: String(error?.message || error) }});
                    }} finally {{
                        checking = false;
                    }}
                }};
                if (cfg.checkOnLaunch) setTimeout(check, 1000);
                if (Number(cfg.checkIntervalHours) > 0) {{
                    setInterval(check, Number(cfg.checkIntervalHours) * 60 * 60 * 1000);
                }}
            }})();"#
        );
        if let Err(err) = js.eval_script(&script) {
            eprintln!("[Prism] Failed to configure automatic updater: {err}");
        }
    }

    pub(crate) fn reload_script(&mut self) {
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
        let (app_id, app_name, app_version, permissions, waker) = {
            let guard = self.state.lock().unwrap();
            let app_id = guard.app_id.clone();
            let app_name = guard.app_name.clone();
            let app_version = guard.app_version.clone();
            let permissions = guard.permissions.clone();
            let waker = guard.async_queue.lock().unwrap().waker();
            (app_id, app_name, app_version, permissions, waker)
        };
        let staged_state = Arc::new(Mutex::new(SharedState {
            app_id,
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
        if self.app_config.hot_reload
            && let Some(app_dir) = &self.app_config.app_dir
            && let Ok(true) =
                prism_core::generate_project_dts(app_dir, Some(&self.app_config.config))
        {
            println!("[Prism] Updated prism.d.ts");
        }
        if self.app_config.hot_reload
            && let Some(app_dir) = &self.app_config.app_dir
            && let Ok(true) =
                prism_core::generate_project_dts(app_dir, Some(&self.app_config.config))
        {
            println!("[Prism] Updated prism.d.ts");
        }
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

    pub(crate) fn sync_window_actions(&mut self, event_loop: &ActiveEventLoop) {
        let (
            actions,
            tray_actions,
            hotkey_actions,
            pending_fonts,
            webview_scripts,
            should_quit,
            to_spawn,
            to_close,
        ) = {
            let mut guard = self.state.lock().unwrap();
            let scripts = std::mem::take(&mut *guard.pending_webview_scripts.lock().unwrap());
            (
                std::mem::take(&mut guard.pending_window_actions),
                std::mem::take(&mut guard.pending_tray_actions),
                std::mem::take(&mut guard.pending_global_shortcuts),
                std::mem::take(&mut guard.pending_fonts),
                scripts,
                guard.should_quit,
                std::mem::take(&mut guard.pending_windows),
                std::mem::take(&mut guard.pending_close_windows),
            )
        };

        if !webview_scripts.is_empty() {
            for window in self.windows.values() {
                if let Some(webview) = &window._webview {
                    for script in &webview_scripts {
                        crate::webview::dispatch_event(webview, script);
                    }
                }
            }
        }

        if !pending_fonts.is_empty() {
            let base = self.asset_base_dir();
            let mut updated_families = None;
            for mw in self.windows.values_mut() {
                if let Some(renderer) = &mut mw.renderer {
                    for font_rel in &pending_fonts {
                        let candidate = std::path::Path::new(font_rel);
                        let resolved = match &base {
                            Some(dir) if !candidate.is_absolute() => dir.join(candidate),
                            _ => candidate.to_path_buf(),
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

        if let Some(main_win) = self.windows.values_mut().find(|w| w.is_main) {
            for act in actions {
                match act {
                    prism_js::WindowAction::SetMenuBar(menus) => {
                        main_win._menu = build_native_menu(&main_win.window, &menus);
                    }
                    other => apply_window_action(&main_win.window, other),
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
                .with_window_icon(Some(load_window_icon(&self.app_config)))
                .with_inner_size(LogicalSize::new(req.width, req.height))
                .with_min_inner_size(LogicalSize::new(
                    req.width.clamp(1.0, 320.0),
                    req.height.clamp(1.0, 240.0),
                ));
            if let Ok(win) = event_loop.create_window(attrs) {
                let win = Arc::new(win);
                let wid: WindowId = win.id();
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
            for mw in self.windows.values() {
                mw.window.set_visible(false);
            }
            event_loop.exit();
        }
    }

    pub(crate) fn pump_async_events(&mut self, event_loop: &ActiveEventLoop) {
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

    pub(crate) fn poll_menu_events(&mut self, event_loop: &ActiveEventLoop) {
        for window in self.windows.values() {
            if let Some(webview) = &window._webview {
                crate::webview::drain_http_responses(webview);
            }
        }
        while let Ok(event) = MenuEvent::receiver().try_recv() {
            let menu_id = event.id.as_ref();
            self.js.dispatch_menu(menu_id);
            let id_json = serde_json::to_string(menu_id).unwrap_or_else(|_| "\"\"".to_string());
            let script = format!("globalThis.__PRISM_DISPATCH_MENU?.({id_json});");
            for window in self.windows.values() {
                if let Some(webview) = &window._webview {
                    crate::webview::dispatch_event(webview, &script);
                }
            }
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
