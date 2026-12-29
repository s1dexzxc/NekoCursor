use std::fs;
use std::path::Path;

fn main() {
    let out_dir = std::env::var("OUT_DIR").unwrap();
    let ico_path = Path::new(&out_dir).join("app.ico");
    write_cat_ico(&ico_path);

    let mut res = winres::WindowsResource::new();
    res.set_icon(ico_path.to_str().unwrap());
    res.set("ProductName", "NekoCursor");
    res.set("FileDescription", "NekoCursor Desktop Companion");
    res.set("CompanyName", "s1dex");
    res.set("LegalCopyright", "Copyright (c) s1dex");
    let _ = res.compile();
}

fn write_cat_ico(path: &Path) {
    let size: usize = 64;
    let mut pixels = vec![0u8; size * size * 4];
    let c = (size as f32) * 0.5;

    for y in 0..size {
        for x in 0..size {
            let fx = x as f32 + 0.5;
            let fy = (size - 1 - y) as f32 + 0.5;
            let dx = fx - c;
            let dy = fy - c;
            let dist = dx.hypot(dy);

            let mut col = [0u8, 0u8, 0u8, 0u8];
            // Rounded dark squircle badge
            let sq = dx.abs().max(dy.abs());
            if sq <= 29.0 && dist <= 34.0 {
                col = [28, 24, 22, 255]; // BGRA dark charcoal
            }

            // Cat head circle
            let head_d = (fx - c).hypot(fy - (c + 3.0));
            // Left & right ears triangles
            let ear_l = fy <= 26.0 && fy >= 8.0 && (fx - 18.0).abs() <= (fy - 8.0) * 0.65;
            let ear_r = fy <= 26.0 && fy >= 8.0 && (fx - 46.0).abs() <= (fy - 8.0) * 0.65;
            let inner_l = fy <= 24.0 && fy >= 12.0 && (fx - 18.0).abs() <= (fy - 12.0) * 0.35;
            let inner_r = fy <= 24.0 && fy >= 12.0 && (fx - 46.0).abs() <= (fy - 12.0) * 0.35;

            if head_d <= 18.5 || ear_l || ear_r {
                col = [248, 250, 252, 255]; // White fur
            }
            if inner_l || inner_r {
                col = [180, 165, 245, 255]; // Soft pink inner ear
            }
            // Eyes
            let eye_l = (fx - 25.0).hypot(fy - 34.0);
            let eye_r = (fx - 39.0).hypot(fy - 34.0);
            if eye_l <= 3.3 || eye_r <= 3.3 {
                col = [20, 18, 18, 255];
            }
            if (fx - 24.0).hypot(fy - 32.8) <= 1.1 || (fx - 38.0).hypot(fy - 32.8) <= 1.1 {
                col = [255, 255, 255, 255];
            }
            // Nose
            if (fx - c).hypot(fy - 39.5) <= 1.7 {
                col = [150, 130, 240, 255];
            }

            let idx = (y * size + x) * 4;
            pixels[idx..idx + 4].copy_from_slice(&col);
        }
    }

    let and_mask = vec![0u8; (size / 8) * size];
    let image_size = 40 + pixels.len() + and_mask.len();
    let mut ico = Vec::with_capacity(22 + image_size);

    // ICONDIR
    ico.extend_from_slice(&0u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    // ICONDIRENTRY
    ico.push(size as u8);
    ico.push(size as u8);
    ico.push(0);
    ico.push(0);
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&32u16.to_le_bytes());
    ico.extend_from_slice(&(image_size as u32).to_le_bytes());
    ico.extend_from_slice(&22u32.to_le_bytes());
    // BITMAPINFOHEADER
    ico.extend_from_slice(&40u32.to_le_bytes());
    ico.extend_from_slice(&(size as i32).to_le_bytes());
    ico.extend_from_slice(&((size * 2) as i32).to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&32u16.to_le_bytes());
    ico.extend_from_slice(&0u32.to_le_bytes());
    ico.extend_from_slice(&(pixels.len() as u32).to_le_bytes());
    ico.extend_from_slice(&0i32.to_le_bytes());
    ico.extend_from_slice(&0i32.to_le_bytes());
    ico.extend_from_slice(&0u32.to_le_bytes());
    ico.extend_from_slice(&0u32.to_le_bytes());
    // Pixels + Mask
    ico.extend_from_slice(&pixels);
    ico.extend_from_slice(&and_mask);

    let _ = fs::write(path, ico);
}
