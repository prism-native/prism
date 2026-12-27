use base64::Engine;
use ed25519_dalek::SigningKey;
use rand_core::{OsRng, RngCore};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const ED25519_OID: [u8; 5] = [0x06, 0x03, 0x2b, 0x65, 0x70];

#[derive(Default)]
struct GeneratedSecrets {
    update_private: Option<PathBuf>,
    update_public: Option<String>,
    code_signing_password: Option<String>,
    code_signing_pfx: Option<String>,
}

pub fn execute(args: &[String]) -> Result<(), String> {
    let mut output_dir = PathBuf::from(".");
    let mut force = false;
    let mut selected_update = false;
    let mut selected_code_signing = false;
    let mut github_requested = false;
    let mut github_repo: Option<String> = None;
    let mut interactive = true;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--output-dir" => {
                i += 1;
                output_dir = PathBuf::from(args.get(i).ok_or("Missing value for --output-dir")?);
            }
            "--force" => force = true,
            "--github" => {
                github_requested = true;
                if let Some(next) = args.get(i + 1).filter(|value| !value.starts_with("--")) {
                    github_repo = Some(next.clone());
                    i += 1;
                }
            }
            "--update" => {
                selected_update = true;
                interactive = false;
            }
            "--code-signing" => {
                selected_code_signing = true;
                interactive = false;
            }
            "--all" => {
                selected_update = true;
                selected_code_signing = true;
                interactive = false;
            }
            "--interactive" => interactive = true,
            value => return Err(format!("Unknown keys argument: {value}")),
        }
        i += 1;
    }

    if interactive {
        let selection = prompt(
            "Select what to generate (comma-separated numbers, e.g. 1,2):\n  1) Update signing keys (Ed25519 PEM + public key)\n  2) Windows code-signing certificate (PFX)\nChoice: ",
        )?;
        for value in selection.split(',').map(str::trim) {
            match value {
                "1" => selected_update = true,
                "2" => selected_code_signing = true,
                "" => {}
                _ => return Err(format!("Unknown selection: {value}")),
            }
        }
    }

    if !selected_update && !selected_code_signing {
        return Err("Select at least one key type".into());
    }
    std::fs::create_dir_all(&output_dir)
        .map_err(|e| format!("Failed to create {}: {e}", output_dir.display()))?;

    let mut generated = GeneratedSecrets::default();
    if selected_update {
        let (private, public) = generate_update_keys(&output_dir, force)?;
        generated.update_private = Some(private);
        generated.update_public = Some(public);
    }
    if selected_code_signing {
        let (password, pfx) = generate_code_signing_certificate(&output_dir, force)?;
        generated.code_signing_password = Some(password);
        generated.code_signing_pfx = Some(pfx);
    }
    if github_requested {
        let repo = github_repo.unwrap_or(current_github_repo()?);
        publish_secrets(&generated, &repo)?;
    }
    Ok(())
}

fn current_github_repo() -> Result<String, String> {
    let output = Command::new("git")
        .args(["config", "--get", "remote.origin.url"])
        .output()
        .map_err(|e| format!("Could not read the current Git repository remote: {e}"))?;
    if !output.status.success() {
        return Err(
            "No GitHub repository was supplied and the current directory has no origin remote. Use --github owner/repository."
                .into(),
        );
    }
    let remote = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let without_suffix = remote.trim_end_matches(".git");
    let path = without_suffix
        .strip_prefix("https://github.com/")
        .or_else(|| without_suffix.strip_prefix("http://github.com/"))
        .or_else(|| without_suffix.strip_prefix("git@github.com:"))
        .ok_or_else(|| format!("Current origin is not a GitHub repository: {remote}"))?;
    if path.split('/').count() != 2 || path.starts_with('/') || path.ends_with('/') {
        return Err(format!(
            "Could not parse GitHub repository from origin: {remote}"
        ));
    }
    Ok(path.to_string())
}

fn generate_update_keys(output_dir: &Path, force: bool) -> Result<(PathBuf, String), String> {
    let private_path = output_dir.join("pulse-update-private.pem");
    let public_path = output_dir.join("pulse-update-public.der");
    if !force && (private_path.exists() || public_path.exists()) {
        return Err(format!(
            "Update key files already exist in {}. Use --force only if you intend to replace them.",
            output_dir.display()
        ));
    }

    let mut seed = [0u8; 32];
    OsRng.fill_bytes(&mut seed);
    let signing_key = SigningKey::from_bytes(&seed);
    std::fs::write(
        &private_path,
        pem("PRIVATE KEY", &private_key_der(&signing_key.to_bytes())),
    )
    .map_err(|e| format!("Failed to write {}: {e}", private_path.display()))?;
    std::fs::write(
        &public_path,
        public_key_der(&signing_key.verifying_key().to_bytes()),
    )
    .map_err(|e| format!("Failed to write {}: {e}", public_path.display()))?;

    let public_key =
        base64::engine::general_purpose::STANDARD.encode(signing_key.verifying_key().to_bytes());
    println!("Created {}", private_path.display());
    println!("Created {}", public_path.display());
    println!("PULSE_UPDATE_PUBLIC_KEY={public_key}");
    println!("Use the private PEM file contents for PULSE_UPDATE_SIGNING_KEY.");
    Ok((private_path, public_key))
}

