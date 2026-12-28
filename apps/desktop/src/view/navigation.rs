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
    container(text(count).size(12).font(BOLD).color(p.on_accent))
        .padding([2, 6])
        .style(move |_| surface(ink, MD))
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
            let stripe = container(space::vertical().height(if active { 28 } else { 6 }))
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
            let home = section == Section::Home;
            let background = match section {
                Section::Home => brand::TILE,
                Section::Direct => p.direct,
                Section::Space(_) => p.raised,
            };
            let nav = button(face)
                .padding(0)
                .style(move |t, status| {
                    let mut style = control(Kind::Quiet)(t, status);
                    let idle = status == iced::widget::button::Status::Active;
                    if idle {
                        style.background = Some(background.into());
                    }
                    style.border.radius = if home || active || !idle {
                        brand::CORNER.into()
                    } else {
                        21.into()
                    };
                    style
                })
                .on_press(Msg::Section(section));
            tip(
                row![stripe, nav].spacing(7).align_y(Center),
                format!("{label}  ·  {n} unread"),
            )
        };
        let mut rail = column![
            item(
                logo(brand::MARK_SIDE).into(),
                Section::Home,
                "Russy home",
                self.navigation.home
            ),
            container(divider()).padding([0, 18]).width(RAIL)
        ]
        .spacing(13);
        for &(index, counts) in &self.navigation.spaces {
            let c = &self.rooms[index];
            let section = Section::Space(c.id.clone());
            let radius = if self.section == section {
                brand::CORNER
            } else {
                21.
            };
            rail = rail.push(item(
                self.rounded_face(
                    &c.name,
                    &c.id,
                    c.avatar.as_deref(),
                    brand::TILE_SIDE,
                    radius,
                ),
                section,
                &c.name,
                counts,
            ));
        }
        rail = rail.push(item(
            glyph(Icon::Chat, p.on_direct, 20),
            Section::Direct,
            "Direct messages",
            self.navigation.direct,
        ));
        rail = rail.push(
            container(tip(
                button(container(glyph(Icon::Plus, p.muted, 20)).center(brand::TILE_SIDE))
                    .padding(0)
                    .style(|t, status| {
                        let mut style = control(Kind::Soft)(t, status);
                        style.border.radius = if status == iced::widget::button::Status::Active {
                            21.into()
                        } else {
                            brand::CORNER.into()
                        };
                        style
                    })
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
        let heading = tip(
            button(
                row![
                    text(short(name, 16))
                        .font(BOLD)
                        .size(17)
                        .color(p.text)
                        .width(Fill),
                    glyph(Icon::Down, p.muted, 16)
                ]
                .spacing(SM)
                .align_y(Center),
            )
            .padding([SM, LG])
            .width(Fill)
            .style(control(Kind::Quiet))
            .on_press(Msg::Menu(Menu::Community)),
            name,
        );
        let shortcut = if cfg!(target_os = "macos") {
            "⌘ K"
        } else {
            "Ctrl K"
        };
        let search = text_input("Find room", &self.filter)
            .id("filter")
            .style(|t, status| {
                let mut style = input(t, status);
                style.background = tokens(t).search.into();
                if matches!(status, text_input::Status::Active) {
                    style.border.color = iced::Color::TRANSPARENT;
                }
                style
            })
            .size(LABEL)
            .padding(iced::Padding {
                left: 31.,
                right: 45.,
                top: SM,
                bottom: SM,
            })
            .on_input(Msg::Filter)
            .on_submit(Msg::First);
        let search = stack![
            search,
            row![
                glyph(Icon::Search, p.muted, 16),
                space::horizontal(),
                text(shortcut).size(12).color(p.muted)
            ]
            .padding([0, 9])
            .height(Fill)
            .align_y(Center)
        ];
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
                left: 10.,
                right: 10.,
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
                                text(title.to_uppercase())
                                    .size(12)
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
                    let icon = if c.direct || c.avatar.is_some() || c.space {
                        self.face(&c.name, &c.id, c.avatar.as_deref(), 24)
                    } else {
                        glyph(Icon::Hash, if selected { p.accent } else { p.muted }, ICON)
                    };
                    let label = text(short(&c.name, 17))
                        .size(15)
                        .color(if selected || c.unread > 0 {
                            p.text
                        } else {
                            p.secondary
                        })
                        .font(if selected || c.unread > 0 { BOLD } else { SANS })
                        .wrapping(text::Wrapping::None)
                        .width(Fill);
                    let line = row![
                        icon,
                        container(label).width(Fill).clip(true),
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
        let dot = container(space::horizontal())
            .width(13)
            .height(13)
            .style(move |_| {
                surface(ink, 7.).border(iced::Border::default().rounded(7).width(2).color(p.side))
            });
        let portrait = stack![
            self.face(name, id, self.account.avatar.as_deref(), 33),
            container(dot).align_bottom(Fill).align_right(Fill)
        ];
        let account = button(
            row![
                portrait,
                column![
                    container(
                        text(short(name, 13))
                            .size(15)
                            .color(p.text)
                            .font(BOLD)
                            .wrapping(text::Wrapping::None)
                    )
                    .width(Fill)
                    .clip(true),
                    text(status).size(12).color(p.muted)
                ]
                .width(Fill)
            ]
            .spacing(SM)
            .align_y(Center),
        )
        .padding([SM, XS])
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
