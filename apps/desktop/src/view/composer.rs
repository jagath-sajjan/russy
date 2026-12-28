use super::*;
use iced::{
    keyboard::{Key, key::Named},
    widget::{column, text_editor},
};
impl App {
    pub(super) fn composer(&self) -> View<'_> {
        let p = self.colors();
        let mut body = column![].spacing(XS);
        if let Some(id) = self.draft.edit.as_ref().or(self.draft.reply.as_ref()) {
            let line = self.lines.iter().find(|l| l.id == *id);
            let label = if self.draft.edit.is_some() {
                "Editing message".into()
            } else {
                format!(
                    "Replying to {}",
                    line.map_or("earlier message", |l| &l.name)
                )
            };
            let excerpt = line
                .map(|l| {
                    format!(
                        "{}{}",
                        if l.media.is_some() {
                            "Attachment · "
                        } else {
                            ""
                        },
                        short(&l.body, 76)
                    )
                })
                .unwrap_or_default();
            let mut context = row![
                column![
                    text(label).size(LABEL).font(BOLD).color(p.accent),
                    text(excerpt).size(CAPTION).color(p.secondary)
                ]
                .width(Fill)
            ]
            .align_y(Center);
            if !self.draft.sending {
                context = context.push(action(Icon::Close, "Cancel · Esc", Msg::Cancel, p));
            }
            body = body.push(context);
        }
        if let Some(f) = &self.pending_file {
            body = body.push(self.upload(f));
        }
        if !self.typing.is_empty() {
            body = body.push(
                text(format!("{} typing…", self.typing))
                    .size(CAPTION)
                    .color(p.muted),
            );
        }
        let send_key = !self.prefs.newline;
        let enabled = self.rights.send && !self.draft.sending;
        let suggestion = self.draft.suggestions.as_ref().map(|s| s.active);
        if enabled && let Some(choices) = &self.draft.suggestions {
            body = body.push(self.suggestions(choices));
        }
        let placeholder = if !self.rights.send {
            "Read-only channel".into()
        } else if self.draft.sending {
            "Sending…".into()
        } else if self.width < PICKER_WIDTH as f32 {
            "Message…".into()
        } else if let Some(room) = self.current() {
            let sign = if room.direct { "" } else { "#" };
            format!("Message {sign}{}", short(&room.name, 36))
        } else {
            "Write a message…".into()
        };
        let editor = text_editor(&self.draft.content)
            .id("composer")
            .placeholder(placeholder)
            .padding([6, 4])
            .height(iced::Shrink)
            .max_height(135)
            .size(15)
            .font(SANS)
            .style(|t, status| {
                let p = tokens(t);
                let focus = matches!(status, text_editor::Status::Focused { .. });
                text_editor::Style {
                    background: iced::Color::TRANSPARENT.into(),
                    border: iced::Border::default()
                        .width(1)
                        .rounded(RADIUS)
                        .color(if focus {
                            p.accent
                        } else {
                            iced::Color::TRANSPARENT
                        }),
                    placeholder: p.secondary,
                    value: p.text,
                    selection: p.accent.scale_alpha(0.3),
                }
            })
            .key_binding(move |press| {
                if matches!(press.status, text_editor::Status::Focused { .. })
                    && let Some(msg) = match press.key.as_ref() {
                        Key::Character("g") if press.modifiers.command() => {
                            Some(Msg::Menu(Menu::Gifs))
                        }
                        Key::Character("e") if press.modifiers.command() => {
                            Some(Msg::Menu(Menu::Emoji(None)))
                        }
                        Key::Named(Named::Escape) if suggestion.is_some() => {
                            Some(Msg::Emoji(emoji::Event::HideSuggestions))
                        }
                        Key::Named(Named::Tab | Named::Enter)
                            if press.modifiers.is_empty() && suggestion.is_some() =>
                        {
                            suggestion.map(|i| Msg::Emoji(emoji::Event::Complete(i)))
                        }
                        Key::Named(Named::ArrowUp | Named::ArrowDown)
                            if press.modifiers.is_empty() && suggestion.is_some() =>
                        {
                            Some(Msg::Emoji(emoji::Event::Cycle(
                                if press.key == Key::Named(Named::ArrowUp) {
                                    -1
                                } else {
                                    1
                                },
                            )))
                        }
                        Key::Named(Named::ContextMenu) => Some(Msg::Context),
                        Key::Named(Named::F10) if press.modifiers.shift() => Some(Msg::Context),
                        Key::Named(Named::Tab) => Some(Msg::Tab(press.modifiers.shift())),
                        Key::Named(Named::Escape) => Some(Msg::Back),
                        Key::Named(Named::ArrowUp) if press.modifiers.alt() => Some(Msg::Step(-1)),
                        Key::Named(Named::ArrowDown) if press.modifiers.alt() => Some(Msg::Step(1)),
                        _ => None,
                    }
                {
                    return Some(text_editor::Binding::Custom(msg));
                }

                if matches!(press.status, text_editor::Status::Focused { .. })
                    && press.key == Key::Named(Named::Enter)
                {
                    return Some(
                        if !press.modifiers.shift() && (send_key || press.modifiers.command()) {
                            text_editor::Binding::Custom(Msg::Send)
                        } else {
                            text_editor::Binding::Enter
                        },
                    );
                }
                match text_editor::Binding::from_key_press(press)? {
                    text_editor::Binding::Paste => Some(text_editor::Binding::Custom(
                        Msg::Transfer(transfer::Event::Paste),
                    )),
                    binding => Some(binding),
                }
            });
        let editor = if enabled {
            editor.on_action(Msg::Draft)
        } else {
            editor
        };
        let mut composer = row![].spacing(XS).align_y(Center).padding([9, 10]);
        if self.can_attach() {
            composer = composer.push(action(Icon::Clip, "Attach a file", Msg::Attach, p));
        }
        composer = composer.push(editor);
        if self.can_attach() {
            composer = composer.push(tip(
                button(container(text("GIF").size(CAPTION).font(BOLD).color(p.muted)).center(HIT))
                    .padding(0)
                    .style(control(Kind::Quiet))
                    .on_press(Msg::Menu(Menu::Gifs)),
                "Choose a GIF · Ctrl / ⌘ G",
            ));
        }
        if enabled {
            composer = composer.push(action(
                Icon::Smile,
                "Insert emoji · Ctrl / ⌘ E",
                Msg::Menu(Menu::Emoji(None)),
                p,
            ));
        }
        let ready = enabled && self.draft.ready();
        let send = tip(
            button(
                container(glyph(
                    if self.draft.sending {
                        Icon::More
                    } else {
                        Icon::Send
                    },
                    if enabled { p.accent } else { p.disabled },
                    20,
                ))
                .center(HIT),
            )
            .padding(0)
            .style(|t, status| {
                let mut style = control(Kind::Quiet)(t, status);
                if status == iced::widget::button::Status::Disabled {
                    style.background = None;
                }
                style
            })
            .on_press_maybe(ready.then_some(Msg::Send)),
            if self.draft.sending {
                "Sending…"
            } else if send_key {
                "Send · Enter"
            } else {
                "Send · Ctrl / ⌘ + Enter"
            },
        );
        body = body.push(container(composer.push(send)).style(move |_| {
            surface(p.composer, 13.).border(
                iced::Border::default()
                    .width(1)
                    .rounded(13)
                    .color(p.composer_line),
            )
        }));
        container(body)
            .padding(iced::Padding::new(LG).top(SM))
            .into()
    }
}
