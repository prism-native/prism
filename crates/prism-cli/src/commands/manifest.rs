use base64::Engine;
use ed25519_dalek::{Signer, SigningKey};
use std::path::PathBuf;

pub fn execute(args: &[String]) -> Result<(), String> {
    let payload = args
        .first()
        .map(PathBuf::from)
        .ok_or("Usage: prism sign-manifest <payload.json> --key <private.pem>")?;
    let mut key_path = None;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--key" => {
                i += 1;
                key_path = Some(PathBuf::from(args.get(i).ok_or("Missing value for --key")?));
            }
            value => return Err(format!("Unknown sign-manifest argument: {value}")),
        }
        i += 1;
    }
    let key_path = key_path.ok_or("Missing --key <private.pem>")?;
    let payload = std::fs::read(&payload).map_err(|e| format!("Failed to read payload: {e}"))?;
    let pem = std::fs::read_to_string(&key_path)
        .map_err(|e| format!("Failed to read signing key {}: {e}", key_path.display()))?;
    let der = decode_pem_private_key(&pem)?;
    let seed: [u8; 32] = der[16..48]
        .try_into()
        .map_err(|_| "Invalid Ed25519 private key length".to_string())?;
    let signature = SigningKey::from_bytes(&seed).sign(&payload);
    println!(
        "{}",
        base64::engine::general_purpose::STANDARD.encode(signature.to_bytes())
    );
    Ok(())
}

fn decode_pem_private_key(pem: &str) -> Result<Vec<u8>, String> {
    let body = pem
        .lines()
        .filter(|line| !line.starts_with("-----"))
        .collect::<String>();
    let der = base64::engine::general_purpose::STANDARD
        .decode(body)
        .map_err(|e| format!("Invalid private-key PEM: {e}"))?;
    let expected_prefix = [
        0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04,
        0x20,
    ];
    if der.len() != 48 || der[..16] != expected_prefix {
        return Err("Unsupported private key: expected an Ed25519 PKCS#8 PEM".into());
    }
    Ok(der)
}
