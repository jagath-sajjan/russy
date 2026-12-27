//! Shared tokens in logical pixels. All text uses the platform sans family.
use iced::{
    Border, Color, Font, Theme, color, font, theme,
    widget::{button, container, text_input},
};
use std::sync::LazyLock;

pub const SANS: Font = if cfg!(target_os = "macos") {
    Font::with_name("Helvetica Neue")
} else if cfg!(target_os = "windows") {
    Font::with_name("Segoe UI")
} else {
    Font::DEFAULT
};
pub const EMOJI: Font = if cfg!(target_os = "macos") {
    Font::with_name("Apple Color Emoji")
} else if cfg!(target_os = "windows") {
    Font::with_name("Segoe UI Emoji")
} else {
    Font::with_name("Noto Color Emoji")
};
pub const PICKER_WIDTH: u32 = 440;
pub const EMOJI_CELL: u32 = 38;
pub const GIF_TILE: u32 = 78;
pub const GIF_TILE_SMALL: u32 = 50;
pub const GIF_CAPTION_SMALL: u32 = 24;
pub const SHORT_PICKER: f32 = 480.;
pub const GIF_SAMPLE_WIDTH: u32 = 76;
pub const GIF_SAMPLE_HEIGHT: u32 = 48;
pub const BOLD: Font = Font {
    weight: font::Weight::Bold,
    ..SANS
};
pub const HINT_DELAY_MS: u64 = 550;
pub const HINT_WIDTH: f32 = 288.;
pub const CAPTION: u32 = 13;
pub const LABEL: u32 = 14;
pub const BODY: u32 = 16;
pub const HEADING: u32 = 21;
pub const XS: f32 = 4.;
pub const SM: f32 = 8.;
pub const MD: f32 = 12.;
pub const LG: f32 = 16.;
pub const XL: f32 = 24.;
pub const RADIUS: f32 = super::brand::CORNER;
pub const RAIL: u32 = 68;
pub const SIDE: u32 = 256;
pub const ROOM_HEIGHT: f32 = 34.;
pub const ROW_STEP: f32 = ROOM_HEIGHT + XS;
pub const HEADER: u32 = 54;

#[derive(Clone, Copy, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub enum Appearance {
    #[default]
    System,
    Dark,
    Light,
}
impl Appearance {
    pub fn resolve(self, mode: theme::Mode) -> bool {
        self == Self::Light || self == Self::System && mode == theme::Mode::Light
    }
}

pub struct Tokens {
    pub canvas: Color,
    pub rail: Color,
    pub side: Color,
    pub chat: Color,
    pub raised: Color,
    pub hover: Color,
    pub selected: Color,
    pub line: Color,
    pub text: Color,
    pub secondary: Color,
    pub muted: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub success: Color,
    pub warning: Color,
    pub error: Color,
    pub disabled: Color,
}
pub const DARK: Tokens = Tokens {
    canvas: color!(0x101114),
    rail: color!(0x111216),
    side: color!(0x17191e),
    chat: color!(0x1b1d23),
    raised: color!(0x23262d),
    hover: color!(0x292d35),
    selected: super::brand::TILE,
    line: color!(0x343844),
    text: color!(0xf0f1f3),
    secondary: color!(0xb7bcc7),
    muted: color!(0x9ca3b1),
    accent: super::brand::INK,
    on_accent: color!(0x14172b),
    success: color!(0x57c89b),
    warning: color!(0xe4b566),
    error: color!(0xff9292),
    disabled: color!(0x848c9b),
};
pub const LIGHT: Tokens = Tokens {
    canvas: color!(0xf4f5f9),
    rail: color!(0xe9ecf4),
    side: color!(0xf5f6fa),
    chat: Color::WHITE,
    raised: color!(0xf2f4f8),
    hover: color!(0xe8ebf2),
    selected: color!(0xdfe5fb),
    line: color!(0xd9deea),
    text: color!(0x1b2233),
    secondary: color!(0x475168),
    muted: color!(0x596377),
    accent: color!(0x4053b9),
    on_accent: Color::WHITE,
    success: color!(0x106c50),
    warning: color!(0x885100),
    error: color!(0xb02b43),
    disabled: color!(0x6f7789),
};

