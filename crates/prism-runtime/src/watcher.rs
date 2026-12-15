use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use winit::event_loop::EventLoopProxy;

#[derive(Debug, Clone)]
pub enum PrismEvent {
    ReloadScript,
    WakeAsync,
}

pub fn spawn_hot_reload_watcher(path: PathBuf, proxy: EventLoopProxy<PrismEvent>) {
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
