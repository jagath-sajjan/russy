use super::*;
use iced::widget::column;
use iced::widget::{mouse_area, stack};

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
        let by_id: std::collections::HashMap<_, _> =
            self.rooms.iter().map(|c| (c.id.as_str(), c)).collect();
        let item = |icon: View<'static>, section: Section, label: &str| {
            let active = section == self.section;
            let add = |(a, b): (u64, u64), c: &Channel| {
                (a.saturating_add(c.unread), b.saturating_add(c.mentions))
            };
            let (n, mentions) = if let Section::Space(id) = &section {
                by_id
                    .get(id.as_str())
                    .into_iter()
                    .flat_map(|r| r.children.iter())
                    .filter_map(|id| by_id.get(id.as_str()).copied())
                    .filter(|c| !c.space)
                    .fold((0, 0), add)
            } else {
                self.rooms
                    .iter()
                    .filter(|r| !r.space && (section == Section::Home || r.direct))
                    .fold((0, 0), add)
            };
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
            let mut face: View = container(icon).center(44).into();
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
                glyph(Icon::Brand, p.accent, 28),
                Section::Home,
                "Russy home"
            ),
            item(
                glyph(Icon::Chat, p.secondary, 23),
                Section::Direct,
                "Direct messages"
            ),
            container(divider()).padding([XS, LG]).width(RAIL)
        ]
        .spacing(SM);
        for c in self.rooms.iter().filter(|r| r.space && !r.invited) {
            rail = rail.push(item(
                self.face(&c.name, &c.id, c.avatar.as_deref(), FACE),
                Section::Space(c.id.clone()),
                &c.name,
            ));
        }
        rail = rail.push(
            container(tip(
                button(container(glyph(Icon::Plus, p.accent, 22)).center(44))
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
    pub(super) fn parent(&self) -> Option<&Channel> {
        self.rooms
            .iter()
            .find(|r| matches!(&self.section,Section::Space(id) if id==&r.id))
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
        let mut groups: [Vec<&Channel>; 4] = Default::default();
        for c in self.filtered() {
            groups[if c.invited {
                0
            } else if c.space {
                1
            } else if c.direct {
                3
            } else {
                2
            }]
            .push(c)
        }
        let mut body = Column::new().spacing(XS).padding([SM, SM]).width(Fill);
        if groups.iter().all(Vec::is_empty) {
            body = body
                .push(container(text("No rooms here yet").size(LABEL).color(p.muted)).padding(SM))
                .push(entry(
                    Icon::Plus,
                    "Join or create",
                    Msg::Show(Panel::Explore),
                    p,
                ))
        }
        for (title, rooms) in ["Invitations", "Spaces", "Channels", "Direct messages"]
            .into_iter()
            .zip(groups)
        {
            if rooms.is_empty() {
                continue;
            }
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
                .padding([0., SM]),
            );
            for c in rooms {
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
                let b = button(container(line).center_y(26))
                    .padding([XS, SM])
                    .width(Fill)
                    .style(control(if selected {
                        Kind::Selected
                    } else {
                        Kind::Quiet
                    }))
                    .on_press(Self::target(c));
                body = body.push(tip(
                    mouse_area(b).on_right_press(Msg::Menu(Menu::Channel(c.id.clone()))),
                    &c.name,
                ));
            }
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
            list(body).height(Fill),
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
    pub(crate) fn filtered(&self) -> impl Iterator<Item = &Channel> {
        let children = self
            .parent()
            .map(|r| r.children.iter().collect::<std::collections::HashSet<_>>());
        let query = self.filter.to_lowercase();
        self.rooms.iter().filter(move |c| {
            (!c.space || c.invited || children.is_some())
                && (match &self.section {
                    Section::Space(id) => {
                        &c.id != id && children.as_ref().is_some_and(|set| set.contains(&c.id))
                    }
                    Section::Direct => c.direct,
                    Section::Home => true,
                })
                && (query.is_empty() || c.name.to_lowercase().contains(&query))
        })
    }
    pub(crate) fn target(c: &Channel) -> Msg {
        if c.space && !c.invited {
            Msg::Section(Section::Space(c.id.clone()))
        } else {
            Msg::Select(c.id.clone())
        }
    }
}
