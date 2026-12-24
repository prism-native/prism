use std::path::PathBuf;
use std::process::Command;

pub fn create_self_signed_certificate(
    output: &std::path::Path,
    subject: &str,
    password: &str,
) -> Result<(), String> {
    let output = std::fs::canonicalize(output.parent().unwrap_or(std::path::Path::new(".")))
        .map_err(|e| format!("Failed to resolve certificate output directory: {e}"))?
        .join(
            output
                .file_name()
                .ok_or("Certificate output must be a file path")?,
        );
    let script = r#"
$rsa = [System.Security.Cryptography.RSA]::Create(3072)
$request = [System.Security.Cryptography.X509Certificates.CertificateRequest]::new(
  $env:PRISM_CERT_SUBJECT,
  $rsa,
  [System.Security.Cryptography.HashAlgorithmName]::SHA256,
  [System.Security.Cryptography.RSASignaturePadding]::Pkcs1
)
$request.CertificateExtensions.Add(
  [System.Security.Cryptography.X509Certificates.X509BasicConstraintsExtension]::new($false, $false, 0, $true)
)
$request.CertificateExtensions.Add(
  [System.Security.Cryptography.X509Certificates.X509KeyUsageExtension]::new(
    [System.Security.Cryptography.X509Certificates.X509KeyUsageFlags]::DigitalSignature,
    $true
  )
)
$oids = [System.Security.Cryptography.OidCollection]::new()
[void]$oids.Add([System.Security.Cryptography.Oid]::new("1.3.6.1.5.5.7.3.3", "Code Signing"))
$request.CertificateExtensions.Add(
  [System.Security.Cryptography.X509Certificates.X509EnhancedKeyUsageExtension]::new($oids, $true)
)
$cert = $request.CreateSelfSigned(
  [DateTimeOffset]::UtcNow.AddMinutes(-5),
  [DateTimeOffset]::UtcNow.AddYears(3)
)
$pfx = $cert.Export(
  [System.Security.Cryptography.X509Certificates.X509ContentType]::Pfx,
  $env:PRISM_CERT_PASSWORD
)
[IO.File]::WriteAllBytes($env:PRISM_CERT_OUTPUT, $pfx)
"#;
    let result = Command::new("pwsh.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("PRISM_CERT_SUBJECT", subject)
        .env("PRISM_CERT_PASSWORD", password)
        .env("PRISM_CERT_OUTPUT", &output)
        .output()
        .map_err(|e| format!("Could not create a self-signed certificate: {e}"))?;
    if !result.status.success() {
        return Err(format!(
            "Certificate creation failed: {}",
            String::from_utf8_lossy(&result.stderr).trim()
        ));
    }
    Ok(())
}

pub fn execute(args: &[String]) -> Result<(), String> {
    if !cfg!(windows) {
        return Err("`prism sign` currently supports Windows Authenticode signing only".into());
    }

    let mut file: Option<PathBuf> = None;
    let mut certificate: Option<PathBuf> = None;
    let mut password_env = "PRISM_SIGNING_PASSWORD".to_string();
    let mut timestamp_url = "http://timestamp.digicert.com".to_string();
    let mut verify = true;
    let mut allow_untrusted = false;
    let mut create_certificate = false;
    let mut subject = "CN=Prism App".to_string();
    let mut print_secret = false;
    let mut secret_name = "PULSE_CODESIGN_PFX_BASE64".to_string();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--certificate" | "--cert" => {
                i += 1;
                certificate = Some(PathBuf::from(
                    args.get(i).ok_or("Missing value for --certificate")?,
                ));
            }
            "--password-env" => {
                i += 1;
                password_env = args
                    .get(i)
                    .ok_or("Missing value for --password-env")?
                    .clone();
            }
            "--timestamp-url" => {
                i += 1;
                timestamp_url = args
                    .get(i)
                    .ok_or("Missing value for --timestamp-url")?
                    .clone();
            }
            "--no-verify" => verify = false,
            "--allow-untrusted" => allow_untrusted = true,
            "--create-certificate" => create_certificate = true,
            "--subject" => {
                i += 1;
                subject = args.get(i).ok_or("Missing value for --subject")?.clone();
            }
            "--print-secret" => print_secret = true,
            "--secret-name" => {
                i += 1;
                secret_name = args
                    .get(i)
                    .ok_or("Missing value for --secret-name")?
                    .clone();
            }
            value if !value.starts_with("--") && file.is_none() => {
                file = Some(PathBuf::from(value))
            }
            value => return Err(format!("Unknown sign argument: {value}")),
        }
        i += 1;
    }

    if create_certificate {
        let output = certificate.or(file).ok_or(
            "Usage: prism sign --create-certificate --certificate <output.pfx> --password-env <name>",
        )?;
        let password = std::env::var(&password_env).map_err(|_| {
            format!("Set the certificate password in the {password_env} environment variable")
        })?;
        create_self_signed_certificate(&output, &subject, &password)?;
        println!("Created {}.", output.display());
        if print_secret {
            let encoded = base64::Engine::encode(
                &base64::engine::general_purpose::STANDARD,
                std::fs::read(&output).map_err(|e| format!("Failed to read certificate: {e}"))?,
            );
            println!("{secret_name}={encoded}");
        }
        return Ok(());
    }

    let file = file.ok_or("Usage: prism sign <file> --certificate <file.pfx>")?;
    let certificate = certificate.ok_or("Missing --certificate <file.pfx>")?;
    if !file.is_file() {
        return Err(format!("File does not exist: {}", file.display()));
    }
    if !certificate.is_file() {
        return Err(format!(
            "Certificate does not exist: {}",
            certificate.display()
        ));
    }

    let password = std::env::var(&password_env).ok();
    let mut sign_args = vec![
        "sign".to_string(),
        "/fd".to_string(),
        "SHA256".to_string(),
        "/f".to_string(),
        certificate.display().to_string(),
        "/tr".to_string(),
        timestamp_url,
        "/td".to_string(),
        "SHA256".to_string(),
    ];
    if let Some(password) = password {
        sign_args.extend(["/p".to_string(), password]);
    }
    sign_args.push(file.display().to_string());

    let signtool = find_signtool()?;
    let sign = Command::new(&signtool)
        .args(&sign_args)
        .output()
        .map_err(|e| format!("Could not run {}: {e}", signtool.display()))?;
    if !sign.status.success() {
        return Err(format!(
            "Authenticode signing failed: {}",
            String::from_utf8_lossy(&sign.stderr).trim()
        ));
    }

    if verify {
        let verified = Command::new(&signtool)
            .args(["verify", "/pa", "/all", &file.display().to_string()])
            .output()
            .map_err(|e| {
                format!(
                    "Could not verify the signature with {}: {e}",
                    signtool.display()
                )
            })?;
        if !verified.status.success() {
            let error = String::from_utf8_lossy(&verified.stderr).trim().to_string();
            if allow_untrusted && is_untrusted_certificate_error(&error) {
                eprintln!(
                    "Warning: Authenticode signature is valid, but its self-signed certificate is not trusted by this machine."
                );
            } else {
                return Err(format!(
                    "Signature was created but verification failed: {error}"
                ));
            }
        }
    }

    println!("Signed {} with Authenticode.", file.display());
    Ok(())
}

