//! Drawing primitives for Russy's original animated reactions.
use std::f32::consts::{PI, TAU};
use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform,
};

type Point = (f32, f32);
pub const W: u16 = 320;
pub const H: u16 = 200;
pub const INK: u32 = 0x201b37;
pub const MILK: u32 = 0xfff8e7;
pub const SUN: u32 = 0xffd567;
pub const ROSE: u32 = 0xff7096;
pub const SKY: u32 = 0xa0baff;
pub const MINT: u32 = 0x62e0bd;

fn color(hex: u32) -> Color {
    Color::from_rgba8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255)
}
fn paint(hex: u32) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color(color(hex));
    paint
}

pub struct Canvas(pub Pixmap);
impl Canvas {
    pub fn new(hex: u32) -> Self {
        let mut pixels = Pixmap::new(W.into(), H.into()).unwrap();
        pixels.fill(color(hex));
        Self(pixels)
    }
    pub fn fill(&mut self, p: PathBuilder, hex: u32) {
        self.0.fill_path(
            &p.finish().unwrap(),
            &paint(hex),
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
    fn stroke(&mut self, p: PathBuilder, width: f32, hex: u32) {
        if let Some(path) = p.finish() {
            self.0.stroke_path(
                &path,
                &paint(hex),
                &Stroke {
                    width,
                    line_cap: LineCap::Round,
                    line_join: LineJoin::Round,
                    ..Default::default()
                },
                Transform::identity(),
                None,
            );
        }
    }
    pub fn oval(&mut self, x: f32, y: f32, w: f32, h: f32, hex: u32) {
        if let Some(rect) = Rect::from_xywh(x - w, y - h, w * 2., h * 2.) {
            let mut p = PathBuilder::new();
            p.push_oval(rect);
            self.fill(p, hex);
        }
    }
    pub fn dot(&mut self, x: f32, y: f32, r: f32, hex: u32) {
        self.oval(x, y, r, r, hex);
    }
    pub fn line(&mut self, points: &[Point], width: f32, hex: u32) {
        let mut p = PathBuilder::new();
        p.move_to(points[0].0, points[0].1);
        for &(x, y) in &points[1..] {
            p.line_to(x, y);
        }
        self.stroke(p, width, hex);
    }
    pub fn curve(&mut self, a: Point, b: Point, c: Point, width: f32, hex: u32) {
        let mut p = PathBuilder::new();
        p.move_to(a.0, a.1);
        p.quad_to(b.0, b.1, c.0, c.1);
        self.stroke(p, width, hex);
    }
    pub fn polygon(&mut self, points: &[Point], hex: u32) {
        let mut p = PathBuilder::new();
        p.move_to(points[0].0, points[0].1);
        for &(x, y) in &points[1..] {
            p.line_to(x, y);
        }
        p.close();
        self.fill(p, hex);
    }
    pub fn glint(&mut self, x: f32, y: f32, r: f32, hex: u32) {
        let mut p = PathBuilder::new();
        p.move_to(x, y - r);
        for i in 0..4 {
            let a = i as f32 * PI / 2.;
            p.quad_to(x, y, x + r * a.cos(), y + r * a.sin());
        }
        self.fill(p, hex);
    }
    pub fn sparks(&mut self, t: f32) {
        for (i, (x, y, r)) in [
            (65., 58., 17.),
            (245., 48., 12.),
            (53., 141., 10.),
            (264., 135., 19.),
        ]
        .into_iter()
        .enumerate()
        {
            let phase = TAU * t + (i as f32) * PI / 2.;
            self.glint(
                x,
                y + phase.cos() * 4.,
                r * (0.65 + phase.sin() * 0.35),
                if i % 2 == 0 { SUN } else { MILK },
            );
        }
    }
    pub fn heart(&mut self, x: f32, y: f32, r: f32, hex: u32) {
        let mut p = PathBuilder::new();
        p.move_to(x, y + r);
        p.cubic_to(
            x - r * 1.8,
            y - r * 0.08,
            x - r * 0.7,
            y - r * 1.48,
            x,
            y - r * 0.64,
        );
        p.cubic_to(
            x + r * 0.7,
            y - r * 1.48,
            x + r * 1.8,
            y - r * 0.08,
            x,
            y + r,
        );
        self.fill(p, hex);
    }
    pub fn grin(&mut self, x: f32, y: f32, scale: f32) {
        for sign in [-1., 1.] {
            let a = x + sign * scale * 21.;
            self.curve(
                (a - 7. * scale, y),
                (a, y - 15. * scale),
                (a + 7. * scale, y),
                5. * scale,
                INK,
            );
            self.oval(
                x + sign * 30. * scale,
                y + 10. * scale,
                8. * scale,
                4. * scale,
                0xff9886,
            );
        }
        self.curve(
            (x - 9. * scale, y + 8. * scale),
            (x, y + 21. * scale),
            (x + 9. * scale, y + 8. * scale),
            4. * scale,
            INK,
        );
    }
}
