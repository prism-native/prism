use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::PrismConfig;

pub const BUNDLE_MAGIC: &[u8; 8] = b"PRISMAPP";
const FOOTER_LEN: u64 = 16; // 8-byte u64 payload length + 8-byte magic

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddedAppBundle {
    pub config: PrismConfig,
    pub entry_script: String,
    #[serde(default)]
    pub entry_module: Option<String>,
    #[serde(default)]
    pub modules: HashMap<String, String>,
    #[serde(default)]
    pub preload_modules: Vec<String>,
    #[serde(default)]
    pub frontend_assets: HashMap<String, Vec<u8>>,
    #[serde(default)]
    pub icon_bytes: Option<Vec<u8>>,
    /// Runtime payload used only by the standalone Windows installer bootstrapper.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installer_runtime_bytes: Option<Vec<u8>>,
    /// Additional files copied by the standalone installer.
    #[serde(default)]
    pub installer_assets: HashMap<String, Vec<u8>>,
}

/// Reads an embedded Prism app bundle appended to the end of an executable, if present.
pub fn read_embedded_bundle(exe_path: &Path) -> Option<EmbeddedAppBundle> {
    let mut file = File::open(exe_path).ok()?;
    let file_len = file.metadata().ok()?.len();
    if file_len < FOOTER_LEN {
        return None;
    }

    file.seek(SeekFrom::End(-(FOOTER_LEN as i64))).ok()?;
    let mut footer = [0u8; 16];
    file.read_exact(&mut footer).ok()?;

    if &footer[8..16] != BUNDLE_MAGIC {
        return None;
    }

    let payload_len = u64::from_le_bytes(footer[0..8].try_into().ok()?);
    if payload_len == 0 || payload_len + FOOTER_LEN > file_len {
        return None;
    }

    let payload_offset = file_len - FOOTER_LEN - payload_len;
    file.seek(SeekFrom::Start(payload_offset)).ok()?;

    let mut payload = vec![0u8; payload_len as usize];
    file.read_exact(&mut payload).ok()?;

    serde_json::from_slice(&payload).ok()
}

/// Returns the raw runtime executable bytes of `exe_path` with any trailing `PRISMAPP` bundle stripped.
pub fn extract_clean_runtime_bytes(exe_path: &Path) -> Result<Vec<u8>, String> {
    let bytes = std::fs::read(exe_path)
        .map_err(|e| format!("Failed to read runtime {}: {e}", exe_path.display()))?;
    let total = bytes.len();
    let footer_usize = FOOTER_LEN as usize;
    if total >= footer_usize
        && &bytes[total - 8..total] == BUNDLE_MAGIC
        && let Ok(len_arr) = bytes[total - 16..total - 8].try_into()
    {
        let payload_len = u64::from_le_bytes(len_arr) as usize;
        if payload_len > 0 && payload_len + footer_usize <= total {
            return Ok(bytes[..total - footer_usize - payload_len].to_vec());
        }
    }
    Ok(bytes)
}

/// Writes a self-contained single-file executable from raw runtime bytes and an `EmbeddedAppBundle`.
pub fn write_single_file_from_bytes(
    runtime_bytes: &[u8],
    out_exe: &Path,
    bundle: &EmbeddedAppBundle,
) -> Result<(), String> {
    let payload = serde_json::to_vec(bundle)
        .map_err(|e| format!("Failed to serialize embedded app bundle: {e}"))?;
    if let Some(parent) = out_exe.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create {}: {e}", parent.display()))?;
    }
    let mut file = File::create(out_exe)
        .map_err(|e| format!("Failed to create {}: {e}", out_exe.display()))?;
    file.write_all(runtime_bytes)
        .map_err(|e| format!("Failed to write runtime bytes: {e}"))?;
    file.write_all(&payload)
        .map_err(|e| format!("Failed to write bundle payload: {e}"))?;
    file.write_all(&(payload.len() as u64).to_le_bytes())
        .map_err(|e| format!("Failed to write bundle length: {e}"))?;
    file.write_all(BUNDLE_MAGIC)
        .map_err(|e| format!("Failed to write bundle magic: {e}"))?;
    file.flush()
        .map_err(|e| format!("Failed to flush output binary: {e}"))?;
    Ok(())
}

/// Writes a self-contained single-file executable by copying `runtime_bin` and appending `bundle`.
pub fn write_single_file_executable(
    runtime_bin: &Path,
    out_exe: &Path,
    bundle: &EmbeddedAppBundle,
) -> Result<(), String> {
    let payload = serde_json::to_vec(bundle)
        .map_err(|e| format!("Failed to serialize embedded app bundle: {e}"))?;

    if let Some(parent) = out_exe.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create {}: {e}", parent.display()))?;
    }

    std::fs::copy(runtime_bin, out_exe).map_err(|e| {
        format!(
            "Failed to copy runtime {} -> {}: {e}",
            runtime_bin.display(),
            out_exe.display()
        )
    })?;

    let mut file = OpenOptions::new()
        .append(true)
        .open(out_exe)
        .map_err(|e| format!("Failed to open {} for appending: {e}", out_exe.display()))?;

    file.write_all(&payload)
        .map_err(|e| format!("Failed to write bundle payload: {e}"))?;
    file.write_all(&(payload.len() as u64).to_le_bytes())
        .map_err(|e| format!("Failed to write bundle length: {e}"))?;
    file.write_all(BUNDLE_MAGIC)
        .map_err(|e| format!("Failed to write bundle magic: {e}"))?;
    file.flush()
        .map_err(|e| format!("Failed to flush output binary: {e}"))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_embedded_bundle() {
        let tmp =
            std::env::temp_dir().join(format!("prism-bundle-test-{}.bin", std::process::id()));
        let out = std::env::temp_dir().join(format!("prism-bundle-out-{}.bin", std::process::id()));
        std::fs::write(&tmp, b"FAKE_EXECUTABLE_HEADER_BYTES").unwrap();

        let bundle = EmbeddedAppBundle {
            config: PrismConfig::default(),
            entry_script: "console.log('embedded!');".to_string(),
            entry_module: Some("/__prism__/r0/app.ts".to_string()),
            modules: HashMap::from([(
                "/__prism__/r0/app.ts".to_string(),
                "console.log('embedded!');".to_string(),
            )]),
            preload_modules: Vec::new(),
            frontend_assets: HashMap::new(),
            icon_bytes: None,
            installer_runtime_bytes: None,
            installer_assets: HashMap::new(),
        };

        write_single_file_executable(&tmp, &out, &bundle).unwrap();
        let read_back = read_embedded_bundle(&out).expect("bundle should be readable");
        assert_eq!(read_back.entry_script, bundle.entry_script);
        assert_eq!(read_back.config.name, bundle.config.name);

        let _ = std::fs::remove_file(&tmp);
        let _ = std::fs::remove_file(&out);
    }
}