fn is_untrusted_certificate_error(error: &str) -> bool {
    let lower = error.to_ascii_lowercase();
    lower.contains("certificate chain")
        && (lower.contains("not trusted") || lower.contains("untrusted"))
}

fn find_signtool() -> Result<PathBuf, String> {
    if let Ok(path) = which_signtool() {
        return Ok(path);
    }

    let mut roots = Vec::new();
    for variable in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Ok(value) = std::env::var(variable) {
            roots.push(PathBuf::from(value).join("Windows Kits\\10\\bin"));
        }
    }
    if let Ok(value) = std::env::var("WindowsSdkDir") {
        roots.push(PathBuf::from(value).join("bin"));
    }

    let mut candidates = Vec::new();
    for root in roots {
        let Ok(entries) = std::fs::read_dir(root) else {
            continue;
        };
        for entry in entries.flatten() {
            let candidate = entry.path().join("x64\\signtool.exe");
            if candidate.is_file() {
                candidates.push(candidate);
            }
        }
    }
    candidates.sort();
    candidates.pop().ok_or_else(|| {
        "Could not find signtool.exe. Install the Windows SDK or add its x64 bin directory to PATH."
            .into()
    })
}

fn which_signtool() -> Result<PathBuf, String> {
    let output = Command::new("where.exe")
        .arg("signtool.exe")
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err("signtool.exe is not on PATH".into());
    }
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(PathBuf::from)
        .find(|path| path.is_file())
        .ok_or_else(|| "where.exe returned no usable signtool.exe".into())
}
