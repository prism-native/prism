use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rquickjs::Ctx;

use crate::SharedState;
use crate::async_state::FsWatchEvent;

const FS_DENIED: &str = "Permission denied: enable permissions.fs in prism.config.json";

fn home_dir() -> PathBuf {
    let var = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    std::env::var_os(var)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

/// OS-specific per-user application data directory (shared with `prism.storage`).
pub(crate) fn app_data_dir() -> PathBuf {
    if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(home_dir)
    } else if cfg!(target_os = "macos") {
        home_dir().join("Library/Application Support")
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home_dir().join(".local/share"))
    }
}

/// Runs `op` only when `permissions.fs` is enabled, encoding errors as `__ERR__:<msg>` for the JS SDK.
fn guarded(state: &Arc<Mutex<SharedState>>, op: impl FnOnce() -> Result<String, String>) -> String {
    if !state.lock().unwrap().permissions.fs {
        return format!("__ERR__:{FS_DENIED}");
    }
    op().unwrap_or_else(|e| format!("__ERR__:{e}"))
}

fn ok<E: ToString>(res: Result<impl Sized, E>) -> Result<String, String> {
    res.map(|_| "OK".to_string()).map_err(|e| e.to_string())
}

pub(crate) fn encode_bytes(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

pub(crate) fn decode_bytes(s: &str) -> Result<Vec<u8>, String> {
    let mut vals = Vec::with_capacity(s.len());
    for b in s.bytes() {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' | b'\n' | b'\r' | b' ' => continue,
            _ => return Err("Invalid base64 character".to_string()),
        };
        vals.push(v);
    }
    let mut out = Vec::with_capacity(vals.len() * 3 / 4);
    for chunk in vals.chunks(4) {
        if chunk.len() < 2 {
            break;
        }
        out.push((chunk[0] << 2) | (chunk[1] >> 4));
        if chunk.len() > 2 {
            out.push((chunk[1] << 4) | (chunk[2] >> 2));
        }
        if chunk.len() > 3 {
            out.push((chunk[2] << 6) | chunk[3]);
        }
    }
    Ok(out)
}

pub fn register(ctx: &Ctx<'_>, state: &Arc<Mutex<SharedState>>) -> Result<(), String> {
    // Standard OS paths
    bind!(ctx, "__prism_path_get", move |kind: String| -> String {
        let p = match kind.as_str() {
            "home" => home_dir(),
            "desktop" => home_dir().join("Desktop"),
            "documents" => home_dir().join("Documents"),
            "downloads" => home_dir().join("Downloads"),
            "appData" => app_data_dir(),
            "temp" => std::env::temp_dir(),
            _ => PathBuf::from("."),
        };
        p.display().to_string()
    });

    let s = Arc::clone(state);
    bind!(ctx, "__prism_fs_read_text", move |path: String| -> String {
        guarded(&s, || {
            std::fs::read_to_string(&path).map_err(|e| e.to_string())
        })
    });

    let s = Arc::clone(state);
    bind!(ctx, "__prism_fs_write_text", move |path: String,
                                              content: String|
          -> String {
        guarded(&s, || ok(std::fs::write(&path, content)))
    });

    let s = Arc::clone(state);
    bind!(
        ctx,
        "__prism_fs_read_bytes",
        move |path: String| -> String {
            guarded(&s, || {
                std::fs::read(&path)
                    .map(|b| encode_bytes(&b))
                    .map_err(|e| e.to_string())
            })
        }
    );

    let s = Arc::clone(state);
    bind!(ctx, "__prism_fs_write_bytes", move |path: String,
                                               b64: String|
          -> String {
        guarded(&s, || ok(std::fs::write(&path, decode_bytes(&b64)?)))
    });

    let s = Arc::clone(state);
    bind!(ctx, "__prism_fs_exists", move |path: String| -> bool {
        s.lock().unwrap().permissions.fs && Path::new(&path).exists()
    });

    let s = Arc::clone(state);
    bind!(ctx, "__prism_fs_mkdir", move |path: String| -> String {
        guarded(&s, || ok(std::fs::create_dir_all(&path)))
    });

    let s = Arc::clone(state);
    bind!(ctx, "__prism_fs_remove", move |path: String| -> String {
        guarded(&s, || {
            let p = Path::new(&path);
            ok(if p.is_dir() {
                std::fs::remove_dir_all(p)
            } else {
                std::fs::remove_file(p)
            })
        })
    });

    let s = Arc::clone(state);
    bind!(ctx, "__prism_fs_rename", move |from: String,
                                          to: String|
          -> String {
        guarded(&s, || ok(std::fs::rename(&from, &to)))
    });

    let s = Arc::clone(state);
    bind!(ctx, "__prism_fs_copy", move |from: String,
                                        to: String|
          -> String {
        guarded(&s, || ok(std::fs::copy(&from, &to)))
    });

    let s = Arc::clone(state);
    bind!(ctx, "__prism_fs_stat", move |path: String| -> String {
        guarded(&s, || {
            let m = std::fs::metadata(&path).map_err(|e| e.to_string())?;
            let modified_ms = m
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);
            Ok(serde_json::json!({
                "size": m.len(),
                "isDir": m.is_dir(),
                "isFile": m.is_file(),
                "modifiedMs": modified_ms,
            })
            .to_string())
        })
    });

    let s = Arc::clone(state);
    bind!(ctx, "__prism_fs_read_dir", move |path: String| -> String {
        guarded(&s, || {
            let names: Vec<String> = std::fs::read_dir(&path)
                .map_err(|e| e.to_string())?
                .flatten()
                .filter_map(|e| e.file_name().into_string().ok())
                .collect();
            serde_json::to_string(&names).map_err(|e| e.to_string())
        })
    });

    let s = Arc::clone(state);
    bind!(ctx, "__prism_fs_watch", move |watch_id: f64,
                                         path: String|
          -> bool {
        let (allowed, async_q, watchers) = {
            let g = s.lock().unwrap();
            (
                g.permissions.fs,
                Arc::clone(&g.async_queue),
                Arc::clone(&g.fs_watchers),
            )
        };
        if !allowed {
            return false;
        }
        let id = watch_id as u64;
        watchers.lock().unwrap().insert(id);
        std::thread::spawn(move || {
            let modified = |p: &str| -> Option<SystemTime> {
                std::fs::metadata(p).ok().and_then(|m| m.modified().ok())
            };
            let mut last = modified(&path);
            loop {
                std::thread::sleep(Duration::from_millis(500));
                if !watchers.lock().unwrap().contains(&id) {
                    break;
                }
                let curr = modified(&path);
                if curr.is_some() && curr != last {
                    last = curr;
                    async_q.lock().unwrap().push_fs_event(FsWatchEvent {
                        id,
                        path: path.clone(),
                    });
                }
            }
            watchers.lock().unwrap().remove(&id);
        });
        true
    });

    let s = Arc::clone(state);
    bind!(ctx, "__prism_fs_unwatch", move |watch_id: f64| -> bool {
        s.lock()
            .unwrap()
            .fs_watchers
            .lock()
            .unwrap()
            .remove(&(watch_id as u64))
    });

    Ok(())
}
