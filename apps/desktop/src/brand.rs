//! The same cat and home tile are used in the app and launcher icons.
use iced::{Color, color};

pub const MARK: &[u8] = include_bytes!("../assets/russy-mark.png");
pub const TILE: Color = color!(0x363a51);
pub const TILE_SIDE: u32 = 42;
pub const MARK_SIDE: u32 = 34;
pub const CORNER: f32 = 13.;
