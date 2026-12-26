use std::borrow::Cow;
use std::sync::{Arc, Mutex};

use rquickjs::Ctx;

use crate::SharedState;

pub fn register(ctx: &Ctx<'_>, state: &Arc<Mutex<SharedState>>) -> Result<(), String> {
    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_env_os", move || -> String {
            if !s.lock().unwrap().permissions.env {
                return String::new();
            }
            std::env::consts::OS.to_string()
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_env_get", move |name: String| -> String {
            if !s.lock().unwrap().permissions.env {
                return String::new();
            }
            std::env::var(name).unwrap_or_default()
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_env_args", move || -> String {
            if !s.lock().unwrap().permissions.env {
                return "[]".to_string();
            }
            serde_json::to_string(&std::env::args().collect::<Vec<_>>())
                .unwrap_or_else(|_| "[]".to_string())
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_env_cwd", move || -> String {
            if !s.lock().unwrap().permissions.env {
                return String::new();
            }
            std::env::current_dir()
                .map(|path| path.display().to_string())
                .unwrap_or_default()
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_env_arch", move || -> String {
            if !s.lock().unwrap().permissions.env {
                return String::new();
            }
            std::env::consts::ARCH.to_string()
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_env_hostname", move || -> String {
            if !s.lock().unwrap().permissions.env {
                return String::new();
            }
            std::env::var("COMPUTERNAME")
                .or_else(|_| std::env::var("HOSTNAME"))
                .unwrap_or_default()
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_env_family", move || -> String {
            if !s.lock().unwrap().permissions.env {
                return String::new();
            }
            std::env::consts::FAMILY.to_string()
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_env_locale", move || -> String {
            if !s.lock().unwrap().permissions.env {
                return "en-US".to_string();
            }
            std::env::var("LC_ALL")
                .or_else(|_| std::env::var("LANG"))
                .map(|v| v.split('.').next().unwrap_or("en-US").replace('_', "-"))
                .unwrap_or_else(|_| "en-US".to_string())
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_env_cpus", move || -> f64 {
            if !s.lock().unwrap().permissions.env {
                return 1.0;
            }
            std::thread::available_parallelism()
                .map(|n| n.get() as f64)
                .unwrap_or(1.0)
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_app_version", move || -> String {
            s.lock().unwrap().app_version.clone()
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_permissions", move || -> String {
            serde_json::to_string(&s.lock().unwrap().permissions)
                .unwrap_or_else(|_| "{}".to_string())
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_clipboard_read", move || -> String {
            if !s.lock().unwrap().permissions.clipboard {
                return String::new();
            }
            arboard::Clipboard::new()
                .and_then(|mut cb| cb.get_text())
                .unwrap_or_default()
        });
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_clipboard_write",
            move |text: String| -> bool {
                if !s.lock().unwrap().permissions.clipboard {
                    return false;
                }
                arboard::Clipboard::new()
                    .and_then(|mut cb| cb.set_text(text))
                    .is_ok()
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_clipboard_clear", move || -> bool {
            if !s.lock().unwrap().permissions.clipboard {
                return false;
            }
            arboard::Clipboard::new()
                .and_then(|mut clipboard| clipboard.clear())
                .is_ok()
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_clipboard_read_image", move || -> String {
            if !s.lock().unwrap().permissions.clipboard {
                return String::new();
            }
            let Ok(mut clipboard) = arboard::Clipboard::new() else {
                return String::new();
            };
            let Ok(image) = clipboard.get_image() else {
                return String::new();
            };
            let mut png = Vec::new();
            let encoder = image::codecs::png::PngEncoder::new(&mut png);
            if image::ImageEncoder::write_image(
                encoder,
                &image.bytes,
                image.width as u32,
                image.height as u32,
                image::ExtendedColorType::Rgba8,
            )
            .is_err()
            {
                return String::new();
            }
            super::fs::encode_bytes(&png)
        });
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_clipboard_write_image",
            move |png_b64: String| -> bool {
                if !s.lock().unwrap().permissions.clipboard {
                    return false;
                }
                let Ok(bytes) = super::fs::decode_bytes(&png_b64) else {
                    return false;
                };
                let Ok(decoded) = image::load_from_memory(&bytes) else {
                    return false;
                };
                let rgba = decoded.to_rgba8();
                arboard::Clipboard::new()
                    .and_then(|mut clipboard| {
                        clipboard.set_image(arboard::ImageData {
                            width: rgba.width() as usize,
                            height: rgba.height() as usize,
                            bytes: Cow::Owned(rgba.into_raw()),
                        })
                    })
                    .is_ok()
            }
        );
    }

    Ok(())
}
