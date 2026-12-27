mod commands;
mod runtime_select;

use std::path::PathBuf;

fn print_help() {
    println!(concat!(
        "Prism Standalone Desktop Runtime (v",
        env!("CARGO_PKG_VERSION"),
        ")\n\n",
        r#"

USAGE:
  prism                              Run the app in the current dir, beside binary, or macOS .app Resources
  prism run [dir]                    Run a Prism app directory containing prism.config.json / app.ts
  prism dev [dir]                    Run with live hot-reload when the entry TS/JS file changes
  prism init <dir>                   Scaffold a new standalone Prism TypeScript app
  prism setup [dir] [options]        Generate prism.config.json in an existing Vite/React/Vue app
  prism doctor [dir] [--fix]         Check and repair Prism app alignment
  prism upgrade [options]            Download and install the latest Prism runtime release
  prism release [dir] [options]      Bump, commit, and publish an app release
  prism keys [options]               Interactively generate signing secrets
  prism sign-manifest <payload>      Sign an update manifest payload with Ed25519
  prism sign <file> [options]        Sign a Windows executable with Authenticode
  prism build [dir] [options]        Package a standalone distributable app bundle
  prism clean [dir]                  Remove generated build, package, and docs outputs
  prism test [dir|file]              Run headless UI layout & interaction tests
  prism --help                       Show this help message

SETUP OPTIONS:
  --webview                          Force WebView config even if no framework is detected
  --dev-url <url>                    Override detected dev server URL
  --build-dir <dir>                  Override detected build output directory
  --force                            Overwrite existing prism.config.json

DOCTOR OPTIONS:
  --fix                              Create missing prism.d.ts and tsconfig.json

UPGRADE OPTIONS:
  --version <vX.Y.Z>                 Install a specific Prism release tag
  --webview                          Also download/update the WebView (wry) runtime
  --force                            Reinstall even if already on the latest version or in workspace

RELEASE OPTIONS:
  --bump <patch|minor|major>         Bump the app version (default: patch)
  --version <x.y.z>                  Set an exact app version
  --tag                              Also create and push a v<version> Git tag

KEY OPTIONS:
  --output-dir <dir>                 Directory for key files (defaults to current directory)
  --update                           Generate update-manifest signing keys
  --code-signing                     Generate a Windows code-signing PFX
  --all                              Generate both signing systems
  --github [owner/repository]        Upload with gh (defaults to current origin)
  --force                            Replace existing key files

SIGN OPTIONS:
  --certificate <file.pfx>           Authenticode PFX certificate
  --create-certificate               Create a self-signed PFX instead of signing
  --subject <name>                   Certificate subject (with --create-certificate)
  --print-secret                     Print the Base64 GitHub secret value
  --secret-name <name>               Secret name for --print-secret
  --password-env <name>              Environment variable containing the PFX password
  --timestamp-url <url>              RFC 3161 timestamp server
  --allow-untrusted                  Accept a valid self-signed certificate chain
  --no-verify                        Skip post-signature verification

BUILD OPTIONS:
  --single-file                      Embed config + script into one self-contained executable
  --compress                         Pack the runtime with UPX (needs `upx` on PATH; ~50% smaller)
  --installer                        Generate platform installer (NSIS / DMG / AppDir + .deb)
  --target <windows|macos|linux>     Target bundle format (defaults to current OS)
  --runtime <path>                   Prebuilt prism runtime binary to bundle (defaults to current exe)
  --out <dir>                        Output directory (defaults to <dir>/dist)
"#
    ));
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    // If launched with no CLI args and this binary contains an embedded PRISMAPP bundle, boot it directly!
    if args.is_empty()
        && let Some(res) = commands::run::try_run_embedded()
    {
        if let Err(err) = res {
            eprintln!("Prism error: {err}");
            std::process::exit(1);
        }
        return;
    }

    let result = match args.first().map(String::as_str) {
        Some("-h" | "--help") => {
            print_help();
            Ok(())
        }
        Some("init") => {
            let target = args
                .get(1)
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("my-prism-app"));
            commands::init::execute(&target)
        }
        Some("setup") => commands::setup::execute(&args[1..]),
        Some("doctor") => commands::doctor::execute(&args[1..]),
        Some("upgrade") => commands::upgrade::execute(&args[1..]),
        Some("release") => commands::release::execute(&args[1..]),
        Some("keys") => commands::keys::execute(&args[1..]),
        Some("sign-manifest") => commands::manifest::execute(&args[1..]),
        Some("sign") => commands::sign::execute(&args[1..]),
        Some("build") => commands::build::execute(&args[1..]),
        Some("clean") => commands::clean::execute(args.get(1).map(PathBuf::from)),
        Some("test") => commands::test::execute(args.get(1).map(PathBuf::from)),
        Some("dev") => {
            let dir = args.get(1).map(PathBuf::from);
            let target = dir
                .clone()
                .unwrap_or_else(commands::run::resolve_default_dir);
            let dev_server = prism_core::PrismConfig::load_from_dir(&target)
                .ok()
                .and_then(|cfg| commands::run::ensure_webview_dev_server(&target, &cfg).transpose())
                .transpose();
            match dev_server {
                Err(err) => Err(err),
                Ok(_guard) => {
                    let dev_url_override = _guard.as_ref().and_then(|g| g.resolved_url.clone());
                    if let Some(res) = runtime_select::maybe_delegate_for_run(
                        &target,
                        &args,
                        dev_url_override.as_deref(),
                    ) {
                        res
                    } else {
                        commands::run::execute(dir, true, dev_url_override)
                    }
                }
            }
        }
        Some("run") => {
            let dir = args.get(1).map(PathBuf::from);
            let target = dir
                .clone()
                .unwrap_or_else(commands::run::resolve_default_dir);
            if let Some(res) = runtime_select::maybe_delegate_for_run(&target, &args, None) {
                res
            } else {
                commands::run::execute(dir, false, None)
            }
        }
        Some(dir_arg) => {
            let dir = PathBuf::from(dir_arg);
            if let Some(res) = runtime_select::maybe_delegate_for_run(&dir, &args, None) {
                res
            } else {
                commands::run::execute(Some(dir), false, None)
            }
        }
        None => {
            let target = commands::run::resolve_default_dir();
            if let Some(res) = runtime_select::maybe_delegate_for_run(&target, &args, None) {
                res
            } else {
                commands::run::execute(None, false, None)
            }
        }
    };

    if let Err(err) = result {
        eprintln!("Prism error: {err}");
        std::process::exit(1);
    }
}