fn generate_code_signing_certificate(
    output_dir: &Path,
    force: bool,
) -> Result<(String, String), String> {
    if !cfg!(windows) {
        return Err(
            "Windows code-signing certificate generation is only supported on Windows".into(),
        );
    }
    let path = output_dir.join("pulse-code-signing.pfx");
    if path.exists() && !force {
        return Err(format!(
            "{} already exists. Use --force only if you intend to replace it.",
            path.display()
        ));
    }
    let mut password_bytes = [0_u8; 32];
    OsRng.fill_bytes(&mut password_bytes);
    let password = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(password_bytes);
    super::sign::create_self_signed_certificate(&path, "CN=Prism App", &password)?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(
        std::fs::read(&path).map_err(|e| format!("Failed to read {}: {e}", path.display()))?,
    );
    println!("Created {}", path.display());
    println!("PULSE_CODESIGN_PASSWORD={password}");
    println!("PULSE_CODESIGN_PFX_BASE64={encoded}");
    Ok((password, encoded))
}

fn publish_secrets(generated: &GeneratedSecrets, repo: &str) -> Result<(), String> {
    if !repo.contains('/') || repo.starts_with('/') || repo.ends_with('/') {
        return Err("--github must be an owner/repository value".into());
    }
    let mut uploaded = Vec::new();
    if let (Some(path), Some(public_key)) = (&generated.update_private, &generated.update_public) {
        let private = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
        set_github_secret("PULSE_UPDATE_SIGNING_KEY", &private, repo)?;
        set_github_secret("PULSE_UPDATE_PUBLIC_KEY", public_key, repo)?;
        uploaded.extend(["PULSE_UPDATE_SIGNING_KEY", "PULSE_UPDATE_PUBLIC_KEY"]);
    }
    if let (Some(password), Some(pfx)) = (
        &generated.code_signing_password,
        &generated.code_signing_pfx,
    ) {
        set_github_secret("PULSE_CODESIGN_PASSWORD", password, repo)?;
        set_github_secret("PULSE_CODESIGN_PFX_BASE64", pfx, repo)?;
        uploaded.extend(["PULSE_CODESIGN_PASSWORD", "PULSE_CODESIGN_PFX_BASE64"]);
    }
    if uploaded.is_empty() {
        return Err(format!(
            "No generated secrets are available to upload to {repo}"
        ));
    }
    println!(
        "Uploaded {} to GitHub repository {repo}.",
        uploaded.join(", ")
    );
    Ok(())
}

fn set_github_secret(name: &str, value: &str, repo: &str) -> Result<(), String> {
    let mut child = Command::new("gh")
        .args(["secret", "set", name, "--repo", repo])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Could not run gh. Install GitHub CLI and run gh auth login: {e}"))?;
    let mut input = child.stdin.take().ok_or("Could not open gh input")?;
    input
        .write_all(value.as_bytes())
        .map_err(|e| format!("Could not send {name} to gh: {e}"))?;
    drop(input);
    let result = child
        .wait_with_output()
        .map_err(|e| format!("Could not wait for gh while setting {name}: {e}"))?;
    if !result.status.success() {
        return Err(format!(
            "gh failed while setting {name}: {}",
            String::from_utf8_lossy(&result.stderr).trim()
        ));
    }
    Ok(())
}

fn prompt(message: &str) -> Result<String, String> {
    print!("{message}");
    io::stdout()
        .flush()
        .map_err(|e| format!("Failed to prompt: {e}"))?;
    let mut value = String::new();
    io::stdin()
        .read_line(&mut value)
        .map_err(|e| format!("Failed to read selection: {e}"))?;
    Ok(value)
}

fn private_key_der(seed: &[u8; 32]) -> Vec<u8> {
    let mut der = vec![
        0x30,
        0x2e,
        0x02,
        0x01,
        0x00,
        0x30,
        0x05,
        ED25519_OID[0],
        ED25519_OID[1],
        ED25519_OID[2],
        ED25519_OID[3],
        ED25519_OID[4],
        0x04,
        0x22,
        0x04,
        0x20,
    ];
    der.extend_from_slice(seed);
    der
}

fn public_key_der(public_key: &[u8; 32]) -> Vec<u8> {
    let mut der = vec![
        0x30,
        0x2a,
        0x30,
        0x05,
        ED25519_OID[0],
        ED25519_OID[1],
        ED25519_OID[2],
        ED25519_OID[3],
        ED25519_OID[4],
        0x03,
        0x21,
        0x00,
    ];
    der.extend_from_slice(public_key);
    der
}

fn pem(label: &str, der: &[u8]) -> String {
    let encoded = base64::engine::general_purpose::STANDARD.encode(der);
    let lines = encoded
        .as_bytes()
        .chunks(64)
        .map(|line| std::str::from_utf8(line).expect("base64 is ASCII"))
        .collect::<Vec<_>>()
        .join("\n");
    format!("-----BEGIN {label}-----\n{lines}\n-----END {label}-----\n")
}
