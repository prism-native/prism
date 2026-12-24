use base64::Engine;
use ed25519_dalek::SigningKey;
use rand_core::OsRng;
use std::path::PathBuf;

const ED25519_OID: [u8; 5] = [0x06, 0x03, 0x2b, 0x65, 0x70];

pub fn execute(args: &[String]) -> Result<(), String> {
    let mut output_dir = PathBuf::from(".");
    let mut force = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--output-dir" | "--out" => {
                i += 1;
                output_dir = PathBuf::from(args.get(i).ok_or("Missing value for --output-dir")?);
            }
            "--force" => force = true,
            value => return Err(format!("Unknown keys argument: {value}")),
        }
        i += 1;
    }

    std::fs::create_dir_all(&output_dir)
        .map_err(|e| format!("Failed to create {}: {e}", output_dir.display()))?;
    let private_path = output_dir.join("pulse-update-private.pem");
    let public_path = output_dir.join("pulse-update-public.der");
    if !force && (private_path.exists() || public_path.exists()) {
        return Err(format!(
            "Key files already exist in {}. Use --force only if you intend to replace them.",
            output_dir.display()
        ));
    }

    let signing_key = SigningKey::generate(&mut OsRng);
    let private_der = private_key_der(&signing_key.to_bytes());
    let public_der = public_key_der(&signing_key.verifying_key().to_bytes());
    std::fs::write(&private_path, pem("PRIVATE KEY", &private_der))
        .map_err(|e| format!("Failed to write {}: {e}", private_path.display()))?;
    std::fs::write(&public_path, &public_der)
        .map_err(|e| format!("Failed to write {}: {e}", public_path.display()))?;

    let public_key =
        base64::engine::general_purpose::STANDARD.encode(signing_key.verifying_key().to_bytes());
    println!("Created {}", private_path.display());
    println!("Created {}", public_path.display());
    println!("PULSE_UPDATE_PUBLIC_KEY={public_key}");
    println!(
        "Use the private PEM file contents for PULSE_UPDATE_SIGNING_KEY; never commit that file."
    );
    Ok(())
}

fn private_key_der(seed: &[u8; 32]) -> Vec<u8> {
    let mut der = vec![
        0x30,
        0x2e,
        0x02,
        0x01,
        0x00,
        0x30,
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
