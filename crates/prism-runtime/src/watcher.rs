use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use winit::event_loop::EventLoopProxy;

#[derive(Debug, Clone)]
pub enum PrismEvent {
    ReloadScript,
    WakeAsync,
    SecondInstance(Vec<String>),
    NetworkStatus(bool),
}

fn has_network_route() -> bool {
    let Ok(socket) = std::net::UdpSocket::bind("0.0.0.0:0") else {
        return false;
    };
    socket.connect("1.1.1.1:80").is_ok()
}

/// Polls the local routing table without sending network traffic and reports changes.
pub fn spawn_network_watcher(proxy: EventLoopProxy<PrismEvent>) {
    std::thread::spawn(move || {
        let mut previous = None;
        loop {
            let current = has_network_route();
            if previous != Some(current) {
                previous = Some(current);
                if proxy
                    .send_event(PrismEvent::NetworkStatus(current))
                    .is_err()
                {
                    break;
                }
            }
            std::thread::sleep(Duration::from_secs(5));
        }
    });
}

fn is_watched_ext(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .as_deref(),
        Some("ts" | "tsx" | "js" | "jsx" | "mjs" | "json")
    )
}

fn scan_dir(dir: &Path, count: &mut u64, latest: &mut Option<SystemTime>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        if matches!(
            name.to_str(),
            Some("dist" | "target" | "node_modules" | ".git")
        ) {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            scan_dir(&path, count, latest);
        } else if is_watched_ext(&path) {
            *count += 1;
            if let Ok(modified) = entry.metadata().and_then(|m| m.modified()) {
                if latest.is_none_or(|prev| modified > prev) {
                    *latest = Some(modified);
                }
            }
        }
    }
}

fn snapshot_tree(root: &Path) -> (u64, Option<SystemTime>) {
    let mut count = 0;
    let mut latest = None;
    if root.is_dir() {
        scan_dir(root, &mut count, &mut latest);
    } else if let Ok(modified) = std::fs::metadata(root).and_then(|m| m.modified()) {
        count = 1;
        latest = Some(modified);
    }
    (count, latest)
}

/// Watches the entry file's directory recursively for `.ts`/`.tsx`/`.js`/`.jsx`/`.json` edits.
pub fn spawn_hot_reload_watcher(entry_path: PathBuf, proxy: EventLoopProxy<PrismEvent>) {
    let watch_root = entry_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(PathBuf::from)
        .unwrap_or(entry_path);

    std::thread::spawn(move || {
        let mut last = snapshot_tree(&watch_root);
        loop {
            std::thread::sleep(Duration::from_millis(350));
            let curr = snapshot_tree(&watch_root);
            if curr != last {
                last = curr;
                if proxy.send_event(PrismEvent::ReloadScript).is_err() {
                    break;
                }
            }
        }
    });
}
