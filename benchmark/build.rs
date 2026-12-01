use std::env;
use std::fs;
use std::path::PathBuf;

/// Build a small, neutral 16x16 icon for the benchmark executable.
///
/// Tauri 2.8 embeds both the Windows application manifest and an icon in
/// the resource file for every Windows target. The benchmark is not a
/// distributable desktop app, so generate this temporary icon under OUT_DIR
/// instead of checking a branded application icon into the repository.
fn benchmark_icon_ico() -> Vec<u8> {
    const WIDTH: usize = 16;
    const HEIGHT: usize = 16;
    const XOR_BYTES: usize = WIDTH * HEIGHT * 4;
    const MASK_ROW_BYTES: usize = ((WIDTH + 31) / 32) * 4;
    const MASK_BYTES: usize = MASK_ROW_BYTES * HEIGHT;
    const BITMAP_HEADER_BYTES: usize = 40;
    const IMAGE_BYTES: usize = BITMAP_HEADER_BYTES + XOR_BYTES + MASK_BYTES;
    const ICON_DATA_OFFSET: u32 = 6 + 16;

    let mut ico = Vec::with_capacity(ICON_DATA_OFFSET as usize + IMAGE_BYTES);

    // ICONDIR
    ico.extend_from_slice(&0u16.to_le_bytes()); // reserved
    ico.extend_from_slice(&1u16.to_le_bytes()); // icon resource
    ico.extend_from_slice(&1u16.to_le_bytes()); // image count

    // ICONDIRENTRY
    ico.push(WIDTH as u8);
    ico.push(HEIGHT as u8);
    ico.push(0); // palette size
    ico.push(0); // reserved
    ico.extend_from_slice(&1u16.to_le_bytes()); // planes
    ico.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
    ico.extend_from_slice(&(IMAGE_BYTES as u32).to_le_bytes());
    ico.extend_from_slice(&ICON_DATA_OFFSET.to_le_bytes());

    // BITMAPINFOHEADER. ICO DIB height is doubled because it includes
    // both the XOR bitmap and the AND transparency mask.
    ico.extend_from_slice(&(BITMAP_HEADER_BYTES as u32).to_le_bytes());
    ico.extend_from_slice(&(WIDTH as i32).to_le_bytes());
    ico.extend_from_slice(&((HEIGHT * 2) as i32).to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes()); // planes
    ico.extend_from_slice(&32u16.to_le_bytes()); // bit count
    ico.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    ico.extend_from_slice(&(XOR_BYTES as u32).to_le_bytes());
    ico.extend_from_slice(&0i32.to_le_bytes()); // horizontal resolution
    ico.extend_from_slice(&0i32.to_le_bytes()); // vertical resolution
    ico.extend_from_slice(&0u32.to_le_bytes()); // colors used
    ico.extend_from_slice(&0u32.to_le_bytes()); // important colors

    // Opaque neutral slate-blue pixels in BGRA order.
    for _ in 0..(WIDTH * HEIGHT) {
        ico.extend_from_slice(&[0x70, 0x58, 0x38, 0xFF]);
    }

    // AND mask: all pixels are opaque; each row is DWORD-aligned.
    ico.resize(ICON_DATA_OFFSET as usize + IMAGE_BYTES, 0);

    ico
}

fn main() {
    let mut attributes = tauri_build::Attributes::new();

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let out_dir = PathBuf::from(
            env::var_os("OUT_DIR").expect("Cargo must provide OUT_DIR to build scripts"),
        );
        let icon_path = out_dir.join("benchmark-icon.ico");
        fs::write(&icon_path, benchmark_icon_ico())
            .expect("failed to write temporary benchmark Windows icon");

        // Keep Tauri's default application manifest while pointing its
        // Windows resource generator at our temporary benchmark-only icon.
        attributes = attributes.windows_attributes(
            tauri_build::WindowsAttributes::new().window_icon_path(icon_path),
        );
    }

    tauri_build::try_build(attributes).expect("failed to run tauri-build");
}
