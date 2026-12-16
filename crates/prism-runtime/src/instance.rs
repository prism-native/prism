use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::thread;

use serde_json::Value;
use winit::event_loop::EventLoopProxy;

use crate::watcher::PrismEvent;

const INSTANCE_PORT_BASE: u16 = 39_000;
const INSTANCE_PORT_RANGE: u64 = 1_000;

fn instance_port(name: &str, app_dir: &Path) -> u16 {
    let mut hasher = DefaultHasher::new();
    name.hash(&mut hasher);
    app_dir.to_string_lossy().hash(&mut hasher);
    INSTANCE_PORT_BASE + (hasher.finish() % INSTANCE_PORT_RANGE) as u16
}

fn send_to_existing(port: u16, args: &[String]) -> bool {
    let Ok(mut stream) = TcpStream::connect(("127.0.0.1", port)) else {
        return false;
    };
    let Ok(payload) = serde_json::to_string(args) else {
        return false;
    };
    stream.write_all(payload.as_bytes()).is_ok()
}

pub fn acquire(
    app_name: &str,
    app_dir: &Path,
    args: Vec<String>,
    proxy: EventLoopProxy<PrismEvent>,
) -> Result<bool, String> {
    let port = instance_port(app_name, app_dir);
    let listener = match TcpListener::bind(("127.0.0.1", port)) {
        Ok(listener) => listener,
        Err(_) if send_to_existing(port, &args) => return Ok(false),
        Err(err) => {
            return Err(format!(
                "Unable to acquire single-instance lock on port {port}: {err}"
            ));
        }
    };

    thread::Builder::new()
        .name("prism-single-instance".to_string())
        .spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let mut body = String::new();
                if stream.read_to_string(&mut body).is_err() {
                    continue;
                }
                let Ok(Value::Array(values)) = serde_json::from_str(&body) else {
                    continue;
                };
                let args = values
                    .into_iter()
                    .filter_map(|value| value.as_str().map(ToOwned::to_owned))
                    .collect();
                let _ = proxy.send_event(PrismEvent::SecondInstance(args));
            }
        })
        .map_err(|err| format!("Unable to start single-instance listener: {err}"))?;

    Ok(true)
}
