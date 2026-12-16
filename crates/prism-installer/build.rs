use std::path::PathBuf;

#[cfg(windows)]
fn main() {
    let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR is set"));
    let icon = out_dir.join("prism-default.ico");
    let size = 16u32;
    let pixel_bytes = size * size * 4;
    let mask_bytes = size * 4;
    let image_bytes = 40 + pixel_bytes + mask_bytes;
    let mut ico = Vec::with_capacity(22 + image_bytes as usize);
    ico.extend_from_slice(&[0, 0, 1, 0, 1, 0, 16, 16, 0, 0, 1, 0, 32, 0]);
    ico.extend_from_slice(&image_bytes.to_le_bytes());
    ico.extend_from_slice(&22u32.to_le_bytes());
    ico.extend_from_slice(&40u32.to_le_bytes());
    ico.extend_from_slice(&size.to_le_bytes());
    ico.extend_from_slice(&(size * 2).to_le_bytes());
    ico.extend_from_slice(&[1, 0, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    for y in (0..size).rev() {
        for x in 0..size {
            let dx = (x as i32 - 7).abs();
            let dy = (y as i32 - 7).abs();
            let inside = dx + dy <= 6;
            let boost = if inside { ((6 - dx - dy) * 14) as u8 } else { 0 };
            ico.extend_from_slice(&[241, 102u8.saturating_add(boost), 99u8.saturating_add(boost), if inside { 255 } else { 0 }]);
        }
    }
    ico.extend(std::iter::repeat_n(0u8, mask_bytes as usize));
    std::fs::write(&icon, ico).expect("default Prism icon should be writable");
    winres::WindowsResource::new().set_icon(icon.to_str().unwrap()).compile().expect("default Prism icon should compile");
}

#[cfg(not(windows))]
fn main() {}
