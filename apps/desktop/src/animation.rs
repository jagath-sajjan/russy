//! Decode composited GIF frames on workers. Keep one active full animation
//! per conversation, separate from the still thumbnail cache.
use super::*;
use iced::widget::image::Handle;
use image::{AnimationDecoder, ImageDecoder, codecs::gif::GifDecoder};
use std::{io::Cursor, num::NonZeroU64, time::Duration};

const INVALID: &str = "This GIF could not be decoded.";
const LARGE: &str = "This GIF is too large to play here.";
const MAX_SIDE: u32 = 4096;
const MAX_FRAMES: usize = 200;
const MAX_PIXELS_PER_FRAME: u64 = 4_194_304;
const MAX_PIXELS_TOTAL: u64 = 96_000_000;
const MAX_RETAINED: u64 = 24 * 1024 * 1024;

pub struct Frame {
    pub handle: Handle,
    pub delay: Duration,
}
pub struct Clip {
    pub frames: Vec<Frame>,
}

#[derive(Clone)]
pub struct Preview {
    pub image: Handle,
    pub gif: bool,
    pub clip: Option<Arc<Clip>>,
    pub note: Option<&'static str>,
}

impl Preview {
    pub fn decode(bytes: &[u8], full: bool) -> Outcome<Self> {
        if bytes.len() as u64 > media::LIMIT {
            return Err(LARGE);
        }
        let gif = media::is_gif(bytes);
        let mut note = None;
        if full && gif {
            match decode_clip(bytes) {
                Ok(Some(clip)) => {
                    return Ok(Self {
                        image: clip.frames[0].handle.clone(),
                        gif,
                        clip: Some(Arc::new(clip)),
                        note: None,
                    });
                }
                Ok(None) => note = Some("Single-frame GIF"),
                Err(reason) => note = Some(reason),
            }
        }
        let image = transfer::decode(bytes, full)?;
        Ok(Self {
            image,
            gif,
            clip: None,
            note,
        })
    }
}

// Count frames without expanding their LZW data. A tiny file can describe
// hundreds of very large, transparent frames. Bound the total work and
// compute an aspect-preserving size before allocating composited images.
fn scan(bytes: &[u8]) -> Outcome<(u32, u32, usize)> {
    let mut config = gif::DecodeOptions::new();
    config.check_frame_consistency(true);
    config.skip_frame_decoding(true);
    config.set_memory_limit(gif::MemoryLimit::Bytes(
        NonZeroU64::new(media::LIMIT).unwrap(),
    ));
    let mut reader = config.read_info(bytes).map_err(|_| INVALID)?;
    let w = u32::from(reader.width());
    let h = u32::from(reader.height());
    let area = u64::from(w) * u64::from(h);
    if area == 0 || w > MAX_SIDE || h > MAX_SIDE || area > MAX_PIXELS_PER_FRAME {
        return Err(LARGE);
    }
    let mut count = 0;
    while reader.next_frame_info().map_err(|_| INVALID)?.is_some() {
        count += 1;
        if count > MAX_FRAMES || area * count as u64 > MAX_PIXELS_TOTAL {
            return Err(LARGE);
        }
    }
    if count == 0 {
        return Err(INVALID);
    }
    Ok((w, h, count))
}

fn dimensions(width: u32, height: u32, frames: usize) -> (u32, u32) {
    let raw = u64::from(width) * u64::from(height) * frames as u64 * 4;
    let scale = (MAX_RETAINED as f64 / raw as f64).sqrt().min(1.);
    (
        (width as f64 * scale).floor().max(1.) as u32,
        (height as f64 * scale).floor().max(1.) as u32,
    )
}

fn decode_clip(bytes: &[u8]) -> Outcome<Option<Clip>> {
    let (width, height, count) = scan(bytes)?;
    if count == 1 {
        return Ok(None);
    }
    let (w, h) = dimensions(width, height, count);
    let mut decoder = GifDecoder::new(Cursor::new(bytes)).map_err(|_| INVALID)?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits.max_alloc = Some(64 * 1024 * 1024);
    decoder.set_limits(limits).map_err(|_| LARGE)?;
    let mut frames = Vec::with_capacity(count);
    for result in decoder.into_frames() {
        if frames.len() == count {
            return Err(LARGE);
        }
        let frame = result.map_err(|_| INVALID)?;
        let (n, d) = frame.delay().numer_denom_ms();
        let ms = n.checked_div(d).unwrap_or(0);
        let delay = Duration::from_millis(if ms == 0 { 100 } else { u64::from(ms.max(50)) });
        let rgba = frame.into_buffer();
        if rgba.dimensions() != (width, height) {
            return Err(INVALID);
        }
        let rgba = if (w, h) == (width, height) {
            rgba
        } else {
            image::imageops::thumbnail(&rgba, w, h)
        };
        frames.push(Frame {
            handle: Handle::from_rgba(w, h, rgba.into_raw()),
            delay,
        });
    }
    if frames.len() != count {
        return Err(INVALID);
    }
    Ok(Some(Clip { frames }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::codecs::gif::GifEncoder;

    fn sample(count: usize) -> Vec<u8> {
        let mut data = Vec::new();
        let mut encoder = GifEncoder::new(&mut data);
        for i in 0..count {
            let image = image::RgbaImage::from_pixel(8, 4, image::Rgba([i as u8, 90, 255, 255]));
            encoder
                .encode_frame(image::Frame::from_parts(
                    image,
                    0,
                    0,
                    image::Delay::from_numer_denom_ms(if i == 0 { 10 } else { 130 }, 1),
                ))
                .unwrap();
        }
        drop(encoder);
        data
    }
    #[test]
    fn poster_then_playback_with_bounded_timing() {
        let bytes = sample(2);
        assert_eq!(scan(&bytes), Ok((8, 4, 2)));
        let poster = Preview::decode(&bytes, false).unwrap();
        assert!(poster.gif && poster.clip.is_none());
        let clip = Preview::decode(&bytes, true).unwrap().clip.unwrap();
        assert_eq!(clip.frames.len(), 2);
        assert_eq!(clip.frames[0].delay, Duration::from_millis(50));
        assert_eq!(clip.frames[1].delay, Duration::from_millis(130));
        assert_ne!(clip.frames[0].handle.id(), clip.frames[1].handle.id());
        assert!(Preview::decode(&sample(1), true).unwrap().clip.is_none());
    }
    #[test]
    fn over_budget_gif_has_a_still_fallback() {
        let mut data = sample(MAX_FRAMES + 1);
        let preview = Preview::decode(&data, true).unwrap();
        assert!(preview.clip.is_none());
        assert_eq!(preview.note, Some(LARGE));
        data[6..10].fill(255);
        assert_eq!(scan(&data), Err(LARGE));
        assert!(Preview::decode(&data, true).is_err());
        assert!(Preview::decode(b"GIF89a", true).is_err());
    }
    #[test]
    fn decoded_animation_fits_memory_budget() {
        for (width, height, frames) in [
            (640, 480, 120),
            (1000, 1000, 90),
            (1024, 2048, 30),
            (320, 200, 8),
        ] {
            let (w, h) = dimensions(width, height, frames);
            assert!(u64::from(w) * u64::from(h) * frames as u64 * 4 <= MAX_RETAINED);
            assert!(w <= width && h <= height && w > 0 && h > 0);
        }
    }
}