fn theme_for(p: &Tokens) -> Theme {
    Theme::custom(
        "Russy",
        theme::Palette {
            background: p.canvas,
            text: p.text,
            primary: p.accent,
            success: p.success,
            warning: p.warning,
            danger: p.error,
        },
    )
}
pub fn theme(light: bool) -> Theme {
    static DAY: LazyLock<Theme> = LazyLock::new(|| theme_for(&LIGHT));
    static NIGHT: LazyLock<Theme> = LazyLock::new(|| theme_for(&DARK));
    if light { DAY.clone() } else { NIGHT.clone() }
}
pub fn tokens(t: &Theme) -> &'static Tokens {
    if t.extended_palette().is_dark {
        &DARK
    } else {
        &LIGHT
    }
}
pub fn surface(color: Color, radius: f32) -> container::Style {
    container::Style {
        background: Some(color.into()),
        border: Border::default().rounded(radius),
        ..Default::default()
    }
}
pub fn panel(t: &Theme) -> container::Style {
    let p = tokens(t);
    surface(p.raised, MD).border(Border::default().rounded(MD).width(1).color(p.line))
}

#[derive(Clone, Copy)]
pub enum Kind {
    Quiet,
    Selected,
    Primary,
    Soft,
    Danger,
}
pub fn control(kind: Kind) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        use button::Status::*;
        let p = tokens(theme);
        let (base, fg) = match kind {
            Kind::Quiet => (Color::TRANSPARENT, p.secondary),
            Kind::Soft => (p.raised, p.text),
            Kind::Selected => (p.selected, p.text),
            Kind::Primary => (p.accent, p.on_accent),
            Kind::Danger => (p.error, p.on_accent),
        };
        let solid = matches!(kind, Kind::Primary | Kind::Danger);
        let (bg, fg) = match status {
            Disabled => (p.raised, p.disabled),
            Hovered if !solid => (p.hover, p.text),
            Pressed if !solid => (p.selected, p.text),
            Hovered => (base.scale_alpha(0.91), fg),
            Pressed => (base.scale_alpha(0.8), fg),
            Active => (base, fg),
        };
        button::Style {
            background: Some(bg.into()),
            text_color: fg,
            border: Border::default().rounded(RADIUS),
            ..Default::default()
        }
    }
}
pub fn input(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let p = tokens(theme);
    let edge = match status {
        text_input::Status::Focused { .. } => p.accent,
        text_input::Status::Hovered => p.muted,
        _ => p.line,
    };
    text_input::Style {
        background: p.chat.into(),
        border: Border::default().color(edge).width(1).rounded(RADIUS),
        icon: p.secondary,
        placeholder: p.muted,
        value: p.text,
        selection: p.accent.scale_alpha(0.3),
    }
}

pub const ICON: u32 = 18;
pub const HIT: u32 = 32;
pub const FACE: u32 = 36;
pub const PEOPLE: u32 = 236;
pub const NARROW: f32 = 780.;
pub const WIDE: f32 = 1040.;
pub const TINTS: [Color; 7] = [
    color!(0x5759a3),
    color!(0x286964),
    color!(0x894c6a),
    color!(0x775638),
    color!(0x3d6296),
    color!(0x67518c),
    color!(0x306b7d),
];
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn readable_text() {
        for p in [&DARK, &LIGHT] {
            for fg in [
                p.text,
                p.secondary,
                p.muted,
                p.accent,
                p.warning,
                p.error,
                p.success,
            ] {
                for bg in [p.side, p.chat, p.raised] {
                    let lum = |c: Color| {
                        let [r, g, b, _] = c.into_linear();
                        0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05
                    };
                    let ratio = lum(fg) / lum(bg);
                    assert!(ratio.max(1. / ratio) >= 4.5, "{fg:?} on {bg:?}");
                }
            }
        }
    }
}
