use std::io::{BufRead, BufReader};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use prism_core::{FrontendMode, PrismConfig, generate_project_dts, read_embedded_bundle};
use prism_runtime::{PrismAppConfig, run};

use super::build_bundle::{detect_package_script, shell_command};

pub(crate) struct DevServerGuard {
    child: Child,
    pub(crate) resolved_url: Option<String>,
}

impl Drop for DevServerGuard {
    fn drop(&mut self) {
        #[cfg(windows)]
        {
            let pid = self.child.id().to_string();
            let _ = std::process::Command::new("taskkill")
                .args(["/F", "/T", "/PID", &pid])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
        #[cfg(not(windows))]
        {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
    }
}

fn parse_local_dev_url(url: &str) -> Option<(String, u16, bool)> {
    let trimmed = url.trim();
    let (default_port, rest) = if let Some(r) = trimmed.strip_prefix("http://") {
        (80, r)
    } else {
        let r = trimmed.strip_prefix("https://")?;
        (443, r)
    };
    let authority = rest.split(['/', '?', '#']).next()?;
    let (host, port, has_explicit_port) = if let Some(after_bracket) = authority.strip_prefix('[') {
        let (h, tail) = after_bracket.split_once(']')?;
        let p = tail.strip_prefix(':').and_then(|s| s.parse::<u16>().ok());
        (h.to_string(), p.unwrap_or(default_port), p.is_some())
    } else if let Some((h, p_str)) = authority.rsplit_once(':') {
        (h.to_string(), p_str.parse::<u16>().ok()?, true)
    } else {
        (authority.to_string(), default_port, false)
    };
    let is_local = matches!(
        host.to_ascii_lowercase().as_str(),
        "localhost" | "127.0.0.1" | "::1" | "0.0.0.0"
    );
    is_local.then_some((host, port, has_explicit_port))
}

fn strip_ansi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' && chars.peek() == Some(&'[') {
            chars.next();
            for seq_ch in chars.by_ref() {
                if seq_ch.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn extract_local_dev_url(line: &str) -> Option<String> {
    let clean = strip_ansi(line);
    let mut search = clean.as_str();
    while let Some(pos) = search.find("http://").or_else(|| search.find("https://")) {
        let slice = &search[pos..];
        let end = slice
            .find(|c: char| c.is_whitespace() || matches!(c, '\'' | '"' | ')' | ']' | '>' | ','))
            .unwrap_or(slice.len());
        let candidate = slice[..end].trim_end_matches('/');
        if matches!(parse_local_dev_url(candidate), Some((_, _, true))) {
            return Some(candidate.to_string());
        }
        search = &slice[end..];
    }
    None
}

fn is_port_open(host: &str, port: u16) -> bool {
    let timeout = Duration::from_millis(150);
    let check_host = |h: &str| {
        (h, port)
            .to_socket_addrs()
            .ok()
            .into_iter()
            .flatten()
            .any(|addr| TcpStream::connect_timeout(&addr, timeout).is_ok())
    };
    if host.eq_ignore_ascii_case("localhost") || host == "0.0.0.0" {
        check_host("127.0.0.1") || check_host("::1") || check_host(host)
    } else {
        check_host(host)
    }
}

fn detect_dev_command(app_dir: &Path, port: u16) -> Option<String> {
    let (base, dev_script) = detect_package_script(app_dir, "dev")?;
    let lower = dev_script.to_ascii_lowercase();
    let supports_port_flag = (lower.contains("vite")
        || lower.contains("next")
        || lower.contains("nuxt")
        || lower.contains("astro")
        || lower.contains("ng serve"))
        && !lower.contains("--port")
        && !lower.contains(" -p ");

    if supports_port_flag {
        let sep = if base.starts_with("npm ") {
            " -- "
        } else {
            " "
        };
        Some(format!("{base}{sep}--port {port}"))
    } else {
        Some(base)
    }
}

pub(crate) fn ensure_webview_dev_server(
    app_dir: &Path,
    config: &PrismConfig,
) -> Result<Option<DevServerGuard>, String> {
    if config.frontend.mode != FrontendMode::Webview {
        return Ok(None);
    }
    let Some(dev_url) = config.frontend.dev_url.as_deref() else {
        return Ok(None);
    };
    let Some((host, port, _)) = parse_local_dev_url(dev_url) else {
        return Ok(None);
    };
    if is_port_open(&host, port) {
        return Ok(None);
    }
    let Some(command_str) = detect_dev_command(app_dir, port) else {
        return Ok(None);
    };

    println!("[Prism] Dev server not running at {dev_url}. Starting: {command_str}");
    let mut child = shell_command(&command_str)
        .current_dir(app_dir)
        .env("PORT", port.to_string())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| format!("Failed to start dev server '{command_str}': {e}"))?;

    let (tx, rx) = mpsc::channel::<String>();
    if let Some(stdout) = child.stdout.take() {
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                println!("{line}");
                if let Some(url) = extract_local_dev_url(&line) {
                    let _ = tx.send(url);
                }
            }
        });
    }

