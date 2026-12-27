use super::*;
use iced::widget::column;
use iced::widget::{mouse_area, stack};
use room_list::{Counts, Row, Window};

fn indicator(n: u64, mentions: u64, p: &Tokens) -> View<'static> {
    let ink = if mentions > 0 { p.error } else { p.accent };
    if n == 0 && mentions == 0 {
        return space::horizontal().width(0).into();
    }
    let count = if mentions > 0 {
        format!("@{mentions}")
    } else {
        n.to_string()
    };
    container(text(count).size(12).font(BOLD).color(ink))
        .padding([2, 6])
        .style(move |_| surface(ink.scale_alpha(0.12), MD))
        .into()
}

impl App {
    pub(super) fn rail(&self) -> View<'_> {
        let p = self.colors();
        let item = |icon: View<'static>, section: Section, label: &str, counts: Counts| {
            let active = section == self.section;
            let Counts {
                unread: n,
                mentions,
            } = counts;
            let mark = if active {
                p.accent
            } else if n > 0 {
                p.secondary
            } else {
                iced::Color::TRANSPARENT
            };
            let stripe = container(space::vertical().height(if active { 24 } else { 6 }))
                .width(4)
                .style(move |_| surface(mark, XS));
            let mut face: View = container(icon).center(brand::TILE_SIDE).into();
            if mentions > 0 {
                face = stack![
                    face,
                    container(indicator(n, mentions, p))
                        .align_right(Fill)
                        .align_bottom(Fill)
                ]
                .into();
            }
            let nav = button(face)
                .padding(0)
                .style(control(if active { Kind::Selected } else { Kind::Quiet }))
                .on_press(Msg::Section(section));
            tip(
                row![stripe, nav].spacing(SM).align_y(Center),
                format!("{label}  ·  {n} unread"),
            )
        };
        let mut rail = column![
            item(
                glyph(Icon::Brand, p.accent, brand::MARK_SIDE),
                Section::Home,
                "Russy home",
                self.navigation.home
            ),
            item(
                glyph(Icon::Chat, p.secondary, 23),
                Section::Direct,
                "Direct messages",
                self.navigation.direct
            ),
            container(divider()).padding([XS, LG]).width(RAIL)
        ]
        .spacing(SM);
        for &(index, counts) in &self.navigation.spaces {
            let c = &self.rooms[index];
            rail = rail.push(item(
                self.face(&c.name, &c.id, c.avatar.as_deref(), FACE),
                Section::Space(c.id.clone()),
                &c.name,
                counts,
            ));
        }
        rail = rail.push(
            container(tip(
                button(container(glyph(Icon::Plus, p.accent, 22)).center(brand::TILE_SIDE))
                    .padding(0)
                    .style(control(Kind::Soft))
                    .on_press(Msg::Show(Panel::Explore)),
                "Join or create a room or Space",
            ))
            .center_x(RAIL),
        );
        container(list(rail).height(Fill))
            .width(RAIL)
            .padding([MD, 0.])
            .height(Fill)
            .style(move |_| surface(p.rail, 0.))
            .into()
    }
    pub(super) fn channels<'a>(&'a self, client: &'a Client) -> View<'a> {
        let p = self.colors();
        let parent = self.parent();
        let name = parent
            .map(|r| r.name.as_str())
            .unwrap_or(if self.section == Section::Home {
                "All rooms"
            } else {
                "Direct messages"
            });
        let icon = if let Some(r) = parent {
            self.face(name, &r.id, r.avatar.as_deref(), 26)
        } else {
            glyph(
                if self.section == Section::Home {
                    Icon::Space
                } else {
                    Icon::Chat
                },
                p.accent,
                20,
            )
        };
        let heading = tip(
            button(
                row![
                    icon,
                    text(short(name, 19)).font(BOLD).size(BODY).width(Fill),
                    glyph(Icon::Down, p.secondary, ICON)
                ]
                .spacing(SM)
                .align_y(Center),
            )
            .padding(MD)
            .width(Fill)
            .style(control(Kind::Quiet))
            .on_press(Msg::Menu(Menu::Community)),
            name,
        );
        let search = text_input("Find a room…", &self.filter)
            .id("filter")
            .style(input)
            .size(LABEL)
            .padding([SM, MD])
            .on_input(Msg::Filter)
            .on_submit(Msg::First);
        let rows = &self.navigation.rows;
        let range = self.navigation.window.range(rows.len());
        // Use a regular column for mixed heading and channel widget types.
        // Virtual padding preserves the scrollbar length across window changes.
        let mut body = Column::new()
            .spacing(XS)
            .width(Fill)
            .padding(iced::Padding {
                top: SM + range.start as f32 * ROW_STEP,
                bottom: SM + (rows.len() - range.end) as f32 * ROW_STEP,
                left: SM,
                right: SM,
            });
        if rows.is_empty() {
            body = body
                .push(
                    container(
                        text(if self.filter.trim().is_empty() {
                            "No rooms here yet"
                        } else {
                            "No matching rooms"
                        })
                        .size(LABEL)
                        .color(p.muted),
                    )
                    .padding(SM),
                )
                .push(entry(
                    Icon::Plus,
                    "Join or create",
                    Msg::Show(Panel::Explore),
                    p,
                ));
        }
        for i in range {
            match rows[i] {
                Row::Heading(title) => {
                    body = body.push(
                        container(
                            row![
                                text(title)
                                    .size(CAPTION)
                                    .font(BOLD)
                                    .color(p.muted)
                                    .width(Fill),
                                action(Icon::Plus, "Join or create", Msg::Show(Panel::Explore), p)
                            ]
                            .align_y(Center),
                        )
                        .center_y(ROOM_HEIGHT)
                        .padding([0., SM]),
                    );
                }
                Row::Room(index) => {
                    let c = &self.rooms[index];
                    let selected = c.id == self.selected;
                    let ink = if selected {
                        p.accent
                    } else if c.unread > 0 {
                        p.text
                    } else {
                        p.secondary
                    };
                    let icon = if c.direct || c.avatar.is_some() || c.space {
                        self.face(&c.name, &c.id, c.avatar.as_deref(), 24)
                    } else {
                        container(glyph(Icon::Hash, ink, ICON)).center_x(24).into()
                    };
                    let label = text(short(&c.name, 21))
                        .size(15)
                        .color(if selected { p.text } else { ink })
                        .font(if c.unread > 0 { BOLD } else { SANS })
                        .width(Fill);
                    let line = row![
                        icon,
                        label,
                        indicator(
                            if self.prefs.hide_counts { 0 } else { c.unread },
                            c.mentions,
                            p
                        )
                    ]
                    .spacing(SM)
                    .align_y(Center);
                    let b = button(container(line).center_y(ROOM_HEIGHT - 2. * XS))
                        .padding([XS, SM])
                        .width(Fill)
                        .style(control(if selected {
                            Kind::Selected
                        } else {
                            Kind::Quiet
                        }))
                        .key(&c.id)
                        .on_press(Self::target(c));
                    body = body.push(tip(
                        mouse_area(b).on_right_press(Msg::Menu(Menu::Channel(c.id.clone()))),
                        &c.name,
                    ));
                }
            }
        }
        let mut scroll = list(body).id("rooms").height(Fill);
        if rows.len() > Window::THRESHOLD {
            scroll = scroll.on_scroll(|view| {
                Msg::RoomsScrolled(Window::at(view.absolute_offset().y, view.bounds().height))
            });
        }
        let id = client.user_id().map_or("", |id| id.as_str());
        let name = self
            .account
            .name
            .as_deref()
            .unwrap_or_else(|| client.user_id().map_or("Account", |id| id.localpart()));
        let (status, ink) = match self.connection {
            Connection::Online => ("Connected", p.success),
            Connection::Retry(_) => ("Reconnecting…", p.warning),
            _ => ("Syncing…", p.muted),
        };
        let account = button(
            row![
                self.face(name, id, self.account.avatar.as_deref(), FACE),
                column![
                    text(short(name, 15)).size(LABEL).font(BOLD),
                    text(status).size(CAPTION).color(ink)
                ]
                .width(Fill),
                glyph(Icon::Down, p.secondary, 14)
            ]
            .spacing(MD)
            .align_y(Center),
        )
        .padding(MD)
        .width(Fill)
        .style(control(Kind::Quiet))
        .on_press(Msg::Menu(Menu::Account));
        container(column![
            container(heading).center_y(HEADER),
            divider(),
            container(search).padding([MD, MD]),
            scroll,
            divider(),
            row![
                container(tip(account, id)).width(Fill),
                action(Icon::Settings, "Settings", Msg::Settings(Page::Account), p)
            ]
            .align_y(Center)
            .padding([XS, SM])
        ])
        .width(if self.narrow() {
            iced::Length::Fill
        } else {
            SIDE.into()
        })
        .height(Fill)
        .style(move |_| surface(p.side, 0.))
        .into()
    }
    pub(crate) fn target(c: &Channel) -> Msg {
        if c.space && !c.invited {
            Msg::Section(Section::Space(c.id.clone()))
        } else {
            Msg::Select(c.id.clone())
        }
    }
}
