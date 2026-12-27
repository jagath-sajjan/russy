//! Rebuild Russy's original reaction loops. No network or third-party media.
#[path = "gif_pack/paint.rs"]
mod paint;
#[path = "gif_pack/scenes.rs"]
mod scenes;
use paint::{Canvas, H, W};
use std::{fs, path::Path};

const FRAMES: u32 = 24;
type Scene = fn(f32) -> Canvas;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/gifs");
    fs::create_dir_all(&dir)?;
    for &(name, draw) in scenes::PACK {
        let path = dir.join(format!("{name}.gif"));
        let mut bytes = vec![];
        let mut encoder = gif::Encoder::new(&mut bytes, W, H, &[])?;
        encoder.set_repeat(gif::Repeat::Infinite)?;
        for i in 0..FRAMES {
            let t = i as f32 / FRAMES as f32;
            let mut pixels = draw(t).0.take();
            let mut frame = gif::Frame::from_rgba_speed(W, H, &mut pixels, 15);
            frame.delay = 7;
            encoder.write_frame(&frame)?;
        }
        drop(encoder);
        fs::write(&path, &bytes)?;
        println!("{name}: {} bytes", bytes.len());
    }
    Ok(())
}
