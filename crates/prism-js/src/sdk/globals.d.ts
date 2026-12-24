/// <reference lib="es2024" />

// Ambient declarations for Rust-injected QuickJS native bindings used by the
// internal Prism SDK modules (`crates/prism-js/src/sdk/*.ts`).

declare var __prismInternal: any;
declare var prism: any;
declare var console: any;
declare var setTimeout: any;
declare var clearTimeout: any;
declare var setInterval: any;
declare var clearInterval: any;
declare var queueMicrotask: any;
declare var fetch: any;
declare var WebSocket: any;

// Core / Async / WebSocket
declare function __prism_log(message: string): void;
declare function __prism_schedule_timer(id: number, delayMs: number, repeat: boolean): void;
declare function __prism_cancel_timer(id: number): void;
declare function __prism_http_request(
  id: number,
  url: string,
  method: string,
  headersJson: string,
  body: string
): void;
declare function __prism_ws_connect(id: number, url: string): void;
declare function __prism_ws_send(id: number, data: string): boolean;
declare function __prism_ws_close(id: number): void;

// UI Tree
declare function __prism_create_node(kind: string, styleJson: string, text: string): number;
declare function __prism_set_text(id: number, text: string): void;
declare function __prism_get_text(id: number): string;
declare function __prism_set_value(id: number, value: number): void;
declare function __prism_set_checked(id: number, checked: boolean): void;
declare function __prism_set_placeholder(id: number, text: string): void;
declare function __prism_set_secure(id: number, secure: boolean): void;
declare function __prism_set_image_src(id: number, src: string): void;
declare function __prism_set_canvas_commands(id: number, commandsJson: string): void;
declare function __prism_set_options(id: number, optionsJson: string): void;
declare function __prism_set_selected_index(id: number, index: number): void;
declare function __prism_set_range(id: number, min: number, max: number, step: number): void;
declare function __prism_set_style(id: number, styleJson: string): void;
declare function __prism_set_aria_label(id: number, label: string): void;
declare function __prism_set_role(id: number, role: string): void;
declare function __prism_animate(id: number, specJson: string): void;
declare function __prism_append_child(parentId: number, childId: number): void;
declare function __prism_remove_child(parentId: number, childId: number): void;
declare function __prism_clear_children(id: number): void;
declare function __prism_set_clickable(id: number, clickable: boolean): void;
declare function __prism_set_root(id: number): void;

// Dialogs, FS & Paths
declare function __prism_open_file_dialog(title: string): string;
declare function __prism_open_file_dialog_ex(title: string, optionsJson: string): string;
declare function __prism_open_files_dialog(title: string, optionsJson: string): string;
declare function __prism_save_file_dialog(title: string): string;
declare function __prism_save_file_dialog_ex(title: string, optionsJson: string): string;
declare function __prism_open_folder_dialog(title: string): string;
declare function __prism_show_message(title: string, message: string): void;
declare function __prism_confirm(title: string, message: string): boolean;
declare function __prism_fs_read_text(path: string): string;
declare function __prism_fs_write_text(path: string, content: string): string;
declare function __prism_fs_read_bytes(path: string): string;
declare function __prism_fs_write_bytes(path: string, base64: string): string;
declare function __prism_fs_exists(path: string): boolean;
declare function __prism_fs_mkdir(path: string): string;
declare function __prism_fs_remove(path: string): string;
declare function __prism_fs_rename(from: string, to: string): string;
declare function __prism_fs_copy(from: string, to: string): string;
declare function __prism_fs_stat(path: string): string;
declare function __prism_fs_read_dir(path: string): string;
declare function __prism_fs_watch(id: number, path: string): void;
declare function __prism_fs_unwatch(id: number): boolean;
declare function __prism_path_get(kind: string): string;

