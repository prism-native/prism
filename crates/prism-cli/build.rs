use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    #[cfg(windows)]
    {
        let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set by Cargo"));
        let Some(profile_dir) = out_dir
            .parent()
            .and_then(|p| p.parent())
            .and_then(|p| p.parent())
        else {
            return;
        };
        let Ok(entries) = fs::read_dir(profile_dir.join("build")) else {
            return;
        };
        for entry in entries.flatten() {
            let loader = entry
                .path()
                .join("out")
                .join("x64")
                .join("WebView2Loader.dll");
            if loader.is_file() {
                let _ = fs::copy(loader, profile_dir.join("WebView2Loader.dll"));
                break;
            }
        }
    }
}
