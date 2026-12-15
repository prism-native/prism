use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use prism_core::{PluginRegistry, PrismPlugin};
use serde_json::{json, Value};

static START_TIME: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
static UUID_COUNTER: AtomicU64 = AtomicU64::new(1);

pub fn register_builtin_plugins(registry: &mut PluginRegistry) {
    let _ = START_TIME.get_or_init(Instant::now);
    registry.register(Box::new(SystemPlugin));
    registry.register(Box::new(CryptoPlugin));
}

struct SystemPlugin;

impl PrismPlugin for SystemPlugin {
    fn name(&self) -> &str {
        "system"
    }

    fn version(&self) -> &str {
        "0.2.0"
    }

    fn commands(&self) -> Vec<&'static str> {
        vec!["info", "uptimeMs"]
    }

    fn invoke(&self, command: &str, _payload: Value) -> Result<Value, String> {
        match command {
            "info" => {
                let cpus = std::thread::available_parallelism()
                    .map(|n| n.get())
                    .unwrap_or(1);
                Ok(json!({
                    "os": std::env::consts::OS,
                    "arch": std::env::consts::ARCH,
                    "family": std::env::consts::FAMILY,
                    "cpus": cpus,
                }))
            }
            "uptimeMs" => {
                let ms = START_TIME
                    .get_or_init(Instant::now)
                    .elapsed()
                    .as_millis() as u64;
                Ok(json!(ms))
            }
            _ => Err(format!("Unknown system plugin command: {command}")),
        }
    }
}

struct CryptoPlugin;

impl PrismPlugin for CryptoPlugin {
    fn name(&self) -> &str {
        "crypto"
    }

    fn version(&self) -> &str {
        "0.2.0"
    }

    fn commands(&self) -> Vec<&'static str> {
        vec!["uuid", "hash"]
    }

    fn invoke(&self, command: &str, payload: Value) -> Result<Value, String> {
        match command {
            "uuid" => {
                let nanos = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or(0);
                let seq = UUID_COUNTER.fetch_add(1, Ordering::Relaxed) as u128;
                let pid = std::process::id() as u128;
                let a = (nanos ^ (seq.wrapping_mul(0x9e3779b97f4a7c15))) as u64;
                let b = ((nanos >> 32) ^ pid.wrapping_mul(0xbf58476d1ce4e5b9) ^ seq) as u64;
                let uuid = format!(
                    "{:08x}-{:04x}-4{:03x}-{:04x}-{:012x}",
                    (a >> 32) as u32,
                    ((a >> 16) & 0xffff) as u16,
                    (a & 0x0fff) as u16,
                    (((b >> 48) & 0x3fff) | 0x8000) as u16,
                    b & 0xffff_ffff_ffff
                );
                Ok(json!(uuid))
            }
            "hash" => {
                let input = payload
                    .as_str()
                    .or_else(|| payload.get("input").and_then(Value::as_str))
                    .ok_or("crypto.hash expects a string or { input: string }")?;
                // 64-bit FNV-1a hex digest
                let mut hash: u64 = 0xcbf29ce484222325;
                for byte in input.as_bytes() {
                    hash ^= *byte as u64;
                    hash = hash.wrapping_mul(0x100000001b3);
                }
                Ok(json!(format!("{hash:016x}")))
            }
            _ => Err(format!("Unknown crypto plugin command: {command}")),
        }
    }
}
