//! Shared tokens in logical pixels.
use iced::{
    Border, Color, Font, Theme, color, font, theme,
    widget::{button, container, text_input},
};
use std::sync::LazyLock;

pub const SANS: Font = Font::with_name("Russy DM Sans");
pub const WORDMARK: Font = Font {
    weight: font::Weight::ExtraBold,
    ..Font::with_name("Russy Fraunces")
};
pub fn typography() -> iced::Settings {
    iced::Settings {
        default_font: SANS,
        fonts: vec![
            include_bytes!("../assets/fonts/DM-Sans-Regular.ttf")
                .as_slice()
                .into(),
            include_bytes!("../assets/fonts/DM-Sans-Bold.ttf")
                .as_slice()
                .into(),
            include_bytes!("../assets/fonts/Fraunces.ttf")
                .as_slice()
                .into(),
        ],
        ..Default::default()
    }
}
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
pub const RADIUS: f32 = 9.;
pub const RAIL: u32 = 64;
pub const SIDE: u32 = 200;
pub const ROOM_HEIGHT: f32 = 34.;
pub const ROW_STEP: f32 = ROOM_HEIGHT + XS;
pub const HEADER: u32 = 58;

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
    pub search: Color,
    pub composer: Color,
    pub composer_line: Color,
    pub message: Color,
    pub senders: [Color; 6],
    pub direct: Color,
    pub on_direct: Color,
    pub reaction: Color,
    pub reaction_line: Color,
    pub own_reaction: Color,
    pub own_reaction_line: Color,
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
    canvas: color!(0x171a24),
    rail: color!(0x141720),
    side: color!(0x1a1d28),
    chat: color!(0x212531),
    raised: color!(0x282c3b),
    search: color!(0x262a38),
    composer: color!(0x303544),
    composer_line: color!(0x414655),
    message: color!(0xe6e9f3),
    senders: [
        color!(0xffb785),
        color!(0xaadc96),
        color!(0xc8b6ff),
        color!(0x96d4ff),
        color!(0xffadcd),
        color!(0xd4b6fb),
    ],
    direct: color!(0x264644),
    on_direct: color!(0xa7dece),
    reaction: color!(0x323747),
    reaction_line: color!(0x44495b),
    own_reaction: color!(0x394363),
    own_reaction_line: color!(0x7186d1),
    hover: color!(0x33384a),
    selected: color!(0x343c5a),
    line: color!(0x343848),
    text: color!(0xf4f5fc),
    secondary: color!(0xbec5d6),
    muted: color!(0xa4adc1),
    accent: color!(0xabb9ff),
    on_accent: color!(0x1a1d2e),
    success: color!(0x65d9a3),
    warning: color!(0xffc973),
    error: color!(0xff9292),
    disabled: color!(0x929bb1),
};
pub const LIGHT: Tokens = Tokens {
    canvas: color!(0xfffcf4),
    rail: color!(0xe1edf8),
    side: color!(0xeaf4fc),
    chat: color!(0xfffefb),
    raised: color!(0xeff4f9),
    search: color!(0xfffefb),
    composer: color!(0xf3f7fb),
    composer_line: color!(0xced6d8),
    message: color!(0x243e57),
    senders: [
        color!(0x944920),
        color!(0x356829),
        color!(0x6544a3),
        color!(0x215cad),
        color!(0x9c3664),
        color!(0x77429c),
    ],
    direct: color!(0xc9e8df),
    on_direct: color!(0x22574f),
    reaction: color!(0xeff4f9),
    reaction_line: color!(0xced6d8),
    own_reaction: color!(0xddeaff),
    own_reaction_line: color!(0x638ac7),
    hover: color!(0xdfeaf6),
    selected: color!(0xd2e4fc),
    line: color!(0xced6d8),
    text: color!(0x122843),
    secondary: color!(0x3d5268),
    muted: color!(0x53657a),
    accent: color!(0x215cad),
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
pub const FACE: u32 = 39;
pub const PEOPLE: u32 = 180;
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
                p.message,
            ]
            .into_iter()
            .chain(p.senders)
            {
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
