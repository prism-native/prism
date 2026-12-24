use std::path::PathBuf;
use std::process::Command;

pub fn execute(args: &[String]) -> Result<(), String> {
    if !cfg!(windows) {
        return Err("`prism sign` currently supports Windows Authenticode signing only".into());
    }

    let mut file: Option<PathBuf> = None;
    let mut certificate: Option<PathBuf> = None;
    let mut password_env = "PRISM_SIGNING_PASSWORD".to_string();
    let mut timestamp_url = "http://timestamp.digicert.com".to_string();
    let mut verify = true;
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
        let output = std::fs::canonicalize(output.parent().unwrap_or(std::path::Path::new(".")))
            .map_err(|e| format!("Failed to resolve certificate output directory: {e}"))?
            .join(
                output
                    .file_name()
                    .ok_or("Certificate output must be a file path")?,
            );
        let script = r#"
$cert = New-SelfSignedCertificate -Type CodeSigningCert -Subject $env:PRISM_CERT_SUBJECT -CertStoreLocation Cert:\CurrentUser\My
$password = ConvertTo-SecureString $env:PRISM_CERT_PASSWORD -AsPlainText -Force
Export-PfxCertificate -Cert $cert -FilePath $env:PRISM_CERT_OUTPUT -Password $password | Out-Null
"#;
        let result = Command::new("powershell.exe")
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

    let sign = Command::new("signtool.exe")
        .args(&sign_args)
        .output()
        .map_err(|e| format!("Could not run signtool.exe. Install the Windows SDK and ensure signtool is on PATH: {e}"))?;
    if !sign.status.success() {
        return Err(format!(
            "Authenticode signing failed: {}",
            String::from_utf8_lossy(&sign.stderr).trim()
        ));
    }

    if verify {
        let verified = Command::new("signtool.exe")
            .args(["verify", "/pa", "/all", &file.display().to_string()])
            .output()
            .map_err(|e| format!("Could not verify the signature with signtool.exe: {e}"))?;
        if !verified.status.success() {
            return Err(format!(
                "Signature was created but verification failed: {}",
                String::from_utf8_lossy(&verified.stderr).trim()
            ));
        }
    }

    println!("Signed {} with Authenticode.", file.display());
    Ok(())
}
