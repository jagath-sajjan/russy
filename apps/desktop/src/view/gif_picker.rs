use super::*;
use gifs::{Event, Picker, Shelf};
use iced::widget::{Row, column};

impl App {
    pub(super) fn picker_tabs(&self, gifs: bool) -> View<'static> {
        let p = self.colors();
        let tab = |name: &'static str, active, target| -> View<'static> {
            if active {
                container(text(name).font(BOLD).color(p.accent))
                    .padding([0., SM])
                    .center_y(HIT)
                    .into()
            } else {
                button(text(name).size(BODY))
                    .style(control(Kind::Quiet))
                    .padding([XS, SM])
                    .on_press(Msg::Menu(target))
                    .into()
            }
        };
        let mut tabs = row![tab("Emoji", !gifs, Menu::Emoji(None))]
            .spacing(XS)
            .align_y(Center)
            .width(Fill);
        if gifs || self.can_attach() {
            tabs = tabs.push(tab("GIFs", gifs, Menu::Gifs));
        }
        tabs.into()
    }

    pub(super) fn gif_picker(&self) -> View<'_> {
        let p = self.colors();
        let picker = &self.gifs;
        let compact = self.height > 0. && self.height < SHORT_PICKER;
        let (tile_height, caption_height, gap) = if compact {
            (GIF_TILE_SMALL, GIF_CAPTION_SMALL, XS)
        } else {
            (GIF_TILE, HIT, SM)
        };
        let header = row![
            self.picker_tabs(true),
            action(Icon::Close, "Close · Esc", Msg::Dismiss, p)
        ]
        .align_y(Center);
        let mut tabs = Row::new().spacing(XS).align_y(Center).height(HIT);
        for (shelf, name) in [
            (Shelf::Russy, "Russy"),
            (Shelf::Mine, "My GIFs"),
            (Shelf::Online, "KLIPY"),
        ] {
            let selected = picker.shelf == shelf;
            tabs = tabs.push(if selected {
                View::from(
                    container(text(name).size(LABEL).font(BOLD).color(p.accent))
                        .padding([XS, SM])
                        .style(move |_| surface(p.selected, RADIUS)),
                )
            } else {
                button(text(name).size(LABEL))
                    .style(control(Kind::Quiet))
                    .padding([XS, SM])
                    .on_press(Msg::Gifs(Event::Switch(shelf)))
                    .into()
            });
        }
        tabs = tabs.push(space::horizontal());
        if picker.shelf == Shelf::Mine && !picker.busy {
            tabs = tabs.push(tip(
                button(
                    row![glyph(Icon::Plus, p.accent, ICON), text("Add").size(LABEL)]
                        .align_y(Center)
                        .spacing(XS),
                )
                .style(control(Kind::Soft))
                .padding([XS, SM])
                .on_press(Msg::Gifs(Event::Add)),
                "Add GIF files from this device",
            ));
        }
        let local = picker.shelf == Shelf::Mine;
        let online = picker.shelf == Shelf::Online;
        let submit = if online {
            picker.can_submit().then_some(Msg::Gifs(Event::Search))
        } else {
            (!picker.busy && !picker.visible().is_empty())
                .then_some(Msg::Gifs(Event::Choose(picker.version, 0)))
        };
        let search = text_input(
            match picker.shelf {
                Shelf::Mine => "Find by filename",
                Shelf::Online => "Search KLIPY",
                Shelf::Russy => "Find a reaction",
            },
            &picker.query,
        )
        .id("gif-search")
        .style(input)
        .padding([SM, MD])
        .size(LABEL)
        .on_input(|q| Msg::Gifs(Event::Query(q)))
        .on_submit_maybe(submit.clone());
        let mut input_row = row![search].align_y(Center).spacing(SM);
        if online {
            input_row = input_row.push(tip(
                button(
                    container(glyph(
                        Icon::Search,
                        if submit.is_some() {
                            p.on_accent
                        } else {
                            p.disabled
                        },
                        ICON,
                    ))
                    .center(HIT),
                )
                .padding(0)
                .style(control(Kind::Primary))
                .on_press_maybe(submit),
                "Search KLIPY · Enter",
            ));
        }
        let mut body = column![header].spacing(gap);
        if !compact {
            body = body.push(divider());
        }
        body = body.push(tabs).push(input_row);
        if let Some(reason) = picker.error {
            body = body.push(text(reason).size(CAPTION).color(p.warning));
            if matches!(reason, gifs::klipy::MISSING | gifs::klipy::REJECTED) {
                body = body.push(minor(
                    "Choose .env for this session…",
                    Msg::Gifs(Event::PickConfig),
                ));
            }
        }
        let mut grid = Column::new().spacing(gap);
        if online && !picker.searched {
            let info = column![
                row![glyph(Icon::Search,p.accent,ICON),text("KLIPY").font(BOLD).size(LABEL)]
                    .align_y(Center).spacing(SM),
                text("Press Enter to search. KLIPY receives your query and IP address. Matrix account and chat details stay private.").size(CAPTION).color(p.secondary),
                text("You’ll preview the GIF before sharing its original link.").size(CAPTION).color(p.secondary),
            ].spacing(SM);
            grid = grid.push(
                container(info)
                    .padding(SM)
                    .width(Fill)
                    .center_y(2 * (tile_height + caption_height)),
            );
        } else if picker.busy || picker.visible().is_empty() {
            let label = if online && picker.busy {
                "Searching KLIPY…"
            } else if online && picker.error.is_some() {
                "You can retry or use your local GIFs."
            } else if online {
                "No matching animations. Try a different word."
            } else if picker.busy {
                "Opening My GIFs…"
            } else if local && picker.query.is_empty() {
                "Add GIFs from this device to get started."
            } else {
                "No matches. Try a different word."
            };
            grid = grid.push(
                container(text(label).color(p.secondary).size(LABEL))
                    .center_x(Fill)
                    .center_y(tile_height * 2),
            );
        } else {
            for (n, line) in picker.visible().chunks(3).enumerate() {
                let mut row = Row::new().spacing(SM);
                for i in 0..line.len() {
                    row = row.push(self.gif_tile(n * 3 + i, tile_height, caption_height));
                }
                for _ in line.len()..3 {
                    row = row.push(space::horizontal());
                }
                grid = grid.push(row);
            }
        }
        let help = if picker.choosing.is_some() {
            "Preparing your GIF…"
        } else if picker.copied {
            "Source link copied."
        } else if online && compact {
            "Powered by KLIPY"
        } else if online {
            "Powered by KLIPY · Sends a link"
        } else if local && compact {
            "Local shortcuts"
        } else if local {
            "Shortcuts stay on this device."
        } else if self.prefs.reduce_motion {
            "Choose a GIF to preview."
        } else if compact {
            "Hover to play."
        } else {
            "Hover to play. Choose to preview."
        };
        let mut footer = row![text(help).size(CAPTION).color(p.secondary).width(Fill)]
            .align_y(Center)
            .height(HIT)
            .spacing(XS);
        if (picker.can_previous() || picker.can_next()) && !picker.busy {
            footer = footer.push(pagination(picker, p));
        }
        body.push(grid.height(2 * (tile_height + caption_height) + gap as u32))
            .push(footer)
            .width(Fill)
            .padding(iced::Padding {
                right: XS,
                ..Default::default()
            })
            .into()
    }

    fn gif_tile(&self, i: usize, tile_height: u32, caption_height: u32) -> View<'_> {
        let picker = &self.gifs;
        let p = self.colors();
        let item = &picker.visible()[i];
        let version = picker.version;
        let ready = picker
            .ready
            .as_ref()
            .filter(|(j, _)| *j == i)
            .map(|(_, r)| &r.preview);
        let (image, tip_text): (View<'_>, _) = match &picker.posters[i] {
            Some(Ok(poster)) => {
                let preview = ready.unwrap_or(&poster.preview);
                (
                    player::picture(
                        preview,
                        ready.is_some() && !self.prefs.reduce_motion,
                        Fill,
                        tile_height,
                        RADIUS,
                    ),
                    preview.note.unwrap_or(&item.title),
                )
            }
            Some(Err(e)) => (
                text("Unavailable").color(p.warning).size(CAPTION).into(),
                *e,
            ),
            None => (
                text("Loading…").size(CAPTION).color(p.secondary).into(),
                item.title.as_str(),
            ),
        };
        let enabled = picker.choosing.is_none()
            && (picker.shelf != Shelf::Online
                || (item.link().is_some() && picker.posters[i].is_some()));
        let image = button(container(image).center_x(Fill).center_y(tile_height))
            .width(Fill)
            .key(&item.title)
            .padding(0)
            .style(control(if picker.choosing == Some(i) {
                Kind::Selected
            } else {
                Kind::Quiet
            }))
            .on_press_maybe(enabled.then_some(Msg::Gifs(Event::Choose(version, i))));
        let image: View = if tip_text == item.title && item.title.chars().count() <= 10 {
            image.into()
        } else {
            tip(image, tip_text)
        };
        let mut tile = mouse_area(image);
        if !self.prefs.reduce_motion {
            tile = tile
                .on_enter(Msg::Gifs(Event::Hover(version, i, true)))
                .on_exit(Msg::Gifs(Event::Hover(version, i, false)));
        }
        let local = picker.shelf == Shelf::Mine;
        let label = short(
            &item.title,
            if local || item.link().is_some() {
                10
            } else {
                15
            },
        );
        let mut caption = row![
            container(
                text(label)
                    .size(CAPTION)
                    .color(p.secondary)
                    .wrapping(iced::widget::text::Wrapping::None)
            )
            .center_x(Fill)
            .clip(true)
        ]
        .align_y(Center)
        .height(caption_height);
        if local {
            caption = caption.push(tip(
                button(container(glyph(Icon::Close, p.secondary, 14)).center(caption_height))
                    .key(&item.title)
                    .padding(0)
                    .style(control(Kind::Quiet))
                    .on_press(Msg::Gifs(Event::Remove(version, i))),
                "Remove shortcut and keep original file",
            ));
        }
        if item.link().is_some() {
            caption = caption.push(tip(
                button(container(glyph(Icon::Link, p.secondary, 14)).center(caption_height))
                    .key(&item.title)
                    .padding(0)
                    .style(control(Kind::Quiet))
                    .on_press(Msg::Gifs(Event::CopySource(version, i))),
                "Copy KLIPY GIF link",
            ));
        }
        column![tile, caption].width(Fill).into()
    }
}

fn pagination(picker: &Picker, p: &Tokens) -> View<'static> {
    let arrow = |icon, label: &str, by, enabled: bool| {
        tip(
            button(container(glyph(icon, p.secondary, ICON)).center(HIT))
                .style(control(Kind::Quiet))
                .padding(0)
                .on_press_maybe(enabled.then_some(Msg::Gifs(Event::Page(by)))),
            label,
        )
    };
    row![
        arrow(Icon::Left, "Previous page", -1, picker.can_previous()),
        text(picker.page_number()).size(CAPTION).color(p.secondary),
        arrow(Icon::Right, "Next page", 1, picker.can_next())
    ]
    .align_y(Center)
    .spacing(XS)
    .into()
}
