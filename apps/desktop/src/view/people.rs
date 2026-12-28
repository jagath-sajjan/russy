use super::*;
use iced::widget::column;
impl App {
    pub(super) fn people_panel(&self) -> View<'_> {
        let p = self.colors();
        let heading = row![
            text("MEMBERS")
                .font(BOLD)
                .size(12)
                .color(p.muted)
                .width(Fill),
            action(Icon::Retry, "Refresh members", Msg::Members, p),
            action(Icon::Close, "Close members", Msg::TogglePeople, p)
        ]
        .align_y(Center)
        .height(HEADER);
        let search = text_input("Find a member…", &self.member_query)
            .style(input)
            .size(LABEL)
            .padding(SM)
            .on_input(Msg::MemberQuery);
        let mut body = Column::new().spacing(XS).width(Fill);
        if let Some(id) = &self.profile
            && let Some(person) = self.members.iter().find(|m| &m.id == id)
        {
            body = body.push(self.profile_card(person));
        } else {
            let mut total = 0;
            for person in self.matching_people().take(201) {
                total += 1;
                if total > 200 {
                    break;
                }
                let face = self.face(&person.name, &person.id, person.avatar.as_deref(), 33);
                let label = column![
                    text(short(&person.name, 16)).size(15).color(p.message),
                    text(if person.invited {
                        "Invited"
                    } else {
                        person.role
                    })
                    .size(CAPTION)
                    .color(p.muted)
                ]
                .width(Fill);
                let button = button(row![face, label].spacing(11).align_y(Center))
                    .padding([6, 10])
                    .width(Fill)
                    .style(control(Kind::Quiet))
                    .on_press(Msg::Profile(Some(person.id.clone())));
                body = body.push(tip(button, &person.id));
            }
            if total == 0 && self.notice.is_empty() {
                body = body.push(text("No matching members").size(LABEL).color(p.muted));
            }
            if total > 200 {
                body = body.push(
                    text("Showing 200. Search to narrow the list.")
                        .size(CAPTION)
                        .color(p.muted),
                );
            }
        }
        container(
            column![
                container(heading).padding([0., SM]),
                divider(),
                container(search).padding(SM),
                list(body).height(Fill)
            ]
            .height(Fill),
        )
        .width(Fill)
        .style(move |_| surface(p.side, 0.))
        .into()
    }
    fn profile_card<'a>(&'a self, person: &'a Member) -> View<'a> {
        let p = self.colors();
        let mut details = column![
            minor("All members", Msg::Profile(None)),
            self.face(&person.name, &person.id, person.avatar.as_deref(), 56),
            text(&person.name).font(BOLD),
            text(&person.id).size(LABEL).color(p.secondary),
            minor("Copy Matrix ID", Msg::Copy(person.id.clone())),
            divider(),
            text(format!(
                "{} · {}",
                if person.invited { "Invited" } else { "Joined" },
                person.role
            )),
            text(format!("Power level {}", person.power))
                .size(CAPTION)
                .color(p.muted)
        ]
        .spacing(MD);
        if let Some((action, id)) = &self.pending
            && *id == person.id
        {
            details = details
                .push(
                    text(if matches!(action, Change::Ban) {
                        "Ban this member?"
                    } else {
                        "Remove this member?"
                    })
                    .color(p.error),
                )
                .push(
                    row![
                        button("Confirm")
                            .style(control(Kind::Danger))
                            .padding(SM)
                            .on_press(Msg::Change(*action, id.clone())),
                        minor("Cancel", Msg::Profile(Some(id.clone())))
                    ]
                    .spacing(SM),
                );
        } else {
            if person.kick {
                details = details.push(minor(
                    "Remove from room…",
                    Msg::Confirm(Change::Kick, person.id.clone()),
                ));
            }
            if person.ban {
                details = details.push(minor("Ban…", Msg::Confirm(Change::Ban, person.id.clone())));
            }
        }
        container(details).padding(MD).into()
    }
    pub(super) fn room_view(&self) -> View<'_> {
        let Some(c) = self.current() else {
            return minor("Back", Msg::Back);
        };
        let p = self.colors();
        let mut body = column![
            row![
                self.face(&c.name, &c.id, c.avatar.as_deref(), FACE),
                container(title(&c.name)).width(Fill),
                action(Icon::Close, "Close details", Msg::Back, p)
            ]
            .spacing(MD)
            .align_y(Center),
            text(&c.id).size(LABEL).color(p.secondary),
            text(crypto::label(&c.room)).color(
                if c.room.encryption_state() == matrix_sdk::EncryptionState::Encrypted {
                    p.secondary
                } else {
                    p.warning
                }
            ),
            divider(),
            text(c.room.topic().unwrap_or_else(|| "No topic set".into()))
        ]
        .spacing(LG);
        if c.invited {
            body = body.push(minor("Accept invitation", Msg::Accept));
        } else {
            let mut members = row![minor("Members", Msg::RoomMembers)]
                .align_y(Center)
                .spacing(MD);
            // Joined rooms always have at least our own member. Some sync
            // responses omit the summary, which the SDK represents as zero.
            let count = if c.members > 0 {
                Some(format!("{} joined", c.members))
            } else {
                let known = self.members.iter().filter(|member| !member.invited).count();
                (known > 0).then(|| format!("{known} joined in loaded list"))
            };
            if let Some(label) = count {
                members = members.push(text(label).size(CAPTION).color(p.secondary));
            }
            body = body.push(members);
            if self.rights.invite {
                let invite = Msg::Change(Change::Invite, self.invitee.clone());
                body = body
                    .push(divider())
                    .push(text("Invite a member").size(LABEL).font(BOLD))
                    .push(
                        row![
                            text_input("@user:server", &self.invitee)
                                .style(input)
                                .padding(SM)
                                .on_input(Msg::Invitee)
                                .on_submit_maybe(
                                    (!self.invitee.trim().is_empty()).then(|| invite.clone())
                                ),
                            button("Invite")
                                .padding(SM)
                                .style(control(Kind::Soft))
                                .on_press_maybe(
                                    (!self.invitee.trim().is_empty()).then_some(invite)
                                )
                        ]
                        .align_y(Center)
                        .spacing(SM),
                    );
            }
            if self.rights.topic {
                let changed = self.topic != c.room.topic().unwrap_or_default();
                body = body
                    .push(divider())
                    .push(text("Room topic").size(LABEL).font(BOLD))
                    .push(
                        row![
                            text_input("Add a topic", &self.topic)
                                .style(input)
                                .padding(SM)
                                .on_input(Msg::Topic),
                            button(if self.topic.is_empty() {
                                "Clear topic"
                            } else {
                                "Set topic"
                            })
                            .padding(SM)
                            .style(control(Kind::Soft))
                            .on_press_maybe(
                                changed.then(|| Msg::Change(Change::Topic, self.topic.clone()))
                            )
                        ]
                        .align_y(Center)
                        .spacing(SM),
                    );
            }
        }
        list(body).into()
    }
}
