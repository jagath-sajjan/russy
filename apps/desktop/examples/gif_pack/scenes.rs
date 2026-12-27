use super::{Scene, paint::*};
use std::f32::consts::{PI, TAU};
use tiny_skia::PathBuilder;
pub const PACK: &[(&str, Scene)] = &[
    ("love", love),
    ("cheers", cheers),
    ("laugh", laugh),
    ("peek", peek),
    ("done", done),
    ("coffee", coffee),
    ("wow", wow),
    ("hi", hi),
    ("sad", sad),
    ("dream", dream),
    ("typing", typing),
    ("launch", launch),
];

fn love(t: f32) -> Canvas {
    let mut c = Canvas::new(0x43233f);
    let phase = TAU * t;
    let beat = (phase * 2.).cos().max(0.).powi(4) * (1. - 0.3 * phase.cos());
    let r = 66. + 9. * beat;
    c.sparks(t);
    for (i, x) in [83., 235., 266., 49.].into_iter().enumerate() {
        let n = (t + i as f32 * 0.25).fract();
        c.heart(
            x + 6. * (n * TAU).sin(),
            166. - 134. * n,
            13. * (n * PI).sin().max(0.08),
            0xd35991,
        );
    }
    c.oval(160., 179., 48. - 3. * beat, 6., 0x2f1731);
    c.heart(160., 103., r, 0xcd3668);
    c.heart(160., 95., r, ROSE);
    c.curve(
        (160. - r * 0.71, 95. - r * 0.46),
        (160. - r * 0.57, 95. - r * 0.74),
        (160. - r * 0.36, 95. - r * 0.62),
        6.,
        0xffbccd,
    );
    c.glint(183., 78., 12. + 5. * phase.cos(), MILK);
    c
}

fn cheers(t: f32) -> Canvas {
    let mut c = Canvas::new(0x34265b);
    let a = t * TAU;
    for i in 0..27 {
        let n = (t + (i * 19 % 27) as f32 / 27.).fract();
        let x = 10. + (i * 79 % 295) as f32 + 10. * (n * TAU).sin();
        let y = n * 230. - 15.;
        let spin = a * 2. + i as f32;
        c.line(
            &[(x, y), (x + spin.cos() * 8., y + spin.sin() * 8.)],
            5.,
            [ROSE, SKY, MINT, SUN][i % 4],
        );
    }
    let y = 108. + 12. * (a * 2.).cos();
    let points: Vec<_> = (0..10)
        .map(|n| {
            let angle = PI * n as f32 / 5. - PI / 2. + 0.18 * a.sin();
            let r = if n % 2 == 0 { 78. } else { 43. };
            (160. + r * angle.cos(), y + r * angle.sin())
        })
        .collect();
    c.polygon(&points, 0xee8c4e);
    c.line(&points, 10., 0xee8c4e);
    let mut front: Vec<_> = points.iter().map(|&(x, y)| (x, y - 7.)).collect();
    front.push(front[0]);
    c.polygon(&front, SUN);
    c.line(&front, 10., SUN);
    c.grin(160. + a.sin() * 5., y - 10., 1.);
    c
}

fn laugh(t: f32) -> Canvas {
    let mut c = Canvas::new(0x493042);
    let a = TAU * t;
    let y = 96. + (a * 3.).sin() * 7.;
    c.sparks(t);
    c.dot(160., y + 6., 66., 0xf28d4d);
    c.dot(160., y, 66., SUN);
    for sign in [-1., 1.] {
        let x = 160. + sign * 24.;
        c.line(
            &[
                (x + sign * 8., y - 24.),
                (x - sign * 9., y - 14.),
                (x + sign * 8., y - 8.),
            ],
            6.,
            INK,
        );
        let i = (t * 3. + 0.15 * sign).rem_euclid(1.);
        let x = 160. + sign * (49. + 40. * i);
        let y = y - 8. + 54. * i * i;
        let r = 10. * (1. - i).sqrt();
        c.dot(x, y, r, 0x8ce1ff);
        c.polygon(
            &[(x - r, y), (x + r, y), (x - 12. * sign, y - 13.)],
            0x8ce1ff,
        );
    }
    c.oval(160., y + 19., 23., 18. + 4. * (a * 3.).sin(), INK);
    c.oval(160., y + 28., 13., 6., ROSE);
    c
}

