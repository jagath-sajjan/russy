use super::*;
use chat::Delivery;
use iced::{
    Center, Element, Fill,
    widget::{
        Column, Row, button, column, container, row, rule, scrollable, space, text, text_input,
        tooltip,
    },
};

type View<'a> = Element<'a, Msg>;
use design::*;
fn minor(label: &str, msg: Msg) -> View<'_> {
    button(text(label).size(LABEL))
        .style(control(Kind::Soft))
        .padding([7, 11])
        .on_press(msg)
        .into()
}

fn title(s: &str) -> View<'_> {
    text(s).font(BOLD).size(HEADING).into()
}

fn short(s: &str, max: usize) -> String {
    let mut value: String = s
        .chars()
        .filter(|c| !c.is_control())
        .take(max + 1)
        .collect();
    if value.chars().count() > max {
        value.pop();
        value.push('…')
    }
    value
}

impl App {
    pub fn view(&self) -> View<'_> {
        let Some(client) = self.client.as_ref() else {
            return self.login_view();
        };
        let mut rail = column![text("R").font(BOLD).size(28).style(text::primary)]
            .spacing(10)
            .align_x(Center);
        let nav = |label: String, section: Section| {
            let active = section == self.section;
            button(text(label).size(LABEL).font(BOLD).center().width(Fill))
                .width(52)
                .padding([12, 2])
                .style(if active {
                    control(Kind::Selected)
                } else {
                    control(Kind::Soft)
                })
                .on_press(Msg::Section(section))
        };
        rail = rail
            .push(nav("All".into(), Section::Home))
            .push(nav("DM".into(), Section::Direct))
            .push(rule::horizontal(1));
        for r in self.rooms.iter().filter(|c| c.space && !c.invited) {
            rail = rail.push(
                tooltip(
                    nav(
                        r.name.chars().take(2).collect::<String>().to_uppercase(),
                        Section::Space(r.id.clone()),
                    ),
                    text(&r.name),
                    tooltip::Position::Right,
                )
                .style(panel),
            );
        }
        let parent = match &self.section {
            Section::Space(id) => self.rooms.iter().find(|r| &r.id == id),
            _ => None,
        };
        let name = parent
            .map(|c| c.name.as_str())
            .unwrap_or(if self.section == Section::Direct {
                "Direct messages"
            } else {
                "All rooms"
            });
        let mut empty = true;
        let mut channels = Column::new().spacing(XS);
        let query = self.filter.to_lowercase();
        for c in &self.rooms {
            if (!c.invited && c.space && parent.is_none())
                || !self.section.includes(
                    c.direct,
                    &c.id,
                    parent.map_or(&[], |r| r.children.as_slice()),
                )
                || !c.name.to_lowercase().contains(&query)
            {
                continue;
            }
            let prefix = if c.invited {
                "Invite · "
            } else if c.space {
                "› "
            } else if c.direct {
                "@ "
            } else {
                "# "
            };
            let target = if c.space && !c.invited {
                Msg::Section(Section::Space(c.id.clone()))
            } else {
                Msg::Select(c.id.clone())
            };
            let mut label = row![
                text(format!("{prefix}{}", short(&c.name, 21)))
                    .size(15)
                    .width(Fill)
            ]
            .spacing(XS);
            if c.unread > 0 {
                label = label.push(text(c.unread.to_string()).font(BOLD).size(CAPTION))
            }
            empty = false;
            channels = channels.push(
                button(label)
                    .width(Fill)
                    .padding(9)
                    .style(if self.selected == c.id {
                        control(Kind::Selected)
                    } else {
                        control(Kind::Quiet)
                    })
                    .on_press(target),
            );
        }
        if empty {
            channels = channels.push(text("No matching rooms").size(LABEL))
        }
        let status = match self.connection {
            Connection::Online => "Online".into(),
            Connection::Retry(_) => {
                format!("Reconnecting in {}s", self.connection.delay().as_secs())
            }
            _ => "Syncing…".into(),
        };
        let mut side = column![
            minor("Join or create", Msg::Show(Panel::Explore)),
            title(name),
            text_input("Find a room", &self.filter)
                .style(input)
                .on_input(Msg::Filter)
                .padding(9)
        ]
        .spacing(MD);
        if let Some(p) = parent {
            side = side.push(minor("Space details", Msg::Select(p.id.clone())))
        }
        let side = side
            .push(scrollable(channels).height(Fill))
            .push(rule::horizontal(1))
            .push(text(status).size(CAPTION).style(text::primary))
            .push(
                button(
                    row![
                        text(short(client.user_id().map_or("", |u| u.as_str()), 16))
                            .size(LABEL)
                            .width(Fill),
                        text("Settings").size(CAPTION)
                    ]
                    .align_y(Center),
                )
                .width(Fill)
                .padding(8)
                .on_press(Msg::Show(Panel::Account))
                .style(control(Kind::Soft)),
            );
        let body = match self.panel {
            Panel::Chat => self.chat_view(),
            Panel::Account => self.account_view(client),
            Panel::Room => self.room_view(),
            Panel::Explore => self.explore(),
        };
        let mut center = column![].spacing(10);
        if !self.notice.is_empty() {
            center = center.push(text(self.notice).style(text::danger))
        }
        row![
            container(scrollable(rail))
                .width(RAIL)
                .style(|t| surface(tokens(t).rail, 0.))
                .padding(10)
                .height(Fill),
            container(side)
                .width(SIDE)
                .padding(14)
                .height(Fill)
                .style(|t| surface(tokens(t).side, 0.)),
            container(center.push(body))
                .padding(18)
                .height(Fill)
                .width(Fill)
        ]
        .into()
    }

    fn login_view(&self) -> View<'_> {
        let mut form = column![
            text("R U S S Y").size(BODY).font(BOLD).style(text::primary),
            text("Welcome").size(34).font(BOLD)
        ]
        .spacing(LG);
        if self.busy {
            form = form.push(text(if self.methods.is_some() {
                "Signing in… Complete any browser prompts."
            } else {
                "Connecting…"
            }));
        } else if self.restore_error {
            form=form.push(minor("Retry restore",Msg::Restore)).push(text("Forgetting removes access to local keys and messages. Check your backup first.")).push(button("Forget local session").style(control(Kind::Danger)).on_press(Msg::Forget));
        } else if let Some(m) = &self.methods {
            form = form
                .push(text("Confirm your Matrix homeserver"))
                .push(text(&m.url).font(BOLD));
            if m.sso {
                form = form.push(
                    button("Continue in browser")
                        .padding(12)
                        .width(Fill)
                        .on_press(Msg::Login(true)),
                )
            }
            if m.password {
                form = form
                    .push(
                        text_input("@you:server or username", &self.user)
                            .style(input)
                            .on_input(Msg::User)
                            .on_submit(Msg::Tab(false))
                            .padding(12),
                    )
                    .push(
                        text_input("Password", &self.secret)
                            .style(input)
                            .secure(true)
                            .on_input(Msg::Secret)
                            .on_submit(Msg::Login(false))
                            .padding(12),
                    )
                    .push(
                        button("Sign in")
                            .width(Fill)
                            .padding(12)
                            .on_press(Msg::Login(false)),
                    );
            } else if !m.sso {
                form = form.push(text("This server offers no supported sign-in method."))
            }
            form = form.push(minor("Change server", Msg::Reset));
        } else {
            form = form
                .push(text("Enter your Matrix server name or HTTPS URL."))
                .push(
                    text_input("matrix.org", &self.server)
                        .style(input)
                        .on_input(Msg::Server)
                        .on_submit(Msg::Discover)
                        .padding(12),
                )
                .push(
                    button("Continue")
                        .style(control(Kind::Primary))
                        .padding(12)
                        .width(Fill)
                        .on_press(Msg::Discover),
                );
        }
        if !self.notice.is_empty() {
            form = form.push(text(self.notice).style(text::danger))
        }
        form = form.push(text("Desktop alpha   /   One session on this device").size(CAPTION));
        container(container(form).max_width(428).padding(XL).style(panel))
            .center(Fill)
            .into()
    }

    fn account_view<'a>(&'a self, client: &'a Client) -> View<'a> {
        scrollable(column![
            row![title("Account"),space::horizontal(),minor("Close",Msg::Back)],
            text(client.user_id().map_or("",|u|u.as_str())),text(client.homeserver().to_string()),
            title("Appearance"),minor(if self.appearance.resolve(self.system){"Use dark theme"}else{"Use light theme"},Msg::Theme),
            title("Device & security"),text(format!("Device   {}",client.device_id().map_or("",|d|d.as_str()))),
            text(&self.security),text("Interactive device verification is unavailable. Use an existing recovery key to restore secrets.").size(LABEL),
            text_input("Recovery key",&self.secret).secure(true).on_input(Msg::Secret).padding(10),
            row![button("Recover keys").on_press_maybe((!self.secret.is_empty()).then_some(Msg::Recover)),minor("Enable backup",Msg::Backup),minor("Refresh",Msg::Show(Panel::Account))].spacing(SM),
            rule::horizontal(1),text("Back up your keys before signing out. Local history will become inaccessible.").size(LABEL),
            button("Sign out").style(control(Kind::Danger)).on_press(Msg::Logout)
        ].spacing(LG).padding(12)).into()
    }

    fn explore(&self) -> View<'_> {
        let mut body = column![
            row![
                title("Explore Matrix"),
                space::horizontal(),
                minor("Close", Msg::Back)
            ],
            text_input("Name, #alias:server or !room:server", &self.field)
                .style(input)
                .on_input(Msg::Field)
                .padding(10),
            row![
                minor("Search directory", Msg::Search),
                minor("Join address", Msg::Join(self.field.clone()))
            ]
            .spacing(SM),
            rule::horizontal(1),
            text("Create a private, unencrypted room or Space using the name above."),
            text(if matches!(self.section, Section::Space(_)) {
                "Will be linked under the selected Space."
            } else {
                "No parent Space."
            }),
            row![
                minor("Create room", Msg::Create(false)),
                minor("Create Space", Msg::Create(true))
            ]
            .spacing(SM),
            rule::horizontal(1)
        ]
        .spacing(14);
        for (name, address) in &self.results {
            body = body.push(row![
                column![text(name), text(address).size(CAPTION)].width(Fill),
                minor("Join", Msg::Join(address.clone()))
            ]);
        }
        scrollable(body).into()
    }

    fn room_view(&self) -> View<'_> {
        let Some(c) = self.current() else {
            return minor("Back", Msg::Back);
        };
        let mut body = column![
            row![
                title(&c.name),
                space::horizontal(),
                minor("Close", Msg::Back)
            ],
            text(&c.id),
            text(format!(
                "{} members   /   {}",
                c.members,
                crypto::label(&c.room)
            )),
            text(c.room.topic().unwrap_or_default())
        ]
        .spacing(LG);
        if c.invited {
            body = body.push(button("Accept invitation").on_press(Msg::Accept))
        }
        if !c.invited {
            body = body
                .push(
                    text_input("@user:server or new topic", &self.field)
                        .style(input)
                        .padding(9)
                        .on_input(Msg::Field),
                )
                .push(
                    row![
                        minor("Invite", Msg::Change(Change::Invite, self.field.clone())),
                        minor("Set topic", Msg::Change(Change::Topic, self.field.clone())),
                        minor("Members", Msg::Members)
                    ]
                    .spacing(SM),
                );
            if let Some((action, id)) = &self.pending {
                let label = if matches!(action, Change::Ban) {
                    "Ban"
                } else {
                    "Kick"
                };
                body = body.push(text(format!("{label} {id}?"))).push(
                    button("Confirm")
                        .style(control(Kind::Danger))
                        .on_press(Msg::Change(*action, id.clone())),
                );
            }
            for person in self.members.iter().take(200) {
                let mut line = row![
                    text(format!("{}  •  {}", person.id, person.power))
                        .size(LABEL)
                        .width(Fill)
                ]
                .spacing(6);
                if person.kick {
                    line = line.push(minor("Kick", Msg::Confirm(Change::Kick, person.id.clone())))
                }
                if person.ban {
                    line = line.push(minor("Ban", Msg::Confirm(Change::Ban, person.id.clone())))
                }
                body = body.push(line);
            }
        }
        scrollable(body).into()
    }
    fn chat_view(&self) -> View<'_> {
        let Some(c) = self.current() else {
            return container(
                column![
                    title("Your conversations"),
                    text("Pick a room or browse a Space from the left.")
                ]
                .spacing(MD),
            )
            .center(Fill)
            .into();
        };
        let mut head = Row::new().height(HEADER).align_y(Center).spacing(10);
        if let Some(h) = &self.avatar {
            head = head.push(iced::widget::image(h.clone()).width(36).height(36))
        }
        head = head.push(
            column![
                text(short(&c.name, 34)).font(BOLD).size(19),
                text(crypto::label(&c.room)).size(CAPTION)
            ]
            .width(Fill),
        );
        if self.timeline.is_some() {
            head = head.push(minor("Mark read", Msg::Act(Action::Read)))
        }
        head = head.push(minor("Details", Msg::Show(Panel::Room)));
        let mut body = column![head, rule::horizontal(1)].spacing(MD);
        if self.timeline.is_none() {
            if self.loading {
                body = body.push(text("Opening conversation…"))
            } else {
                body = body.push(minor("Open room", Msg::Select(c.id.clone())))
            }
            return body.into();
        }
        let range = client_core::page(self.lines.len(), self.back);
        let mut list = Column::new().spacing(5).padding(6).width(Fill);
        if self.loading {
            list = list.push(text("Loading history…"))
        } else if range.start > 0 || (!self.end && self.lines.len() < 500) {
            list = list.push(minor("Earlier messages", Msg::More))
        } else {
            list = list.push(
                text(if self.end {
                    "Start of history"
                } else {
                    "Showing the latest 500 messages"
                })
                .size(CAPTION),
            )
        }
        if self.lines.is_empty() {
            list = list.push(text("No messages loaded yet."))
        }
        for line in &self.lines[range] {
            let time = jiff::Timestamp::from_millisecond(line.time as i64)
                .map(|t| t.strftime("%b %d  %H:%M UTC").to_string())
                .unwrap_or_default();
            let state = match line.delivery {
                Delivery::Failed => "  •  Failed",
                Delivery::Queued => "  •  Queued",
                Delivery::Sent if line.own => "  •  Sent",
                _ => "",
            };
            let mut detail = column![
                text(&line.sender)
                    .font(BOLD)
                    .size(LABEL)
                    .style(text::primary),
                text(format!(
                    "{time}{state}{}{}",
                    if line.edited { "  •  edited" } else { "" },
                    line.warning
                ))
                .size(12)
            ]
            .spacing(3);
            if let Some(reply) = &line.reply {
                let preview = self
                    .lines
                    .iter()
                    .find(|l| matches!(&l.id,ItemId::EventId(e) if e.as_str()==reply))
                    .map(|l| short(&l.body, 62))
                    .unwrap_or_else(|| short(reply, 28));
                detail = detail.push(text(format!("↳ {preview}")).size(CAPTION))
            }
            detail = detail.push(text(&line.body).size(BODY));
            if !line.reactions.is_empty() {
                detail = detail.push(text(&line.reactions).size(LABEL))
            }
            if line.receipts > 0 {
                detail = detail.push(text(format!("Read by {}", line.receipts)).size(12))
            }
            let picked = self.picked.as_ref() == Some(&line.id);
            list = list.push(
                button(detail)
                    .padding(10)
                    .width(Fill)
                    .style(if picked {
                        control(Kind::Soft)
                    } else {
                        control(Kind::Quiet)
                    })
                    .on_press(Msg::Pick(line.id.clone())),
            );
        }
        body = body.push(scrollable(list).id("history").height(Fill));
        if self.back > 0 {
            body = body.push(minor("Jump to latest", Msg::Latest))
        }
        if let Some(l) = self.picked() {
            let mut actions = row![minor("Close", Msg::Back)].spacing(5);
            if l.delivery == Delivery::Failed {
                actions = actions.push(minor("Retry", Msg::Retry))
            }
            if matches!(l.id, ItemId::EventId(_)) {
                actions = actions.push(minor("Reply", Msg::Reply)).push(minor(
                    "+1",
                    Msg::Act(Action::React(l.id.clone(), "👍".into())),
                ));
                if l.editable && l.media.is_none() {
                    actions = actions.push(minor("Edit", Msg::Edit))
                }
                if l.media.is_some() {
                    actions = actions.push(minor("Save", Msg::Save))
                }
                if l.own {
                    actions = if self.confirm {
                        actions.push(
                            button("Confirm")
                                .style(control(Kind::Danger))
                                .on_press(Msg::Act(Action::Redact(l.id.clone()))),
                        )
                    } else {
                        actions.push(minor("Remove", Msg::Redact))
                    };
                }
            }
            body = body.push(actions.wrap())
        }
        if self.reply.is_some() || self.edit.is_some() {
            body = body.push(
                row![
                    text(if self.reply.is_some() {
                        "Replying"
                    } else {
                        "Editing"
                    }),
                    minor("Cancel", Msg::Back)
                ]
                .spacing(10),
            )
        }
        if !self.typing.is_empty() {
            body = body.push(text(format!("{} typing…", self.typing)).size(CAPTION))
        }
        let composer = text_input("Write a message", &self.draft)
            .style(input)
            .id("composer")
            .padding(12)
            .on_input(Msg::Draft)
            .on_submit(Msg::Send);
        body.push(
            row![
                minor("File", Msg::Attach),
                composer,
                button("Send")
                    .style(control(Kind::Primary))
                    .padding(12)
                    .on_press_maybe(
                        (!self.sending && !self.draft.trim().is_empty()).then_some(Msg::Send)
                    )
            ]
            .spacing(SM)
            .align_y(Center),
        )
        .into()
    }
}