// Window, Theme, Menus & App
declare function __prism_theme_current(): "dark" | "light";
declare function __prism_menu_popup(itemsJson: string): void;
declare function __prism_env_os(): string;
declare function __prism_env_get(name: string): string;
declare function __prism_env_args(): string;
declare function __prism_env_cwd(): string;
declare function __prism_env_arch(): string;
declare function __prism_env_hostname(): string;
declare function __prism_env_family(): string;
declare function __prism_env_locale(): string;
declare function __prism_env_cpus(): number;
declare function __prism_clipboard_read(): string;
declare function __prism_clipboard_write(text: string): boolean;
declare function __prism_clipboard_read_image(): string;
declare function __prism_clipboard_write_image(base64Png: string): boolean;
declare function __prism_clipboard_clear(): boolean;
declare function __prism_storage_get(key: string): string;
declare function __prism_storage_set(key: string, value: string): void;
declare function __prism_storage_remove(key: string): void;
declare function __prism_storage_clear(): void;
declare function __prism_storage_keys(): string;
declare function __prism_process_run(cmd: string, argsJson: string): string;
declare function __prism_process_run_async(id: number, cmd: string, argsJson: string): void;
declare function __prism_process_spawn(
  id: number,
  cmd: string,
  argsJson: string,
  optsJson: string
): string;
declare function __prism_process_write(id: number, data: string): boolean;
declare function __prism_process_kill(id: number): boolean;
declare function __prism_open_url(url: string): boolean;
declare function __prism_shell_open_path(path: string): boolean;
declare function __prism_shell_show_in_folder(path: string): boolean;
declare function __prism_shell_trash(path: string): boolean;
declare function __prism_set_window_title(title: string): void;
declare function __prism_window_action(action: string, a: number, b: number): void;
declare function __prism_window_create(
  id: string,
  title: string,
  width: number,
  height: number,
  rootId: number
): void;
declare function __prism_window_close(id: string): void;
declare function __prism_app_version(): string;
declare function __prism_permissions(): string;
declare function __prism_sha256(value: string): string;
declare function __prism_verify_update_signature(payload: string, signature: string, publicKey: string): boolean;
declare function __prism_updater_stage(url: string, sha256: string): string;
declare function __prism_updater_relaunch(stagedPath: string): boolean;
declare function __prism_quit(): void;
declare function __prism_plugin_list(): string;
declare function __prism_plugin_invoke(
  pluginName: string,
  command: string,
  payloadJson: string
): string;

// Desktop Integrations (Tray, Notifications, Hotkeys, Keychain)
declare function __prism_notify(title: string, body: string): boolean;
declare function __prism_secret_set(service: string, key: string, secret: string): string;
declare function __prism_secret_get(service: string, key: string): string;
declare function __prism_secret_delete(service: string, key: string): boolean;
declare function __prism_tray_create(tooltip: string, itemsJson: string): void;
declare function __prism_tray_set_tooltip(tooltip: string): void;
declare function __prism_tray_destroy(): void;
declare function __prism_global_shortcut_register(combo: string): void;
declare function __prism_global_shortcut_clear(): void;

// Embedded SQLite, Autostart, Deep Links & Power
declare function __prism_db_open(path: string): string;
declare function __prism_db_execute(id: number, sql: string, paramsJson: string): string;
declare function __prism_db_query(id: number, sql: string, paramsJson: string): string;
declare function __prism_db_close(id: number): boolean;
declare function __prism_autostart_set(name: string, enable: boolean): boolean;
declare function __prism_autostart_is_enabled(name: string): boolean;
declare function __prism_deeplink_register(scheme: string): boolean;
declare function __prism_deeplink_unregister(scheme: string): boolean;
declare function __prism_power_prevent_sleep(prevent: boolean): boolean;

// Screen, Fonts, Crypto, Network, Archive & Audio (Phases 14–15)
declare function __prism_screen_displays(): string;
declare function __prism_fonts_load(path: string): string;
declare function __prism_fonts_families(): string;
declare function __prism_crypto_sha256_bytes(base64: string): string;
declare function __prism_crypto_hmac_sha256(key: string, data: string): string;
declare function __prism_crypto_random_bytes(length: number): string;
declare function __prism_crypto_uuid(): string;
declare function __prism_network_is_online(): boolean;
declare function __prism_network_local_ip(): string;
declare function __prism_network_check_port(host: string, port: number, timeoutMs: number): boolean;
declare function __prism_archive_zip(srcPath: string, destZip: string): string;
declare function __prism_archive_unzip(zipPath: string, destDir: string): string;
declare function __prism_audio_beep(): boolean;
declare function __prism_audio_play(path: string, loopPlay: boolean): boolean;
declare function __prism_audio_stop(): boolean;

// Headless Test Harness
declare function __prism_test_layout(width: number, height: number): void;
declare function __prism_test_type(id: number, text: string): string;
declare function __prism_test_get_rect(id: number): string;
declare function __prism_test_snapshot(): string;
declare function __prism_test_a11y_tree(): string;
