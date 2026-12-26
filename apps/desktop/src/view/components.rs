use super::*;
use iced::{Color, widget::image};

pub fn glyph(icon: Icon, ink: Color, size: u32) -> View<'static> {
    image(icon.handle(ink)).width(size).height(size).into()
}
pub fn tip<'a>(item: impl Into<View<'a>>, label: impl Into<String>) -> View<'a> {
    tooltip(
        item,
        text(label.into()).size(CAPTION),
        tooltip::Position::FollowCursor,
    )
    .gap(10)
    .padding(SM)
    .style(panel)
    .into()
}
pub fn action(icon: Icon, label: &str, msg: Msg, p: &Tokens) -> View<'static> {
    tip(
        button(container(glyph(icon, p.secondary, ICON)).center(HIT))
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
        if let Some(Some(h)) = url.and_then(|uri| self.avatars.get(uri)) {
            return image(h.clone())
                .width(size)
                .height(size)
                .content_fit(iced::ContentFit::Cover)
                .border_radius(size / 2)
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
        .style(move |_| surface(TINTS[i], size as f32 / 2.))
        .into()
    }
}
#[test]
fn unicode_initials() {
    assert_eq!(initials("  Éva Kim"), "ÉK");
    assert_eq!(initials(" "), "?");
}
