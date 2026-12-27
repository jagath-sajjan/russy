use super::*;
use iced::widget::{column, progress_bar};
use transfer::Event;
impl App {
    pub(super) fn klipy_card<'a>(&'a self, id: &ItemId, link: &gifs::klipy::Link) -> View<'a> {
        let p = self.colors();
        let thumbnail = self.images.previews.get(id);
        let active = self
            .images
            .active
            .as_ref()
            .filter(|a| a.id == *id && a.link.as_ref() == Some(link));
        let mut card = column![].spacing(XS);
        let mut label = "Play from KLIPY";
        let mut playing = false;
        let mut available = true;
        let thumb_ok = thumbnail.and_then(|entry| entry.as_ref()?.as_ref().ok());
        let active_ok = active.and_then(|a| a.preview.as_ref()?.as_ref().ok());
        if let Some(a) = active {
            match &a.preview {
                Some(Ok(preview)) => {
                    playing = a.playing && self.menu.is_none() && self.comparison.is_none();
                    if preview.clip.is_none() {
                        available = false;
                        label = preview.note.unwrap_or("Still preview");
                    } else if playing {
                        label = "Pause GIF";
                    } else {
                        label = "Play GIF";
                    }
                }
                Some(Err(_)) => {
                    label = "Retry KLIPY";
                }
                None => {
                    label = "Loading…";
                    available = false;
                }
            }
        } else if thumb_ok.is_some() {
            label = "Play GIF";
        } else if let Some(entry) = thumbnail {
            match entry {
                None => {
                    label = "Loading…";
                    available = false;
                }
                Some(Err(_)) => {
                    label = "Retry KLIPY";
                }
                Some(Ok(_)) => {}
            }
        }
        if let Some(preview) = active_ok.or(thumb_ok) {
            let picture = container(player::picture(
                preview,
                playing,
                iced::Shrink,
                iced::Shrink,
                RADIUS,
            ))
            .max_width(312)
            .max_height(212);
            card = card.push(tip(
                button(picture)
                    .padding(0)
                    .style(control(Kind::Quiet))
                    .on_press_maybe(
                        available.then_some(Msg::Transfer(Event::External(id.clone()))),
                    ),
                if playing {
                    "Pause GIF"
                } else if available {
                    "Play GIF"
                } else {
                    label
                },
            ));
        } else if matches!(thumbnail, Some(None)) && active.is_none() {
            card =
                card.push(container(text("Loading GIF…").size(LABEL).color(p.muted)).center_y(72));
        }
        if let Some(Err(e)) = active.and_then(|a| a.preview.as_ref()) {
            card = card.push(text(*e).size(CAPTION).color(p.warning));
        } else if active.is_none()
            && let Some(Some(Err(e))) = thumbnail
        {
            card = card.push(text(*e).size(CAPTION).color(p.warning));
        }
        let play = button(
            row![
                glyph(
                    if playing { Icon::Pause } else { Icon::Play },
                    p.accent,
                    ICON
                ),
                text(label).size(LABEL)
            ]
            .align_y(Center)
            .spacing(XS),
        )
        .style(control(Kind::Soft))
        .padding(SM)
        .on_press_maybe(available.then_some(Msg::Transfer(Event::External(id.clone()))));
        card.push(
            row![
                tip(
                    play,
                    "Loads directly from KLIPY, which receives your IP address"
                ),
                action(
                    Icon::Link,
                    "Copy KLIPY GIF link",
                    Msg::Copy(link.url().to_owned()),
                    p
                )
            ]
            .spacing(SM)
            .align_y(Center),
        )
        .into()
    }
    pub(super) fn attachment<'a>(
        &'a self,
        l: &'a Line,
        file: &'a matrix_service::media::Attachment,
    ) -> View<'a> {
        let p = self.colors();
        let save = Msg::For(l.id.clone(), Intent::Save);
        let open = Msg::Transfer(Event::Open(l.id.clone()));
        let mut body = column![].spacing(XS);
        let mut leading = glyph(
            if file.image { Icon::Photo } else { Icon::File },
            p.secondary,
            ICON,
        );
        if file.image {
            match self.images.previews.get(&l.id) {
                Some(Some(Ok(thumbnail))) => {
                    let active = self
                        .images
                        .active
                        .as_ref()
                        .filter(|a| a.id == l.id && self.images.viewer().is_none());
                    let loaded = active.and_then(|a| a.preview.as_ref());
                    let preview = loaded.and_then(|r| r.as_ref().ok()).unwrap_or(thumbnail);
                    let playing = active.is_some_and(|a| a.playing)
                        && self.menu.is_none()
                        && self.comparison.is_none();
                    let picture =
                        player::picture(preview, playing, iced::Shrink, iced::Shrink, RADIUS);
                    body = body.push(tip(
                        button(container(picture).max_width(312).max_height(212))
                            .padding(0)
                            .style(control(Kind::Quiet))
                            .on_press(open),
                        "Open image",
                    ));
                    if file.gif || thumbnail.gif {
                        match loaded {
                            Some(Err(e)) => {
                                body = body.push(text(*e).size(CAPTION).color(p.warning));
                                leading = action(
                                    Icon::Retry,
                                    "Retry GIF",
                                    Msg::Transfer(Event::Play(l.id.clone())),
                                    p,
                                );
                            }
                            Some(Ok(result)) if result.clip.is_none() => {
                                body = body.push(
                                    text(result.note.unwrap_or("Still image"))
                                        .size(CAPTION)
                                        .color(p.secondary),
                                );
                            }
                            None if active.is_some() => {
                                leading = text("Loading…").size(CAPTION).color(p.muted).into();
                            }
                            _ => leading = self.play_button(&l.id, playing),
                        }
                    }
                }
                Some(None) => {
                    body = body.push(
                        container(text("Loading image…").size(LABEL).color(p.muted)).center_y(72),
                    )
                }
                Some(Some(Err(reason))) => {
                    body = body.push(
                        row![
                            text(*reason).size(CAPTION).color(p.warning),
                            action(
                                Icon::Retry,
                                "Retry preview",
                                Msg::Transfer(Event::Retry(l.id.clone())),
                                p
                            )
                        ]
                        .align_y(Center),
                    )
                }
                None => body = body.push(minor("View image", open)),
            }
        }
        let size = file
            .size
            .map(|n| {
                if n >= 1024 * 1024 {
                    format!("{:.1} MiB", n as f64 / 1048576.)
                } else {
                    format!("{} KiB", n.div_ceil(1024))
                }
            })
            .unwrap_or_default();
        let compact = self.width < PICKER_WIDTH as f32 || file.gif;
        let name = short(&file.filename, if compact { 22 } else { 26 });
        let label = tip(
            container(
                text(name)
                    .size(LABEL)
                    .wrapping(iced::widget::text::Wrapping::None),
            )
            .width(Fill)
            .clip(true),
            &file.filename,
        );
        let size = text(size).size(CAPTION).color(p.muted);
        let details: View = if compact && file.size.is_some() {
            column![label, size].width(Fill).into()
        } else {
            row![container(label).width(Fill), size]
                .spacing(SM)
                .align_y(Center)
                .width(Fill)
                .into()
        };
        let card = row![
            leading,
            details,
            action(Icon::Download, "Save as…", save, p)
        ]
        .align_y(Center)
        .spacing(SM);
        body = body.push(
            container(card)
                .max_width(348)
                .padding([XS, SM])
                .style(move |_| surface(p.raised, RADIUS)),
        );
        body.into()
    }
    pub(super) fn play_button(&self, id: &ItemId, playing: bool) -> View<'static> {
        let p = self.colors();
        let (icon, label) = if playing {
            (Icon::Pause, "Pause GIF")
        } else {
            (Icon::Play, "Play GIF")
        };
        if self.width < PICKER_WIDTH as f32 {
            return tip(
                button(container(glyph(icon, p.accent, ICON)).center(HIT))
                    .style(control(Kind::Soft))
                    .padding(0)
                    .on_press(Msg::Transfer(Event::Play(id.clone()))),
                label,
            );
        }
        button(
            row![glyph(icon, p.accent, ICON), text(label).size(CAPTION)]
                .spacing(XS)
                .align_y(Center),
        )
        .style(control(Kind::Soft))
        .padding([XS, SM])
        .on_press(Msg::Transfer(Event::Play(id.clone())))
        .into()
    }
    pub(super) fn viewer<'a>(&'a self, active: &'a transfer::Active) -> View<'a> {
        let p = self.colors();
        let id = &active.id;
        let preview = &active.preview;
        let playing = active.playing;
        let name = self
            .lines
            .iter()
            .find(|l| l.id == *id)
            .and_then(|l| l.media.as_ref())
            .map_or("Image", |m| &m.filename);
        let mut header = row![text(short(name, 60)).width(Fill)];
        if let Some(Ok(media)) = preview {
            if media.clip.is_some() {
                header = header.push(self.play_button(id, playing));
            } else if let Some(note) = media.note {
                header = header.push(text(note).size(CAPTION).color(p.secondary));
            }
        }
        let header = header
            .push(action(
                Icon::Download,
                "Save as…",
                Msg::For(id.clone(), Intent::Save),
                p,
            ))
            .push(action(
                Icon::Close,
                "Close viewer · Esc",
                Msg::Transfer(Event::Close),
                p,
            ))
            .align_y(Center)
            .spacing(MD);
        let content: View = match preview {
            None => text("Loading original…").into(),
            Some(Err(e)) => column![
                text(*e),
                minor("Retry", Msg::Transfer(Event::Open(id.clone())))
            ]
            .spacing(MD)
            .into(),
            Some(Ok(h)) => player::picture(h, playing, Fill, Fill, 0.),
        };
        opaque(
            container(column![header, container(content).center(Fill)])
                .padding(XL)
                .style(move |_| surface(p.canvas, 0.))
                .center(Fill),
        )
    }
    pub(super) fn upload<'a>(&'a self, file: &'a transfer::Pending) -> View<'a> {
        let p = self.colors();
        let discard = action(
            Icon::Close,
            "Discard attachment",
            Msg::Transfer(Event::Cancel),
            p,
        );
        if file.room != self.selected {
            let destination = self.room_by_id(&file.room);
            let room = destination.map_or_else(|| "another room".into(), |r| short(&r.name, 20));
            let label = if let Some(percent) = file.progress {
                format!("Uploading to {room} · {percent}%")
            } else if file.error.is_some() {
                format!("Upload failed in {room}")
            } else {
                format!("Attachment pending in {room}")
            };
            let mut row = row![text(label).size(CAPTION).color(p.secondary).width(Fill)]
                .spacing(SM)
                .align_y(Center);
            if destination.is_some() {
                row = row.push(minor("Open room", Msg::Select(file.room.clone())));
            }
            if file.progress.is_none() {
                row = row.push(discard);
            }
            return row.into();
        }
        let online = matches!(file.data, transfer::Data::Link(_));
        let filename = file.filename();
        let name = short(&filename, if self.narrow() { 16 } else { 38 });
        let status = match file.progress {
            Some(_) if online => "Sending…".into(),
            None if online && !self.narrow() => "Send this KLIPY link separately".into(),
            Some(percent) if self.narrow() => format!("{percent}%"),
            Some(percent) => format!("Uploading {name} · {percent}%"),
            None if self.narrow() => short(&name, 10),
            None => format!("Send {name} separately"),
        };
        let mut line = row![].align_y(Center).spacing(SM);
        if let Some(preview) = &file.preview {
            let playing = file.playing && self.menu.is_none() && self.comparison.is_none();
            let image = player::picture(
                preview,
                playing,
                GIF_SAMPLE_WIDTH,
                GIF_SAMPLE_HEIGHT,
                RADIUS,
            );
            line = if preview.clip.is_some() {
                line.push(tip(
                    button(image)
                        .padding(0)
                        .style(control(Kind::Quiet))
                        .on_press(Msg::Transfer(Event::TogglePreview)),
                    if playing {
                        "Pause preview"
                    } else {
                        "Play preview"
                    },
                ))
            } else {
                line.push(tip(image, preview.note.unwrap_or("GIF")))
            };
        }
        line = line.push(container(tip(text(status).size(LABEL), filename)).width(Fill));
        if online && file.progress.is_some() {
            return line.into();
        }
        if let Some(progress) = file.progress {
            line = line.push(
                progress_bar(0.0..=100., progress as f32)
                    .length(100)
                    .girth(5),
            );
        } else {
            if self.rights.send {
                line = line.push(minor(
                    if file.error.is_some() {
                        "Retry"
                    } else if online {
                        "Send link"
                    } else {
                        "Upload"
                    },
                    Msg::Transfer(Event::Start),
                ));
            }
            line = line.push(discard);
        }
        line.into()
    }
}
