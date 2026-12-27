use super::*;
use std::time::Duration;

// A deterministic loopback media response with a different frame at every
// step. Only the pixels of this image should change between screenshots.
pub(super) fn movement() -> Vec<u8> {
    let mut bytes = vec![];
    let palette = [26, 36, 62, 77, 96, 155, 194, 208, 255, 255, 208, 122];
    let mut encoder = gif::Encoder::new(&mut bytes, 288, 160, &palette).unwrap();
    encoder.set_repeat(gif::Repeat::Infinite).unwrap();
    for n in 0..24 {
        let t = std::f32::consts::TAU * n as f32 / 24.;
        let sat = (85. * t.cos(), 53. * t.sin());
        let mut pixels = vec![0; 288 * 160];
        for (i, pixel) in pixels.iter_mut().enumerate() {
            let x = (i % 288) as f32 - 144.;
            let y = (i / 288) as f32 - 80.;
            *pixel = if (x - sat.0).hypot(y - sat.1) < 15. {
                3
            } else if x.hypot(y) < 31. {
                2
            } else if ((x / 85.).hypot(y / 53.) - 1.).abs() < 0.021 {
                1
            } else {
                0
            };
        }
        let mut frame = gif::Frame::from_indexed_pixels(288, 160, pixels, None);
        frame.delay = 8;
        encoder.write_frame(&frame).unwrap();
    }
    drop(encoder);
    bytes
}

pub(super) fn compare(first: window::Screenshot, path: String, expected_motion: bool) -> Task<Msg> {
    Task::perform(
        async { tokio::time::sleep(Duration::from_millis(390)).await },
        |_| (),
    )
    .then(|_| window::oldest())
    .and_then(window::screenshot)
    .then(move |second| {
        let changed = first
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .zip(second.rgba.as_chunks::<4>().0.iter())
            .filter(|(a, b)| a != b)
            .count();
        let output = std::path::Path::new(&path).with_extension("later.png");
        image::save_buffer(
            output,
            &second.rgba,
            second.size.width,
            second.size.height,
            image::ColorType::Rgba8,
        )
        .unwrap();
        eprintln!("Changed pixels after 390 ms: {changed}");
        assert_eq!(changed > 100, expected_motion, "unexpected playback state");
        iced::exit()
    })
}
