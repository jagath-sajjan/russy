//! Russy originals on a 24-unit grid. Rasterized once per glyph and ink.
use iced::{Color, widget::image::Handle};
use std::{cell::RefCell, collections::HashMap};
use tiny_skia::{LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Icon {
    Brand,
    Chat,
    Plus,
    Down,
    Left,
    Right,
    Hash,
    Space,
    Search,
    People,
    Settings,
    Menu,
    More,
    Close,
    Check,
    Lock,
    Alert,
    Reply,
    Smile,
    Edit,
    Copy,
    Trash,
    Download,
    Retry,
    Link,
    Clip,
    Send,
    File,
    Photo,
    Play,
    Pause,
}
type Glyphs = HashMap<(Icon, [u8; 4]), Handle>;
thread_local! {static GLYPHS:RefCell<Glyphs>=RefCell::new(HashMap::new());}
impl Icon {
    pub fn handle(self, ink: Color) -> Handle {
        let rgba = ink.into_rgba8();
        GLYPHS.with_borrow_mut(|map| {
            map.entry((self, rgba))
                .or_insert_with(|| self.draw(rgba))
                .clone()
        })
    }
    fn draw(self, ink: [u8; 4]) -> Handle {
        use Icon::*;
        let mut path = PathBuilder::new();
        macro_rules! line {($x:expr,$y:expr $(,$u:expr,$v:expr)*)=>{{
 path.move_to($x as f32,$y as f32);$(path.line_to($u as f32,$v as f32);)*
 }}}
        macro_rules! ring {
            ($x:expr,$y:expr,$r:expr) => {
                path.push_circle($x as f32, $y as f32, $r as f32)
            };
        }
        match self {
            Left => {
                line!(15, 5, 8, 12, 15, 19);
            }
            Right => {
                line!(9, 5, 16, 12, 9, 19);
            }
            Reply => {
                line!(10, 5, 3, 12, 10, 19);
                line!(3, 12, 14, 12);
                path.quad_to(21., 12., 21., 19.);
            }
            Smile => {
                ring!(12, 12, 9);
                line!(9, 9, 9, 10);
                line!(15, 9, 15, 10);
                line!(8, 14, 9, 15);
                path.quad_to(12., 18., 16., 14.);
            }
            Edit => {
                line!(4, 15, 16, 3, 21, 8, 9, 20, 3, 21, 4, 15);
                line!(13, 6, 18, 11);
            }
            Copy => {
                line!(8, 8, 20, 8, 20, 21, 8, 21, 8, 8);
                line!(15, 4, 15, 3, 3, 3, 3, 15, 4, 15);
            }
            Trash => {
                line!(3, 6, 21, 6);
                line!(6, 6, 7, 21, 17, 21, 18, 6);
                line!(9, 6, 9, 3, 15, 3, 15, 6);
                line!(10, 10, 10, 17);
                line!(14, 10, 14, 17);
            }
            Download => {
                line!(12, 3, 12, 16);
                line!(7, 11, 12, 16, 17, 11);
                line!(4, 16, 4, 21, 20, 21, 20, 16);
            }
            Retry => {
                line!(3, 4, 3, 10, 9, 10);
                path.move_to(3., 10.);
                path.cubic_to(6., 0., 21., 1., 21., 12.);
                path.cubic_to(21., 22., 8., 24., 4., 16.);
            }
            Link => {
                line!(9, 15, 15, 9);
                line!(6, 11, 4, 13);
                path.cubic_to(-1., 18., 6., 25., 11., 20.);
                line!(11, 20, 13, 18);
                line!(11, 6, 13, 4);
                path.cubic_to(18., -1., 25., 6., 20., 11.);
                line!(20, 11, 18, 13);
            }

            Clip => {
                line!(20, 10, 10, 20);
                path.cubic_to(4., 26., -2., 17., 4., 12.);
                line!(4, 12, 13, 3);
                path.cubic_to(17., -1., 23., 5., 19., 9.);
                line!(19, 9, 10, 18);
                path.cubic_to(8., 20., 5., 17., 7., 15.);
                line!(7, 15, 15, 7);
            }
            Send => {
                line!(3, 4, 22, 12, 3, 20, 6, 12, 3, 4);
                line!(6, 12, 15, 12);
            }
            File => {
                line!(5, 2, 14, 2, 20, 8, 20, 22, 5, 22, 5, 2);
                line!(14, 2, 14, 8, 20, 8);
            }
            Play => {
                line!(6, 4, 20, 12, 6, 20, 6, 4);
            }
            Pause => {
                line!(8, 5, 8, 19);
                line!(16, 5, 16, 19);
            }
            Photo => {
                line!(3, 4, 21, 4, 21, 20, 3, 20, 3, 4);
                ring!(8, 9, 1.5);
                line!(3, 18, 8, 13, 11, 16, 16, 11, 21, 16);
            }
            Brand => super::brand::mark(&mut path),
            Chat => {
                line!(8, 18, 3, 21, 3, 7);
                path.quad_to(3., 4., 6., 4.);
                line!(6, 4, 18, 4);
                path.quad_to(21., 4., 21., 7.);
                line!(21, 7, 21, 15);
                path.quad_to(21., 18., 18., 18.);
                line!(18, 18, 8, 18);
                line!(8, 10, 16, 10);
                line!(8, 13, 13, 13);
            }
            Plus => {
                line!(4, 12, 20, 12);
                line!(12, 4, 12, 20);
            }
            Down => line!(6, 9, 12, 15, 18, 9),
            Hash => {
                line!(10, 3, 6, 21);
                line!(18, 3, 14, 21);
                line!(5, 8, 21, 8);
                line!(3, 16, 19, 16);
            }
            Space => {
                line!(12, 3, 22, 9, 12, 15, 2, 9, 12, 3);
                line!(2, 15, 12, 21, 22, 15);
            }
            Search => {
                ring!(10, 10, 7);
                line!(15, 15, 21, 21);
            }
            People => {
                ring!(9, 8, 4);
                line!(2, 20, 2, 19);
                path.cubic_to(2., 12., 16., 12., 16., 19.);
                line!(16, 19, 16, 20);
                line!(16, 4, 17, 4);
                path.cubic_to(22., 5., 22., 11., 17., 12.);
                line!(18, 15, 19, 15);
                path.quad_to(22., 16., 22., 20.);
            }
            Settings => {
                ring!(12, 12, 3);
                ring!(12, 12, 8);
                for i in 0..8 {
                    let (x, y) = (std::f32::consts::FRAC_PI_4 * i as f32).sin_cos();
                    line!(12. + 8. * x, 12. + 8. * y, 12. + 10. * x, 12. + 10. * y);
                }
            }
            Menu => {
                line!(3, 4, 21, 4, 21, 20, 3, 20, 3, 4);
                line!(9, 4, 9, 20);
            }
            More => {
                for x in [5, 12, 19] {
                    ring!(x, 12, 0.75);
                }
            }
            Close => {
                line!(5, 5, 19, 19);
                line!(5, 19, 19, 5);
            }
            Check => line!(3, 12, 9, 18, 21, 6),
            Lock => {
                line!(5, 10, 19, 10, 19, 21, 5, 21, 5, 10);
                line!(8, 10, 8, 7);
                path.cubic_to(8., 1., 16., 1., 16., 7.);
                line!(16, 7, 16, 10);
                line!(12, 14, 12, 17);
            }
            Alert => {
                line!(12, 3, 22, 21, 2, 21, 12, 3);
                line!(12, 10, 12, 14);
                line!(12, 17, 12, 17.2);
            }
        }
        let mut paint = Paint::default();
        paint.set_color_rgba8(ink[0], ink[1], ink[2], ink[3]);
        let mut pixmap = Pixmap::new(72, 72).unwrap();
        let stroke = Stroke {
            width: if self == Brand {
                super::brand::STROKE
            } else {
                1.85
            },
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Default::default()
        };
        pixmap.stroke_path(
            &path.finish().unwrap(),
            &paint,
            &stroke,
            Transform::from_scale(3., 3.),
            None,
        );
        let mut bytes = pixmap.take();
        for pixel in bytes.as_chunks_mut::<4>().0 {
            pixel[..3].copy_from_slice(&ink[..3]);
        }
        Handle::from_rgba(72, 72, bytes)
    }
}
