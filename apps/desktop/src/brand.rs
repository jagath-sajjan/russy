//! The rail, onboarding and native launcher all use the same 24-unit mark.
use iced::{Color, color};
use tiny_skia::PathBuilder;

pub const INK: Color = color!(0x9aabff);
pub const TILE: Color = color!(0x303448);
pub const STROKE: f32 = 2.7;
pub const TILE_SIDE: u32 = 44;
pub const MARK_SIDE: u32 = 28;
pub const CORNER: f32 = 8.;

pub fn mark(path: &mut PathBuilder) {
    path.move_to(4., 20.);
    path.line_to(4., 5.);
    path.quad_to(4., 3., 6., 3.);
    path.move_to(6., 3.);
    path.line_to(13., 3.);
    path.cubic_to(22., 3., 22., 14., 13., 14.);
    path.move_to(13., 14.);
    path.line_to(10., 14.);
    path.line_to(6., 18.);
    path.move_to(13., 14.);
    path.line_to(20., 21.);
    path.move_to(9., 9.);
    path.line_to(14., 9.);
}
