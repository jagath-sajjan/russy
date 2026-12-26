use super::*;
use iced::widget::{Row, column};
impl App {
    pub(super) fn tools<'a>(&'a self, line: &'a Line, expanded: bool) -> View<'a> {
        let p = self.colors();
        let remote = matches!(line.id, ItemId::EventId(_));
        let available = remote && !line.removed && !line.locked;
        let do_it = |intent| Msg::For(line.id.clone(), intent);
        let mut actions = Row::new().align_y(Center);
        let mut options = column![
            text(short(&line.name, 36)).font(BOLD),
            text(short(&line.body, 74)).size(LABEL).color(p.muted),
            divider()
        ]
        .spacing(XS);
        macro_rules! add {
            ($icon:ident,$label:literal,$intent:ident) => {
                if expanded {
                    options = options.push(entry(Icon::$icon, $label, do_it(Intent::$intent), p));
                } else {
                    actions = actions.push(action(Icon::$icon, $label, do_it(Intent::$intent), p));
                }
            };
        }
        if line.delivery == Delivery::Failed {
            add!(Retry, "Retry send", Retry);
        }
        if available && !self.draft.sending && self.rights.send && line.can_reply {
            add!(Reply, "Reply", Reply);
        }
        if available && self.rights.react {
            add!(Smile, "Add reaction", React);
        }
        if available
            && !self.draft.sending
            && self.rights.send
            && line.editable
            && line.media.is_none()
        {
            add!(Edit, "Edit message", Edit);
        }
        if !line.locked && !line.removed {
            add!(Copy, "Copy message", Copy);
        }
        if expanded {
            if remote {
                options = options.push(entry(
                    Icon::Link,
                    "Copy message link",
                    do_it(Intent::Link),
                    p,
                ));
            }
            if line.media.is_some() {
                options = options.push(entry(
                    Icon::Download,
                    "Save attachment",
                    do_it(Intent::Save),
                    p,
                ));
            }
            if remote
                && !line.removed
                && if line.own {
                    self.rights.own
                } else {
                    self.rights.others
                }
            {
                options = options.push(entry(
                    Icon::Trash,
                    "Remove message…",
                    do_it(Intent::Remove),
                    p,
                ));
            }
            return list(options.push(entry(Icon::Close, "Close", Msg::Dismiss, p))).into();
        }
        actions = actions.push(action(Icon::More, "More actions", do_it(Intent::Menu), p));
        container(container(actions).style(panel))
            .align_right(Fill)
            .padding([0., SM])
            .into()
    }
    pub(super) fn picker(&self, id: Option<&ItemId>) -> View<'_> {
        let mut body = column![
            text(if id.is_some() {
                "React with"
            } else {
                "Insert emoji"
            })
            .font(BOLD)
        ]
        .spacing(SM);
        for group in [
            "👍 👏 🙌 🤝 💪 ✨ 💯 🔥",
            "❤️ 💜 💛 🙂 😂 😍 😢 😮",
            "🤔 🙏 👀 🎉 🚀 ✅ ❌ ⭐",
            "🌱 ☕ 🎯 🫶 😅 🎨 🥳 🐈",
        ] {
            let mut line = Row::new().spacing(XS);
            for key in group.split_whitespace() {
                let msg = match id {
                    Some(id) => Msg::Act(Action::React(id.clone(), key.to_string())),
                    None => Msg::Insert(key.into()),
                };
                line = line.push(
                    button(container(text(key).size(20)).center(HIT))
                        .on_press(msg)
                        .style(control(Kind::Quiet))
                        .padding(0),
                );
            }
            body = body.push(line);
        }
        body.push(minor("Cancel", Msg::Dismiss)).into()
    }
}