fn peek(t: f32) -> Canvas {
    let mut c = Canvas::new(0x263253);
    let a = TAU * t;
    let dx = 15. * (a.cos() * 3.).tanh();
    let blink = 1. - 0.97 * (a - PI).cos().max(0.).powi(38);
    for sign in [-1., 1.] {
        let x = 160. + 43. * sign;
        let y = 105. + 3. * a.sin();
        c.oval(x, y + 3. * blink, 39., 47. * blink, 0x96abe1);
        c.oval(x, y, 39., 47. * blink, MILK);
        c.oval(x + dx, y + 5. * blink, 20., 26. * blink, INK);
        c.oval(x + dx + 5., y - 7. * blink, 6., 6. * blink, MILK);
        c.curve(
            (x - 15., 44.),
            (x, 29. + 9. * sign * a.cos()),
            (x + 15., 42.),
            6.,
            SKY,
        );
    }
    c.curve((52., 78.), (42., 68.), (41., 59.), 4., SKY);
    c.curve((268., 78.), (278., 68.), (279., 59.), 4., SKY);
    c
}

fn done(t: f32) -> Canvas {
    let mut c = Canvas::new(0x143c41);
    let ease = (t * PI).sin();
    c.sparks(t);
    for j in 0..12 {
        let a = j as f32 * TAU / 12.;
        let l = 74. + ease * 10.;
        c.line(
            &[
                (160. + l * a.cos(), 100. + l * a.sin()),
                (
                    160. + (l + 7. * ease) * a.cos(),
                    100. + (l + 7. * ease) * a.sin(),
                ),
            ],
            3.,
            0x408880,
        );
    }
    let r = 59. + 7. * ease;
    c.dot(160., 105., r, 0x229582);
    c.dot(160., 99., r, MINT);
    let f = ((t + 0.65).fract() * 4.).min(1.);
    let points = [(130., 99.), (151., 120.), (193., 76.)];
    let mid = (
        points[0].0 + 21. * (f * 3.).min(1.),
        points[0].1 + 21. * (f * 3.).min(1.),
    );
    let end = (
        mid.0 + 42. * (f * 1.5 - 0.5).max(0.),
        mid.1 - 44. * (f * 1.5 - 0.5).max(0.),
    );
    c.line(&[points[0], mid, end], 14., 0x103d44);
    c
}

fn coffee(t: f32) -> Canvas {
    let mut c = Canvas::new(0x492f3e);
    let a = t * TAU;
    c.sparks(t);
    c.oval(162., 162., 84., 12., 0x321f36);
    c.oval(160., 154., 81., 10., 0xed956b);
    c.oval(160., 151., 81., 10., 0xffc08d);
    c.oval(202., 107., 29., 26., 0xffdec0);
    c.oval(202., 107., 18., 15., 0x492f3e);
    let mut cup = PathBuilder::new();
    cup.move_to(104., 78.);
    cup.cubic_to(104., 140., 126., 150., 154., 150.);
    cup.cubic_to(182., 150., 204., 140., 204., 78.);
    cup.close();
    c.fill(cup, MILK);
    c.oval(154., 78., 50., 12., MILK);
    c.oval(154., 78., 43., 7., 0x764331);
    c.oval(154., 81., 38., 4., 0xad6650);
    c.grin(154., 112., 0.86);
    for i in -1..=1 {
        let x = 154. + i as f32 * 18.;
        let y = 35. + 8. * (a + i as f32).cos();
        c.curve(
            (x, 60.),
            (x + 12. * a.sin(), 46.),
            (x + 4. * a.sin(), y),
            4.,
            0xffcfa9,
        );
    }
    c
}

