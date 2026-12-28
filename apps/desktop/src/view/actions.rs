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
}

const BADGES: usize = 8;
const REACTION_PAGE: usize = 24;

impl App {
    fn reaction<'a>(&self, line: &Line, reaction: &'a chat::Reaction) -> View<'a> {
        let p = self.colors();
        let key = &reaction.key;
        let emoji = emojis::get(key);
        let name = emoji.map_or_else(|| short(key, 40), |e| e.name().into());
        let can_change = !line.locked
            && !line.removed
            && matches!(line.id, ItemId::EventId(_))
            && if reaction.own {
                self.rights.own
            } else {
                self.rights.react
            };
        let icon = match emoji {
            Some(e) => text(e.as_str()).font(EMOJI).size(BODY),
            None => text(short(key, 12)).size(CAPTION),
        };
        let content = row![
            icon,
            text(reaction.count.to_string())
                .size(CAPTION)
                .color(if reaction.own { p.accent } else { p.secondary })
        ]
        .align_y(Center)
        .spacing(XS);
        let (background, outline) = if reaction.own {
            (p.own_reaction, p.own_reaction_line)
        } else {
            (p.reaction, p.reaction_line)
        };
        let border = iced::Border::default().width(1).rounded(10).color(outline);
        if !can_change {
            return tip(
                container(content)
                    .padding([XS, SM])
                    .style(move |_| surface(background, 10.).border(border)),
                name,
            );
        }
        let action = if reaction.own {
            "Remove your reaction"
        } else {
            "React"
        };
        tip(
            button(content)
                .key(key)
                .padding([XS, SM])
                .style(move |t, status| {
                    let mut style = control(Kind::Quiet)(t, status);
                    if status == iced::widget::button::Status::Active {
                        style.background = Some(background.into());
                    }
                    style.border = border;
                    style
                })
                .on_press(Msg::Act(Action::React(line.id.clone(), key.clone()))),
            format!("{action} · {name}"),
        )
    }

    pub(super) fn reaction_badges<'a>(&self, line: &'a Line) -> View<'a> {
        let mut badges = Row::new().spacing(7);
        for reaction in line.reactions.iter().take(BADGES) {
            badges = badges.push(self.reaction(line, reaction));
        }
        if line.reactions.len() > BADGES {
            badges = badges.push(tip(
                button(text(format!("+{}", line.reactions.len() - BADGES)).size(CAPTION))
                    .padding([XS, SM])
                    .style(control(Kind::Soft))
                    .on_press(Msg::Menu(Menu::Reactions(line.id.clone(), 0))),
                "All reactions",
            ));
        }
        badges.wrap().into()
    }

    pub(super) fn reaction_list<'a>(&self, line: &'a Line, page: usize) -> View<'a> {
        let pages = line.reactions.len().div_ceil(REACTION_PAGE).max(1);
        let page = page.min(pages - 1);
        let mut badges = Row::new().spacing(SM);
        for r in line
            .reactions
            .iter()
            .skip(page * REACTION_PAGE)
            .take(REACTION_PAGE)
        {
            badges = badges.push(self.reaction(line, r));
        }
        let next = |page| Msg::Menu(Menu::Reactions(line.id.clone(), page));
        let mut controls = row![].spacing(SM);
        if page > 0 {
            controls = controls.push(minor("Previous", next(page - 1)));
        }
        if page + 1 < pages {
            controls = controls.push(minor("Next", next(page + 1)));
        }
        controls = controls
            .push(space::horizontal())
            .push(minor("Close", Msg::Dismiss));
        list(column![text("Reactions").font(BOLD), badges.wrap(), controls].spacing(MD)).into()
    }
}
