use super::*;
use iced::widget::{column, hover, sensor};
impl App {
    pub(super) fn timeline_view(&self) -> View<'_> {
        let p = self.colors();
        let mut feed = Column::new().width(Fill).padding([SM, SM]);
        if !self.query.is_empty() {
            let q = self.query.to_lowercase();
            let mut count = 0;
            for l in self
                .lines
                .iter()
                .rev()
                .filter(|l| {
                    l.body.to_lowercase().contains(&q) || l.name.to_lowercase().contains(&q)
                })
                .take(60)
            {
                count += 1;
                feed = feed.push(
                    button(
                        column![
                            text(&l.name).font(BOLD).size(LABEL),
                            text(short(&l.body, 120)).size(LABEL)
                        ]
                        .spacing(XS),
                    )
                    .on_press(Msg::Jump(l.id.clone()))
                    .style(control(Kind::Quiet))
                    .padding(SM)
                    .width(Fill),
                );
            }
            if count == 0 {
                feed = feed.push(text("No matches in loaded messages").color(p.muted));
            }
            return list(feed).height(Fill).into();
        }
        let range = self.range();
        let top = if self.loading {
            text("Loading history…").size(CAPTION).color(p.muted).into()
        } else if range.start > 0 || (!self.end && self.lines.len() < 500) {
            button(text("Load earlier messages").size(CAPTION).color(p.accent))
                .style(control(Kind::Quiet))
                .on_press(Msg::More)
                .padding(SM)
                .into()
        } else {
            text(if self.end {
                "Start of history"
            } else {
                "Latest 500 messages"
            })
            .size(CAPTION)
            .color(p.muted)
            .into()
        };
        let top: View = top;
        feed = feed.push(container(top).center_x(Fill));
        if self.lines.is_empty() {
            feed = feed.push(
                container(text("No messages yet").color(p.muted))
                    .padding(XL)
                    .center_x(Fill),
            );
        }
        let mut previous: Option<&Line> = None;
        for line in &self.lines[range] {
            let Some(d) = self.history.visible.get(&line.id) else {
                continue;
            };
            let same_day = previous.is_some_and(|l| self.history.visible[&l.id].date == d.date);
            if !same_day {
                feed = feed.push(
                    container(
                        row![
                            divider(),
                            text(&d.date).size(CAPTION).color(p.muted),
                            divider()
                        ]
                        .align_y(Center)
                        .spacing(MD),
                    )
                    .padding([SM, MD]),
                );
            }
            if line.unread_start {
                feed = feed.push(
                    row![
                        divider(),
                        text("Unread").size(CAPTION).color(p.accent),
                        divider()
                    ]
                    .spacing(SM)
                    .align_y(Center),
                );
            }
            let grouped = previous.is_some_and(|prev| history::grouped(prev, line, same_day));
            feed = feed.push(self.message(line, d, grouped));
            previous = Some(line);
        }
        if self.back > 0 {
            feed = feed.push(
                container(minor("Newer messages", Msg::Newer))
                    .center_x(Fill)
                    .padding(SM),
            );
        }
        // A trailing sensor reports only crossings of the near-bottom boundary.
        // The scrollable stays in the same tree slot when the button appears.
        let edge = sensor(space::horizontal().height(1))
            .anticipate(LG)
            .on_show(|_| Msg::AtLatest(true))
            .on_hide(Msg::AtLatest(false));
        let scroller = list(feed.push(edge))
            .anchor_bottom()
            .id("history")
            .height(Fill);
        let layers = stack![scroller];
        if self.back == 0 && !self.history.away {
            return layers.into();
        }
        let label = if self.history.new > 0 {
            format!("{} new · Jump to latest", self.history.new)
        } else {
            "Jump to latest".into()
        };
        let jump = button(text(label).size(CAPTION))
            .padding([SM, MD])
            .style(control(Kind::Primary))
            .on_press(Msg::Latest);
        layers
            .push(
                container(jump)
                    .align_right(Fill)
                    .align_bottom(Fill)
                    .padding(LG),
            )
            .into()
    }

    fn message<'a>(&'a self, l: &'a Line, d: &'a history::Display, grouped: bool) -> View<'a> {
        let p = self.colors();
        let mut detail = Column::new().width(Fill).spacing(XS);
        let gutter = if grouped {
            tip(
                container(text(&d.time).size(11).color(p.muted)).center_x(FACE),
                &d.full,
            )
        } else {
            let name = tip(
                text(short(&l.name, 42))
                    .size(15)
                    .font(BOLD)
                    .color(if l.own { p.accent } else { p.text }),
                &l.sender,
            );
            detail = detail.push(
                row![
                    name,
                    tip(text(&d.time).size(CAPTION).color(p.muted), &d.full)
                ]
                .spacing(SM)
                .align_y(Center),
            );
            tip(
                self.face(&l.name, &l.sender, l.avatar.as_deref(), FACE),
                &l.sender,
            )
        };
        if let Some(reply) = &l.reply {
            if let Some(original) = self
                .history
                .index
                .get(reply)
                .and_then(|i| self.lines.get(*i))
            {
                let preview = format!(
                    "↳  {}   {}",
                    short(&original.name, 24),
                    short(&original.body, 72)
                );
                detail = detail.push(
                    button(text(preview).size(LABEL).color(p.secondary))
                        .style(control(Kind::Quiet))
                        .padding(2)
                        .on_press(Msg::Jump(original.id.clone())),
                );
            } else {
                detail = detail.push(
                    text("↳  Original message outside loaded history")
                        .size(CAPTION)
                        .color(p.muted),
                );
            }
        }
        let active = self.picked.as_ref() == Some(&l.id);
        let interactive = active || self.history.hover.as_ref() == Some(&l.id);
        if let Some(w) = l.warning {
            let color = if w.serious { p.error } else { p.warning };
            detail = detail.push(tip(
                row![
                    glyph(Icon::Alert, color, 16),
                    text(if w.serious {
                        "Authenticity warning"
                    } else {
                        "Unverified identity"
                    })
                    .size(CAPTION)
                    .color(color)
                ]
                .spacing(XS)
                .align_y(Center),
                w.reason,
            ));
        }
        if l.locked {
            detail = detail.push(self.locked(l));
        } else if let Some(file) = &l.media {
            if l.body != file.filename {
                detail = detail.push(selectable::body(d, &l.id, interactive));
            }
            detail = detail.push(self.attachment(l, file));
        } else {
            detail = detail.push(selectable::body(d, &l.id, interactive));
        }
        if !l.reactions.is_empty() {
            detail = detail.push(
                container(text(&l.reactions).size(LABEL))
                    .padding([XS, SM])
                    .style(move |_| surface(p.raised, RADIUS)),
            );
        }
        let mut meta = vec![];
        if l.decrypted && !grouped {
            meta.push("Decrypted".into());
        }
        if l.edited {
            meta.push("Edited".to_owned());
        }
        if l.receipts > 0 {
            meta.push(format!("Read by {}", l.receipts));
        }
        if l.delivery != Delivery::Sent {
            meta.push(if l.delivery == Delivery::Failed {
                "Send failed".into()
            } else {
                "Queued".into()
            });
        }
        if !meta.is_empty() {
            detail = detail.push(text(meta.join("   ·   ")).size(CAPTION).color(
                if l.delivery == Delivery::Failed {
                    p.error
                } else {
                    p.muted
                },
            ));
        }

        let padding = if grouped {
            2.
        } else if self.prefs.compact {
            XS
        } else {
            MD
        };
        let avatar: View = if grouped {
            hover(space::horizontal().width(FACE), gutter)
        } else {
            gutter
        };
        let content = row![avatar, detail].spacing(MD);
        let region = container(content)
            .padding(iced::Padding {
                top: padding,
                bottom: 2.,
                left: MD,
                right: MD,
            })
            .width(Fill)
            .style(move |_| {
                surface(
                    if active {
                        p.selected.scale_alpha(0.65)
                    } else {
                        iced::Color::TRANSPARENT
                    },
                    RADIUS,
                )
            });
        let mut layer = stack![
            mouse_area(region)
                .on_press(Msg::Pick(l.id.clone()))
                .on_right_press(Msg::For(l.id.clone(), Intent::Menu))
        ];
        if interactive {
            let tools = container(self.tools(l, false))
                .height(Fill)
                .width(Fill)
                .style(move |_| surface(p.accent.scale_alpha(0.035), RADIUS));
            layer = layer.push(tools);
        }
        mouse_area(layer)
            .on_enter(Msg::Hover(l.id.clone(), true))
            .on_exit(Msg::Hover(l.id.clone(), false))
            .into()
    }
}