fn wow(t: f32) -> Canvas {
    let mut c = Canvas::new(0x232041);
    let phase = TAU * t;
    let y = 100. + 7. * phase.sin();
    c.sparks(t);
    for i in 0..11 {
        c.dot(
            14. + (i * 61 % 296) as f32,
            16. + (i * 13 % 172) as f32,
            1.6,
            0xa09fd3,
        );
    }
    c.curve(
        (67., y + 37.),
        (127., y - 12.),
        (253., y - 37.),
        10.,
        0xd884bd,
    );
    c.dot(160., y, 59., 0x766acf);
    c.dot(159., y - 7., 55., 0xaaa4ff);
    c.glint(130., y - 39., 10., MILK);
    for sign in [-1., 1.] {
        c.oval(160. + sign * 18., y - 17., 5., 9., INK);
    }
    c.oval(160., y - 2., 6., 8. + 4. * phase.sin(), INK);
    c.curve(
        (67., y + 37.),
        (195., y + 24.),
        (253., y - 37.),
        10.,
        0xffaac4,
    );
    c.glint(
        160. + 92. * phase.cos(),
        y + 25. * phase.sin() - 34. * phase.cos(),
        11.,
        MILK,
    );
    c
}

fn hi(t: f32) -> Canvas {
    let mut c = Canvas::new(0x173d43);
    let a = TAU * t;
    let x = 146. + 5. * a.sin();
    let y = 112. + 5. * a.cos();
    c.sparks(t);
    c.oval(147., 168., 74., 8., 0x0e3135);
    let angle = 0.45 * (a * 2.).sin();
    let (u, v) = (207. + 22. * angle.sin(), y - 34. + 8. * angle.sin());
    c.line(&[(x + 28., y + 12.), (u, v + 4.)], 23., 0x45bba6);
    c.line(&[(x + 28., y + 7.), (u, v)], 23., MINT);
    c.dot(u, v, 19., MINT);
    for j in -1..=1 {
        let b = angle + j as f32 * 0.49;
        c.line(&[(u, v), (u + 26. * b.sin(), v - 26. * b.cos())], 10., MINT);
    }
    c.line(&[(u, v), (u - 18., v - 3.)], 10., MINT);
    c.curve(
        (u + 29., v - 22.),
        (u + 39., v - 11.),
        (u + 34., v + 1.),
        3.,
        MILK,
    );
    c.oval(x, y, 56., 53., 0x44bba6);
    c.oval(x, y - 5., 56., 51., MINT);
    c.grin(x, y - 6., 1.12);
    c.oval(x - 46., y + 22., 13., 11., 0x44bba6);
    c
}

fn sad(t: f32) -> Canvas {
    let mut c = Canvas::new(0x232f4e);
    let a = TAU * t;
    let y = 98. + 5. * (2. * a).sin();
    for i in 0..17 {
        let n = (t + i as f32 / 17.).fract();
        let x = 14. + (i * 89 % 295) as f32;
        c.line(
            &[(x, 220. * n - 15.), (x - 3., 220. * n - 5.)],
            3.,
            0x5d73a0,
        );
    }
    c.oval(160., 175., 81., 8., 0x47639b);
    c.dot(160., y + 5., 63., 0x7187da);
    c.dot(160., y, 63., SKY);
    c.curve((144., y + 25.), (160., y + 8.), (176., y + 25.), 6., INK);
    for s in [-1., 1.] {
        let x = 160. + s * 26.;
        c.curve(
            (x - 10. * s, y - 26.),
            (x - 6. * s, y - 17.),
            (x + 9. * s, y - 18.),
            5.,
            INK,
        );
        c.oval(x, y - 1., 9., 11., INK);
        c.dot(x + 2., y - 5., 3., MILK);
        let p = (2. * t + s * 0.17).rem_euclid(1.);
        let y = y + 10. + 64. * p * p;
        let r = 10. * (1. - p).sqrt();
        c.dot(x, y, r, 0x96ecff);
        c.polygon(&[(x - r, y), (x + r, y), (x, y - 1.55 * r)], 0x96ecff);
    }
    c
}

