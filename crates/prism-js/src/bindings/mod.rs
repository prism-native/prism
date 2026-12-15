mod async_os;
mod db;
mod desktop;
mod fs;
mod native;
mod plugins;
mod system_os;
mod test;
mod ui;
mod ws;

use std::sync::{Arc, Mutex};

use rquickjs::Ctx;

use crate::SharedState;

pub fn register_all(ctx: &Ctx<'_>, state: &Arc<Mutex<SharedState>>) -> Result<(), String> {
    ui::register(ctx, state)?;
    native::register(ctx, state)?;
    fs::register(ctx, state)?;
    async_os::register(ctx, state)?;
    desktop::register(ctx, state)?;
    db::register(ctx, state)?;
    ws::register(ctx, state)?;
    system_os::register(ctx, state)?;
    plugins::register(ctx, state)?;
    test::register(ctx, state)?;
    Ok(())
}