    let mut target_url = dev_url.trim_end_matches('/').to_string();
    let mut target_host = host;
    let mut target_port = port;
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        while let Ok(detected_url) = rx.try_recv() {
            if let Some((h, p, _)) = parse_local_dev_url(&detected_url) {
                target_url = detected_url;
                target_host = h;
                target_port = p;
            }
        }
        if is_port_open(&target_host, target_port) {
            let resolved_url = if target_url != dev_url.trim_end_matches('/') {
                println!("[Prism] Dev server switched to {target_url}");
                Some(target_url)
            } else {
                println!("[Prism] Dev server is ready at {dev_url}");
                None
            };
            return Ok(Some(DevServerGuard {
                child,
                resolved_url,
            }));
        }
        if let Ok(Some(status)) = child.try_wait() {
            return Err(format!(
                "Dev server '{command_str}' exited early ({status}) before listening on port {target_port}."
            ));
        }
        std::thread::sleep(Duration::from_millis(100));
    }

    let _guard = DevServerGuard {
        child,
        resolved_url: None,
    };
    Err(format!(
        "Timed out waiting for dev server '{command_str}' to listen on {target_url}."
    ))
}

fn has_app_files(dir: &Path) -> bool {
    dir.join("prism.config.json").exists()
        || dir.join("app.ts").exists()
        || dir.join("app.tsx").exists()
        || dir.join("app.js").exists()
}

pub fn resolve_default_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe()
        && let Some(exe_dir) = exe.parent()
    {
        if let Some(contents_dir) = exe_dir.parent() {
            let resources = contents_dir.join("Resources");
            if has_app_files(&resources) {
                return resources;
            }
        }
        if has_app_files(exe_dir) {
            return exe_dir.to_path_buf();
        }
    }

    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

pub fn try_run_embedded() -> Option<Result<(), String>> {
    let exe = std::env::current_exe().ok()?;
    let bundle = read_embedded_bundle(&exe)?;
    let app_config = PrismAppConfig {
        config: bundle.config,
        app_dir: None,
        entry_script: bundle.entry_script,
        entry_path: None,
        entry_module: bundle.entry_module,
        virtual_modules: bundle.modules,
        preload_modules: bundle.preload_modules,
        frontend_assets: bundle.frontend_assets,
        icon_bytes: bundle.icon_bytes,
        hot_reload: false,
    };
    Some(run(app_config))
}

pub fn execute(
    dir: Option<PathBuf>,
    hot_reload: bool,
    dev_url_override: Option<String>,
) -> Result<(), String> {
    let target_dir = dir.unwrap_or_else(resolve_default_dir);
    let mut app_config = PrismAppConfig::from_directory(&target_dir, hot_reload)?;
    if hot_reload && let Ok(true) = generate_project_dts(&target_dir, Some(&app_config.config)) {
        println!("[Prism] Generated tailored prism.d.ts");
    }
    if let Some(url) = dev_url_override {
        app_config.config.frontend.dev_url = Some(url);
    }
    run(app_config)
}

#[cfg(test)]
mod tests {
    use super::{extract_local_dev_url, parse_local_dev_url};

    #[test]
    fn parses_local_dev_urls() {
        assert_eq!(
            parse_local_dev_url("http://localhost:5173"),
            Some(("localhost".to_string(), 5173, true))
        );
        assert_eq!(
            parse_local_dev_url("http://127.0.0.1:3000/app"),
            Some(("127.0.0.1".to_string(), 3000, true))
        );
        assert_eq!(
            parse_local_dev_url("http://[::1]:4321"),
            Some(("::1".to_string(), 4321, true))
        );
        assert_eq!(parse_local_dev_url("https://example.com:3000"), None);
    }

    #[test]
    fn extracts_local_dev_url_with_ansi() {
        assert_eq!(
            extract_local_dev_url("  ➜  Local:   \x1b[32mhttp://localhost:3002/\x1b[0m"),
            Some("http://localhost:3002".to_string())
        );
        assert_eq!(
            extract_local_dev_url("  ➜  Network: http://192.168.1.42:3002/"),
            None
        );
        assert_eq!(
            extract_local_dev_url("Visit http://localhost for docs"),
            None
        );
    }
}
