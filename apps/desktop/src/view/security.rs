use super::*;
use iced::widget::column;
impl App {
    pub(super) fn security_view(&self, devices: bool) -> View<'_> {
        let p = self.colors();
        let mut body = column![
            row![
                title(if devices {
                    "Devices"
                } else {
                    "Encryption and recovery"
                }),
                space::horizontal(),
                action(Icon::Retry, "Refresh security status", Msg::Refresh, p)
            ]
            .align_y(Center)
        ]
        .spacing(LG);
        if self.refreshing {
            body = body.push(
                text("Checking device status…")
                    .size(LABEL)
                    .color(p.secondary),
            );
        }
        let info = &self.security;
        if devices {
            body = body.push(
                text("Compare the codes on both devices before confirming a match.")
                    .color(p.secondary),
            );
            if let Some(devices) = &info.devices {
                for d in devices {
                    let trust = if d.current {
                        info.trust
                    } else {
                        match d.verified {
                            Some(true) => "Verified",
                            Some(false) => "Unverified",
                            None => "Trust unknown",
                        }
                    };
                    let mut card = column![
                        text(&d.name).font(BOLD),
                        text(format!("{}   ·   {trust}", d.id))
                            .size(LABEL)
                            .color(p.secondary)
                    ]
                    .spacing(SM);
                    if d.current {
                        card = card.push(text("This device").size(CAPTION).color(p.accent));
                    } else {
                        let mut actions = row![].spacing(SM);
                        if d.verified.is_some() {
                            actions = actions.push(minor("Verify", Msg::Verify(d.id.clone())));
                        }
                        actions = actions.push(minor(
                            "Sign out device…",
                            Msg::Menu(Menu::Revoke(d.id.clone())),
                        ));
                        card = card.push(actions.wrap());
                    }
                    body = body.push(divider()).push(card);
                }
            } else if !self.refreshing {
                body = body
                    .push(text("Device list unavailable. Refresh after sync.").color(p.warning));
            }
        } else {
            for (label, value) in [
                ("This device", info.trust),
                ("Cross-signing", info.signing),
                ("Key backup", info.backup),
                ("Recovery", info.recovery),
            ] {
                body = body.push(row![
                    text(label).width(Fill),
                    text(if value.is_empty() {
                        "Checking…"
                    } else {
                        value
                    })
                    .color(p.secondary)
                ]);
            }
            let recovery = "Enter your recovery key to restore available secrets. Russy checks key backup when a message cannot be decrypted. Some history may still be unavailable.";
            let can_recover = !self.secret.trim().is_empty() && !self.keys_busy;
            let can_back_up = !self.keys_busy && !self.refreshing && info.can_enable_backup;
            let actions = row![
                button("Recover keys")
                    .padding(SM)
                    .style(control(Kind::Primary))
                    .on_press_maybe(can_recover.then_some(Msg::Recover)),
                button("Enable backup")
                    .padding(SM)
                    .style(control(Kind::Soft))
                    .on_press_maybe(can_back_up.then_some(Msg::Backup))
            ]
            .spacing(SM)
            .wrap();
            body = body
                .push(minor("Review devices", Msg::Settings(Page::Devices)))
                .push(divider())
                .push(text("Restore message keys").font(BOLD))
                .push(text(recovery).color(p.secondary).size(LABEL))
                .push(
                    text_input("Recovery key", &self.secret)
                        .secure(true)
                        .on_input(Msg::Secret)
                        .style(input)
                        .padding(MD),
                )
                .push(actions);
        }
        body.into()
    }
    pub(super) fn comparison<'a>(&self, check: &'a super::super::security::Comparison) -> View<'a> {
        let mut content = column![title("Verify device"), text(&check.id).size(LABEL)].spacing(MD);
        if check.decision.is_none() {
            content = content.push(text("Waiting for confirmation on the other device…"));
        } else if let Some(code) = &check.code {
            content = content
                .push(text(
                    "Check that both devices show the same values in the same order.",
                ))
                .push(text(code).size(19))
                .push(
                    row![
                        minor("They differ", Msg::Decide(false)),
                        button("They match")
                            .padding(SM)
                            .style(control(Kind::Primary))
                            .on_press(Msg::Decide(true))
                    ]
                    .spacing(SM),
                );
        } else {
            content = content.push(text(
                "Accept the verification request on your other device.",
            ));
        }
        content.push(minor("Close", Msg::Dismiss)).into()
    }
    pub(super) fn locked<'a>(&self, l: &'a Line) -> View<'a> {
        let p = self.colors();
        let mut actions = row![
            minor("Recovery", Msg::Settings(Page::Recovery)),
            minor("Devices", Msg::Settings(Page::Devices))
        ]
        .spacing(XS);
        if let Some(session) = &l.session_id {
            actions = actions.push(minor("Retry", Msg::Decrypt(session.clone())));
        }
        column![
            row![
                glyph(Icon::Lock, p.warning, ICON),
                text(&l.body).size(LABEL).color(p.secondary)
            ]
            .align_y(Center)
            .spacing(SM),
            actions.wrap()
        ]
        .spacing(XS)
        .into()
    }
}
