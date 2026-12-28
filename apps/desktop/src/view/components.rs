use super::*;
use iced::{Color, widget::image};
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    sync::LazyLock,
};

pub fn logo(size: u32) -> image::Image {
    static CAT: LazyLock<image::Handle> = LazyLock::new(|| image::Handle::from_bytes(brand::MARK));
    image(CAT.clone()).width(size).height(size)
}

pub fn glyph(icon: Icon, ink: Color, size: u32) -> View<'static> {
    image(icon.handle(ink)).width(size).height(size).into()
}
pub fn tip<'a>(item: impl Into<View<'a>>, label: impl Into<String>) -> View<'a> {
    access::hint(item.into(), label.into(), 0., 0.)
}
pub fn action(icon: Icon, label: &str, msg: Msg, p: &Tokens) -> View<'static> {
    tip(
        button(container(glyph(icon, p.muted, 20)).center(HIT))
            .padding(0)
            .style(control(Kind::Quiet))
            .on_press(msg),
        label,
    )
}
pub fn entry<'a>(icon: Icon, label: &'a str, msg: Msg, p: &Tokens) -> View<'a> {
    button(
        row![glyph(icon, p.secondary, ICON), text(label).size(LABEL)]
            .spacing(MD)
            .align_y(Center),
    )
    .padding([SM, MD])
    .width(Fill)
    .style(control(Kind::Quiet))
    .on_press(msg)
    .into()
}
pub fn vertical_divider() -> View<'static> {
    container(space::vertical())
        .width(1)
        .style(|t| surface(tokens(t).line, 0.))
        .into()
}
pub fn divider() -> View<'static> {
    container(space::horizontal())
        .height(1)
        .style(|t| surface(tokens(t).line, 0.))
        .into()
}
pub fn list<'a>(body: impl Into<View<'a>>) -> scrollable::Scrollable<'a, Msg> {
    scrollable(body).direction(scrollable::Direction::Vertical(
        scrollable::Scrollbar::new().width(4).scroller_width(4),
    ))
}
pub fn initials(name: &str) -> String {
    let s: String = name
        .trim_start_matches(['@', '#'])
        .split_whitespace()
        .take(2)
        .filter_map(|s| s.chars().next())
        .flat_map(char::to_uppercase)
        .take(2)
        .collect();
    if s.is_empty() { "?".into() } else { s }
}
// Keep the placeholder and sender color paired across rooms and profile views.
static PORTRAITS: LazyLock<[image::Handle; 6]> = LazyLock::new(|| {
    [
        include_bytes!("../../assets/avatars/mira.png").as_slice(),
        include_bytes!("../../assets/avatars/avi.png").as_slice(),
        include_bytes!("../../assets/avatars/jamie.png").as_slice(),
        include_bytes!("../../assets/avatars/nico.png").as_slice(),
        include_bytes!("../../assets/avatars/luna.png").as_slice(),
        include_bytes!("../../assets/avatars/kai.png").as_slice(),
    ]
    .map(image::Handle::from_bytes)
});

pub fn portrait_index(key: &str) -> usize {
    let mut hash = DefaultHasher::new();
    key.hash(&mut hash);
    hash.finish() as usize % PORTRAITS.len()
}

impl App {
    pub(super) fn colors(&self) -> &'static Tokens {
        if self.prefs.appearance.resolve(self.system) {
            &LIGHT
        } else {
            &DARK
        }
    }
    pub(super) fn face(
        &self,
        name: &str,
        key: &str,
        url: Option<&str>,
        size: u32,
    ) -> View<'static> {
        self.rounded_face(name, key, url, size, size as f32 / 2.)
    }

    pub(super) fn rounded_face(
        &self,
        name: &str,
        key: &str,
        url: Option<&str>,
        size: u32,
        radius: f32,
    ) -> View<'static> {
        let portrait = url.and_then(|uri| self.avatars.get(uri)).or_else(|| {
            key.starts_with('@')
                .then(|| &PORTRAITS[portrait_index(key)])
        });
        if let Some(h) = portrait {
            return image(h.clone())
                .width(size)
                .height(size)
                .content_fit(iced::ContentFit::Cover)
                .border_radius(radius)
                .into();
        }
        let i = key
            .bytes()
            .fold(0usize, |a, c| a.wrapping_mul(31).wrapping_add(c as usize))
            % TINTS.len();
        container(
            text(initials(name))
                .size((size * 2 / 5).max(11))
                .font(BOLD)
                .color(Color::WHITE),
        )
        .center(size)
        .style(move |_| surface(TINTS[i], radius))
        .into()
    }
}
#[test]
fn unicode_initials() {
    assert_eq!(initials("  Éva Kim"), "ÉK");
    assert_eq!(initials(" "), "?");
}
