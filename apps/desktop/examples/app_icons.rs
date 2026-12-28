//! Rebuild the distributable icons from the same drawing used in the rail.
//! Run cargo run --locked -p desktop --example app_icons [-- --check].
#[path = "../src/brand.rs"]
mod brand;

use image::{ImageEncoder, codecs::png::PngEncoder};
use std::{fs, io, path::Path};
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Transform};

fn png(side: u32, dock: bool) -> Vec<u8> {
    // Leave space around the macOS tile so it aligns with other Dock icons.
    let border = if dock { side as f32 * 100. / 1024. } else { 0. };
    let tile = brand::TILE_SIDE as f32;
    let scale = (side as f32 - 2. * border) / tile;
    let transform = Transform::from_row(scale, 0., 0., scale, border, border);
    let mut bitmap = Pixmap::new(side, side).unwrap();
    let mut path = PathBuilder::new();
    let r = brand::CORNER;
    let end = tile - r;
    let arc = r * 0.5522848;
    path.move_to(r, 0.);
    path.line_to(end, 0.);
    path.cubic_to(end + arc, 0., tile, r - arc, tile, r);
    path.line_to(tile, end);
    path.cubic_to(tile, end + arc, end + arc, tile, end, tile);
    path.line_to(r, tile);
    path.cubic_to(r - arc, tile, 0., end + arc, 0., end);
    path.line_to(0., r);
    path.cubic_to(0., r - arc, r - arc, 0., r, 0.);
    path.close();
    let mut paint = Paint::default();
    let [red, green, blue, _] = brand::TILE.into_rgba8();
    paint.set_color_rgba8(red, green, blue, 255);
    bitmap.fill_path(
        &path.finish().unwrap(),
        &paint,
        FillRule::Winding,
        transform,
        None,
    );
    let mut pixels = Vec::with_capacity(bitmap.data().len());
    for px in bitmap.pixels() {
        let color = px.demultiply();
        pixels.extend([color.red(), color.green(), color.blue(), color.alpha()]);
    }
    let mut tile = image::RgbaImage::from_raw(side, side, pixels).unwrap();
    let size = (scale * brand::MARK_SIDE as f32).round() as u32;
    let mark = image::load_from_memory(brand::MARK)
        .unwrap()
        .resize(size, size, image::imageops::FilterType::Lanczos3)
        .into_rgba8();
    image::imageops::overlay(
        &mut tile,
        &mark,
        ((side - mark.width()) / 2).into(),
        ((side - mark.height()) / 2).into(),
    );
    let mut bytes = vec![];
    PngEncoder::new(&mut bytes)
        .write_image(&tile, side, side, image::ExtendedColorType::Rgba8)
        .unwrap();
    bytes
}

// iconutil supplies the legacy small-icon entries Finder still reads at
// 1x, alongside the high-resolution PNGs used at Retina sizes.
#[cfg(target_os = "macos")]
fn icns() -> io::Result<Vec<u8>> {
    let file = std::env::current_exe()?.with_extension("icns");
    let dir = file.with_extension("iconset");
    fs::create_dir_all(&dir)?;
    for side in [16, 32, 128, 256, 512] {
        for (suffix, factor) in [("", 1), ("@2x", 2)] {
            let name = format!("icon_{side}x{side}{suffix}.png");
            fs::write(dir.join(name), png(side * factor, true))?;
        }
    }
    let status = std::process::Command::new("/usr/bin/iconutil")
        .args(["--convert", "icns", "--output"])
        .arg(&file)
        .arg(dir)
        .status()?;
    if !status.success() {
        return Err(io::Error::other("iconutil failed"));
    }
    fs::read(file)
}

fn ico() -> Vec<u8> {
    let sides = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256];
    let mut out = vec![0, 0, 1, 0, sides.len() as u8, 0];
    let mut images = Vec::new();
    for size in sides {
        let offset = 6 + 16 * sides.len() + images.len();
        let data = png(size, false);
        // A zero dimension in the icon directory denotes 256 pixels.
        out.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        out.extend((data.len() as u32).to_le_bytes());
        out.extend((offset as u32).to_le_bytes());
        images.extend(data);
    }
    out.extend(images);
    out
}

fn main() -> io::Result<()> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let check = std::env::args().any(|arg| arg == "--check");
    if !check {
        fs::create_dir_all(&dir)?;
    }
    for (name, data) in [
        ("russy.png", png(512, false)),
        ("russy.ico", ico()),
        #[cfg(target_os = "macos")]
        ("russy.icns", icns()?),
    ] {
        let path = dir.join(name);
        if check {
            if fs::read(&path)? != data {
                return Err(io::Error::other(format!(
                    "Regenerate {name} with the app_icons example"
                )));
            }
        } else {
            fs::write(&path, data)?;
        }
        println!("{}", path.display());
    }
    Ok(())
}
