use super::*;
use iced::widget::column;

impl App {
    pub(crate) fn narrow(&self) -> bool {
        self.width > 0. && self.width < NARROW
    }
    pub(crate) fn view(&self) -> View<'_> {
        let Some(client) = self.client.as_ref() else {
            return self.login_view();
        };
        let p = self.colors();
        let mut layout = row![];
        if self.panel == Panel::Account {
            layout = layout.push(self.account_view(client));
        } else {
            layout = layout.push(self.rail());
            if !self.hidden {
                layout = layout.push(self.channels(client)).push(vertical_divider());
            }
            if self.hidden || !self.narrow() {
                let body = match self.panel {
                    Panel::Members => self.people_panel(),
                    Panel::Chat => self.chat_view(),
                    Panel::Account => container(self.account_view(client)).padding(LG).into(),
                    Panel::Room => container(self.room_view()).padding(XL).into(),
                    Panel::Explore => container(self.explore()).padding(XL).into(),
                };
                if self.people && self.panel == Panel::Chat && self.width < WIDE {
                    layout = layout.push(self.people_panel());
                } else {
                    layout = layout.push(
                        container(body)
                            .width(Fill)
                            .height(Fill)
                            .style(move |_| surface(p.chat, 0.)),
                    );
                    if self.people && self.panel == Panel::Chat {
                        layout = layout
                            .push(vertical_divider())
                            .push(container(self.people_panel()).width(PEOPLE));
                    }
                }
            }
        }
        let modal =
            self.menu.is_some() || self.images.viewer().is_some() || self.comparison.is_some();
        let mut screen = stack![access::background(layout, modal)];
        if !self.notice.is_empty() && !modal {
            let toast = container(
                row![
                    text(self.notice).size(LABEL),
                    action(Icon::Close, "Dismiss", Msg::Dismiss, p)
                ]
                .align_y(Center)
                .spacing(SM),
            )
            .padding([XS, MD])
            .style(panel);
            screen = screen.push(
                container(toast)
                    .align_right(Fill)
                    .align_bottom(Fill)
                    .padding([HEADER as f32, MD]),
            );
        }
        if let Some(menu) = &self.menu {
            screen = screen.push(self.dialog(self.menu_view(menu)));
        }
        if let Some(active) = self.images.viewer() {
            screen = screen.push(self.viewer(active));
        }
        if let Some(c) = &self.comparison {
            screen = screen.push(self.dialog(self.comparison(c)));
        }
        screen.into()
    }
    pub(super) fn dialog<'a>(&self, body: View<'a>) -> View<'a> {
        let shade = mouse_area(
            container(space::horizontal())
                .height(Fill)
                .style(|_| surface(iced::Color::BLACK.scale_alpha(0.42), 0.)),
        )
        .on_press(Msg::Dismiss);
        let width = if matches!(self.menu, Some(Menu::Emoji(_) | Menu::Gifs)) {
            PICKER_WIDTH
        } else {
            344
        };
        let content = container(opaque(
            container(body).style(panel).max_width(width).padding(MD),
        ))
        .padding(MD)
        .center(Fill);
        opaque(stack![shade, content])
    }
    pub(super) fn menu_view<'a>(&'a self, menu: &'a Menu) -> View<'a> {
        let p = self.colors();
        let mut options = column![].spacing(XS);
        match menu {
            Menu::Forget => {
                let explanation = "You will lose access to local keys and cached history. This does not revoke the device on your homeserver.";
                options = options
                    .push(title("Forget this session?"))
                    .push(text(explanation))
                    .push(
                        button("Forget session")
                            .padding(SM)
                            .style(control(Kind::Danger))
                            .on_press(Msg::Forget),
                    );
            }

            Menu::Account => {
                options = options
                    .push(entry(
                        Icon::Settings,
                        "My account",
                        Msg::Settings(Page::Account),
                        p,
                    ))
                    .push(entry(
                        Icon::Lock,
                        "Devices and trust",
                        Msg::Settings(Page::Devices),
                        p,
                    ))
                    .push(entry(Icon::Close, "Sign out…", Msg::Menu(Menu::Logout), p));
            }

            Menu::Revoke(id) => {
                options = options
                    .push(title("Sign out device?"))
                    .push(text(id))
                    .push(text(
                        "Make sure you have a separate copy of your recovery key.",
                    ))
                    .push(
                        button("Sign out device")
                            .padding(SM)
                            .style(control(Kind::Danger))
                            .on_press(Msg::Revoke(id.clone())),
                    );
            }
            Menu::Logout => {
                let explanation = "Check your key backup first. Local history and drafts will become inaccessible.";
                options = options
                    .push(title("Sign out of Russy?"))
                    .push(text(explanation))
                    .push(
                        button("Sign out")
                            .padding(SM)
                            .style(control(Kind::Danger))
                            .on_press(Msg::Logout),
                    );
            }

            Menu::Message => {
                if let Some(line) = self.picked() {
                    return self.tools(line, true);
                }
            }
            Menu::Reactions(id, page) => {
                if let Some(line) = self.lines.iter().find(|l| &l.id == id) {
                    return self.reaction_list(line, *page);
                }
                options = options.push(text("Message unavailable."));
            }
            Menu::Gifs => return list(self.gif_picker()).into(),
            Menu::Emoji(id) => return list(self.picker(id.as_ref())).into(),
            Menu::Remove(id) => {
                options = options
                    .push(title("Remove message?"))
                    .push(text("This cannot be undone."))
                    .push(
                        button("Remove")
                            .style(control(Kind::Danger))
                            .padding(SM)
                            .on_press(Msg::Act(Action::Redact(id.clone()))),
                    );
            }

            Menu::Community => {
                if let Some(space) = self.parent() {
                    options = options.push(entry(
                        Icon::Settings,
                        "Space details",
                        Msg::Details(space.id.clone()),
                        p,
                    ));
                }
                options = options
                    .push(entry(
                        Icon::Plus,
                        "Join or create",
                        Msg::Show(Panel::Explore),
                        p,
                    ))
                    .push(entry(
                        Icon::Settings,
                        "Account settings",
                        Msg::Show(Panel::Account),
                        p,
                    ));
            }
            Menu::Channel(id) => {
                if let Some(c) = self.room_by_id(id) {
                    options = options
                        .push(text(&c.name).font(BOLD))
                        .push(entry(Icon::Chat, "Open", Self::target(c), p))
                        .push(entry(
                            Icon::Settings,
                            "Details",
                            Msg::Details(id.clone()),
                            p,
                        ));
                }
            }
            Menu::Room => {
                options = options.push(entry(
                    Icon::Settings,
                    "Room details",
                    Msg::Show(Panel::Room),
                    p,
                ));
                if self.timeline.is_some() {
                    options = options.push(entry(
                        Icon::Check,
                        "Mark read · public receipt",
                        Msg::Act(Action::Read),
                        p,
                    ));
                }
            }
        }
        options
            .push(entry(Icon::Close, "Cancel", Msg::Dismiss, p))
            .into()
    }
    pub(super) fn header<'a>(&'a self, c: &'a Channel) -> View<'a> {
        let p = self.colors();
        let topic = c.room.topic().unwrap_or_default();
        let mut name = column![tip(
            text(short(&c.name, if self.narrow() { 14 } else { 28 }))
                .font(BOLD)
                .size(17),
            &c.name
        )]
        .width(Fill);
        if !topic.is_empty() && !self.narrow() {
            name = name.push(tip(
                text(short(&topic, 36)).size(CAPTION).color(p.muted),
                topic,
            ));
        }
        let mut head = row![action(Icon::Menu, "Toggle rooms", Msg::ToggleNav, p)]
            .align_y(Center)
            .spacing(6);
        if !self.narrow() {
            head = head.push(if c.avatar.is_some() {
                self.face(&c.name, &c.id, c.avatar.as_deref(), FACE)
            } else {
                container(glyph(Icon::Hash, p.muted, 20))
                    .center_x(22)
                    .into()
            });
        }
        let encrypted = c.room.encryption_state() == matrix_sdk::EncryptionState::Encrypted;
        head = head.push(name).push(tip(
            glyph(
                if encrypted { Icon::Lock } else { Icon::Alert },
                if encrypted { p.muted } else { p.warning },
                ICON,
            ),
            crypto::label(&c.room),
        ));
        if self.timeline.is_some() {
            head = head
                .push(action(Icon::Search, "Search loaded messages", Msg::Find, p))
                .push(action(Icon::People, "Toggle members", Msg::TogglePeople, p));
        }
        if !self.narrow() {
            head = head.push(action(
                Icon::Settings,
                "Room settings",
                Msg::Show(Panel::Room),
                p,
            ));
        }
        head.push(action(Icon::More, "Room actions", Msg::Menu(Menu::Room), p))
            .height(HEADER)
            .padding([0., MD])
            .into()
    }
}
