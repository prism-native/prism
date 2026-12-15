use std::collections::HashMap;
use std::str::FromStr;

use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager};

pub struct GlobalHotkeyManager {
    manager: Option<GlobalHotKeyManager>,
    registered: HashMap<u32, (String, HotKey)>,
}

impl Default for GlobalHotkeyManager {
    fn default() -> Self {
        Self {
            manager: GlobalHotKeyManager::new().ok(),
            registered: HashMap::new(),
        }
    }
}

impl GlobalHotkeyManager {
    pub fn register(&mut self, combo: &str) {
        let Some(mgr) = &self.manager else {
            return;
        };
        let normalized = combo.replace("Cmd+", "Super+").replace("Meta+", "Super+");
        let Ok(hk) = HotKey::from_str(&normalized) else {
            eprintln!("[Prism] Invalid global shortcut combo: '{combo}'");
            return;
        };
        if let Err(e) = mgr.register(hk) {
            eprintln!("[Prism] Failed to register global shortcut '{combo}': {e}");
            return;
        }
        self.registered.insert(hk.id(), (combo.to_string(), hk));
    }

    pub fn unregister_all(&mut self) {
        if let Some(mgr) = &self.manager {
            for (_, hk) in self.registered.values() {
                let _ = mgr.unregister(*hk);
            }
        }
        self.registered.clear();
    }

    pub fn poll_triggered(&self) -> Vec<String> {
        let mut fired = Vec::new();
        while let Ok(ev) = GlobalHotKeyEvent::receiver().try_recv() {
            if let Some((combo, _)) = self.registered.get(&ev.id) {
                fired.push(combo.clone());
            }
        }
        fired
    }
}
