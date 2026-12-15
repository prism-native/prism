mod async_os;
mod native;
mod plugins;
mod ui;

use std::sync::{Arc, Mutex};

use rquickjs::Ctx;

use crate::SharedState;

pub fn register_all(ctx: &Ctx<'_>, state: &Arc<Mutex<SharedState>>) -> Result<(), String> {
    ui::register(ctx, state)?;
    native::register(ctx, state)?;
    async_os::register(ctx, state)?;
    plugins::register(ctx, state)?;
    Ok(())
}
