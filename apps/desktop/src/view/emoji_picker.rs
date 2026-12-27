use super::*;
use emoji::{COLUMNS, Event, Glyph, TONES, toned};
use emojis::Group;
use iced::widget::{Row, column};

const CATEGORIES: [(Option<Group>, &str, &str); 10] = [
    (None, "⭐", "Quick picks"),
    (Some(Group::SmileysAndEmotion), "😀", "Smileys & emotion"),
    (Some(Group::PeopleAndBody), "👋", "People & body"),
    (Some(Group::AnimalsAndNature), "🐻", "Animals & nature"),
    (Some(Group::FoodAndDrink), "🍉", "Food & drink"),
    (Some(Group::TravelAndPlaces), "🚗", "Travel & places"),
    (Some(Group::Activities), "⚽", "Activities"),
    (Some(Group::Objects), "💡", "Objects"),
    (Some(Group::Symbols), "💯", "Symbols"),
    (Some(Group::Flags), "🏁", "Flags"),
];

fn label(emoji: Glyph) -> String {
    if let Some(code) = emoji.shortcode() {
        format!("{}  ·  :{code}:", emoji.name())
    } else {
        emoji.name().into()
    }
}

fn cell<'a>(icon: &'a str, size: u32, selected: bool, event: Event) -> View<'a> {
    button(
        container(text(icon).font(EMOJI).size(size))
            .center_x(Fill)
            .center_y(EMOJI_CELL),
    )
    .key(icon)
    .width(Fill)
    .padding(0)
    .style(control(if selected {
        Kind::Selected
    } else {
        Kind::Quiet
    }))
    .on_press(Msg::Emoji(event))
    .into()
}

impl App {
    pub(super) fn picker(&self, id: Option<&ItemId>) -> View<'_> {
        let p = self.colors();
        let picker = &self.emoji;
        let hand = emojis::get("👋").unwrap();
        let tone = self.prefs.tone;
        let heading = row![
            if id.is_some() {
                View::from(text("React with emoji").font(BOLD).width(Fill))
            } else {
                self.picker_tabs(false)
            },
            tip(
                button(
                    row![
                        text(toned(hand, tone).as_str()).font(EMOJI).size(19),
                        glyph(Icon::Down, p.secondary, 14)
                    ]
                    .align_y(Center)
                    .spacing(XS)
                )
                .padding([XS, SM])
                .style(control(if picker.tones {
                    Kind::Selected
                } else {
                    Kind::Quiet
                }))
                .on_press(Msg::Emoji(Event::ShowTones)),
                "Choose a skin tone"
            ),
            action(Icon::Close, "Close · Esc", Msg::Dismiss, p)
        ]
        .spacing(XS)
        .align_y(Center);
        let mut body = column![heading].spacing(SM);
        if picker.tones {
            let mut tones = Row::new();
            for (n, (_, name)) in TONES.iter().enumerate() {
                let icon = toned(hand, n as u8).as_str();
                tones = tones.push(tip(
                    cell(icon, 23, n == usize::from(tone), Event::Tone(n as u8)),
                    *name,
                ));
            }
            body = body.push(tones);
        }
        let page = picker.visible();
        let search = text_input("Find emoji by name or :shortcode:", &picker.query)
            .id("emoji-search")
            .style(input)
            .padding([SM, MD])
            .size(LABEL)
            .on_input(|q| Msg::Emoji(Event::Search(q)))
            .on_submit_maybe(page.first().map(|g| Msg::Emoji(Event::Choose(g))));
        let mut categories = Row::new().spacing(1);
        let mut section = "Search results";
        let searching = !picker.query.is_empty();
        for (group, icon, name) in CATEGORIES {
            let selected = !searching && picker.group == group;
            if selected {
                section = if group.is_none() && picker.has_recent() {
                    "Recent & quick picks"
                } else {
                    name
                };
            }
            categories =
                categories.push(tip(cell(icon, 18, selected, Event::Category(group)), name));
        }
        let mut title = row![
            text(section)
                .size(LABEL)
                .font(BOLD)
                .color(p.secondary)
                .width(Fill)
        ]
        .height(HIT)
        .align_y(Center)
        .spacing(XS);
        if picker.pages() > 1 {
            let arrow = |icon, desc: &str, by, enabled: bool| {
                tip(
                    button(container(glyph(icon, p.secondary, ICON)).center(HIT))
                        .style(control(Kind::Quiet))
                        .padding(0)
                        .on_press_maybe(enabled.then_some(Msg::Emoji(Event::Page(by)))),
                    desc,
                )
            };
            title = title
                .push(arrow(Icon::Left, "Previous page", -1, picker.page > 0))
                .push(
                    text(format!("{} / {}", picker.page + 1, picker.pages()))
                        .size(CAPTION)
                        .color(p.secondary),
                )
                .push(arrow(
                    Icon::Right,
                    "Next page",
                    1,
                    picker.page + 1 < picker.pages(),
                ));
        } else if searching {
            title = title.push(text(page.len().to_string()).size(CAPTION).color(p.muted));
        }
        body = body
            .push(search)
            .push(categories)
            .push(divider())
            .push(title);
        let mut grid = Column::new().spacing(XS);
        if page.is_empty() {
            grid = grid.push(
                container(
                    text("No matches. Try a different name or category.")
                        .size(LABEL)
                        .color(p.secondary),
                )
                .center_x(Fill)
                .center_y(EMOJI_CELL * 2),
            );
        }
        for (index, line) in page.chunks(COLUMNS).enumerate() {
            let mut row = Row::new().spacing(XS);
            for &base in line {
                let item = if searching && emojis::get(&picker.query) == Some(base) {
                    base
                } else {
                    toned(base, tone)
                };
                // Keep the whole grid free while browsing between choices.
                let step = EMOJI_CELL as f32 + XS;
                row = row.push(access::hint(
                    cell(item.as_str(), 24, false, Event::Choose(base)),
                    label(item),
                    index as f32 * step,
                    (4usize.saturating_sub(index)) as f32 * step,
                ));
            }
            for _ in line.len()..COLUMNS {
                row = row.push(space::horizontal());
            }
            grid = grid.push(row);
        }
        body.push(grid.height(EMOJI_CELL * 5 + 4 * XS as u32))
            .padding(iced::Padding {
                right: XS,
                ..Default::default()
            })
            .width(Fill)
            .into()
    }

    pub(super) fn suggestions<'a>(&self, choices: &'a emoji::Suggestions) -> View<'a> {
        let p = self.colors();
        let active = choices.choices[choices.active];
        let mut strip = Row::new().align_y(Center).spacing(XS);
        for (i, &base) in choices.choices.iter().enumerate() {
            let item = toned(base, self.prefs.tone);
            strip = strip.push(tip(
                button(container(text(item.as_str()).font(EMOJI).size(21)).center(HIT))
                    .padding(0)
                    .key(item.as_str())
                    .style(control(if choices.active == i {
                        Kind::Selected
                    } else {
                        Kind::Quiet
                    }))
                    .on_press(Msg::Emoji(Event::Complete(i))),
                label(item),
            ));
        }
        let hint = if let Some(code) = active.shortcode() {
            format!(":{code}:")
        } else {
            active.name().into()
        };
        let caption = row![
            text(short(&hint, 24))
                .size(CAPTION)
                .color(p.text)
                .width(Fill),
            text("↑ ↓   Tab to insert").size(CAPTION).color(p.secondary)
        ]
        .spacing(SM);
        container(column![strip, caption].spacing(XS))
            .width(Fill)
            .padding(SM)
            .style(move |_| surface(p.raised, RADIUS))
            .into()
    }
}
