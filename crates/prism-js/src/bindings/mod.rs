/// Registers a Rust closure as a global QuickJS function: `bind!(ctx, "__prism_name", |..| ..)`.
/// Defined before the `mod` declarations so every binding module can use it.
macro_rules! bind {
    ($ctx:expr, $name:expr, $closure:expr) => {{
        let f = rquickjs::Function::new($ctx.clone(), $closure).map_err(|e| e.to_string())?;
        $ctx.globals().set($name, f).map_err(|e| e.to_string())?;
    }};
}

mod async_os;
#[cfg(feature = "db")]
mod db;
#[cfg(feature = "os-desktop")]
mod desktop;
mod env_clipboard;
mod extra_apis;
mod fs;
mod native;
mod plugins;
mod shell;
mod stream_proc;
mod system_os;
mod test;
mod ui;
#[cfg(all(feature = "net", feature = "crypto"))]
mod updater;
mod webview_ipc;
#[cfg(feature = "net")]
mod ws;

pub use async_os::{apply_webview_storage_message, webview_storage_snapshot};
pub use webview_ipc::handle_webview_rpc;

use std::sync::{Arc, Mutex};

use rquickjs::Ctx;

use crate::SharedState;

pub fn register_all(ctx: &Ctx<'_>, state: &Arc<Mutex<SharedState>>) -> Result<(), String> {
    ui::register(ctx, state)?;
    native::register(ctx, state)?;
    env_clipboard::register(ctx, state)?;
    shell::register(ctx, state)?;
    #[cfg(all(feature = "net", feature = "crypto"))]
    updater::register(ctx, state)?;
    fs::register(ctx, state)?;
    async_os::register(ctx, state)?;
    stream_proc::register(ctx, state)?;
    extra_apis::register(ctx, state)?;
    #[cfg(feature = "os-desktop")]
    desktop::register(ctx, state)?;
    #[cfg(feature = "db")]
    db::register(ctx, state)?;
    #[cfg(feature = "net")]
    ws::register(ctx, state)?;
    system_os::register(ctx, state)?;
    plugins::register(ctx, state)?;
    test::register(ctx, state)?;
    Ok(())
}

/// Creates a `Command` that hides console windows on Windows GUI builds.
pub(crate) fn no_window_command(program: &str) -> std::process::Command {
    #[cfg_attr(not(target_os = "windows"), allow(unused_mut))]
    let mut cmd = std::process::Command::new(program);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Parses JSON arguments cleanly, logging malformed payloads in debug builds instead of silently failing.
pub(crate) fn parse_json_arg<T: serde::de::DeserializeOwned + Default>(raw: &str) -> T {
    match serde_json::from_str(raw) {
        Ok(val) => val,
        #[cfg(debug_assertions)]
        Err(err) => {
            if !raw.trim().is_empty() {
                eprintln!("[Prism] Invalid JSON bridge payload: {err}");
            }
            T::default()
        }
        #[cfg(not(debug_assertions))]
        Err(_) => T::default(),
    }
}

/// Formats a structured bridge error recognized by `sdk/os.ts` `unwrap()`.
#[allow(dead_code)]
pub(crate) fn bridge_err(code: &str, msg: impl std::fmt::Display) -> String {
    format!("__ERR__:[{code}] {msg}")
}