fn dream(t: f32) -> Canvas {
    let mut c = Canvas::new(0x24244b);
    let a = TAU * t;
    let y = 96. + 7. * a.cos();
    c.sparks(t);
    c.dot(146., y, 63., SUN);
    c.dot(180., y - 27., 57., 0x24244b);
    c.curve((94., y + 8.), (103., y + 19.), (112., y + 8.), 4., INK);
    c.curve((121., y + 20.), (132., y + 31.), (142., y + 20.), 4., INK);
    c.oval(111., y + 29., 4., 4. + 2. * a.cos(), INK);
    for i in 0..2 {
        let n = (t + i as f32 / 2.).fract();
        let x = 166. + 44. * n;
        let y = 94. - 69. * n;
        let r = 6. + 4. * (PI * n).sin();
        c.line(
            &[
                (x - r, y - r),
                (x + r, y - r),
                (x - r, y + r),
                (x + r, y + r),
            ],
            3.,
            0xd5d8ff,
        );
    }
    let x = 198. + 10. * a.sin();
    for (dx, dy, r) in [
        (-31., 0., 16.),
        (-6., -9., 25.),
        (17., -6., 19.),
        (34., 1., 15.),
    ] {
        c.dot(x + dx, 154. + dy, r, SKY);
    }
    c.line(&[(x - 31., 161.), (x + 34., 161.)], 18., SKY);
    c
}

fn typing(t: f32) -> Canvas {
    let mut c = Canvas::new(0x2e2946);
    let a = TAU * t;
    c.sparks(t);
    let y = 95. + 4. * a.sin();
    c.line(&[(119., y + 7.), (201., y + 7.)], 91., 0x807bd3);
    c.polygon(
        &[(100., y + 30.), (92., y + 72.), (155., y + 32.)],
        0x807bd3,
    );
    c.line(&[(119., y), (201., y)], 91., 0xc2bdff);
    c.polygon(
        &[(100., y + 23.), (92., y + 64.), (155., y + 25.)],
        0xc2bdff,
    );
    for i in -1..=1 {
        let lift = (a - i as f32 * 1.4).sin().max(0.);
        c.dot(
            160. + 35. * i as f32,
            y + 6. - 15. * lift,
            10. + 2. * lift,
            0x433f80,
        );
    }
    c
}

fn launch(t: f32) -> Canvas {
    let mut c = Canvas::new(0x182c47);
    let a = TAU * t;
    for i in 0..16 {
        let u = (t + i as f32 / 16.).fract();
        let x = (-u * 190. + (i * 73) as f32).rem_euclid(380.) - 20.;
        c.line(
            &[(x, u * 220. - 12.), (x - 9., u * 220. - 3.)],
            2.,
            0x6787ab,
        );
    }
    let x = 162. + 9. * a.cos();
    let y = 96. + 6. * a.sin();
    let flame = 17. * (a * 4.).sin();
    c.glint(78., 38., 13., MILK);
    c.glint(249., 133., 10., SUN);
    c.polygon(
        &[
            (x - 48., y + 14.),
            (x - 69. - flame, y + 69. + flame),
            (x - 13., y + 49.),
        ],
        0xff8655,
    );
    c.polygon(
        &[
            (x - 42., y + 21.),
            (x - 55. - flame / 2., y + 55. + flame / 2.),
            (x - 21., y + 42.),
        ],
        SUN,
    );
    c.polygon(
        &[
            (x - 28., y - 14.),
            (x - 64., y - 5.),
            (x - 77., y + 21.),
            (x - 31., y + 16.),
        ],
        ROSE,
    );
    c.polygon(
        &[
            (x + 14., y + 28.),
            (x + 5., y + 64.),
            (x - 21., y + 77.),
            (x - 16., y + 31.),
        ],
        ROSE,
    );
    let mut p = PathBuilder::new();
    p.move_to(x - 47., y + 14.);
    p.quad_to(x - 7., y - 61., x + 59., y - 59.);
    p.quad_to(x + 61., y + 7., x - 14., y + 47.);
    p.close();
    c.fill(p, MILK);
    c.polygon(
        &[(x + 21., y - 52.), (x + 59., y - 59.), (x + 52., y - 21.)],
        ROSE,
    );
    c.dot(x + 13., y - 13., 17., 0x4970a0);
    c.dot(x + 13., y - 13., 12., 0x85dffd);
    c.dot(x + 9., y - 17., 4., MILK);
    c.line(&[(x - 46., y + 14.), (x - 14., y + 46.)], 7., SKY);
    c
}
