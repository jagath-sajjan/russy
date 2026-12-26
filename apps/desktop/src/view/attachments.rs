use super::*;
use iced::widget::{column, image, progress_bar};
use transfer::Event;
impl App {
    pub(super) fn attachment<'a>(
        &'a self,
        l: &'a Line,
        file: &'a matrix_service::media::Attachment,
    ) -> View<'a> {
        let p = self.colors();
        let save = Msg::For(l.id.clone(), Intent::Save);
        let open = Msg::Transfer(Event::Open(l.id.clone()));
        let mut body = column![].spacing(XS);
        if file.image {
            match self.images.previews.get(&l.id) {
                Some(Some(Ok(h))) => {
                    let image = image(h.clone())
                        .width(312)
                        .height(iced::Shrink)
                        .content_fit(iced::ContentFit::ScaleDown)
                        .border_radius(RADIUS);
                    body = body.push(tip(
                        button(container(image).max_height(212))
                            .padding(0)
                            .style(control(Kind::Quiet))
                            .on_press(open),
                        "Open image",
                    ));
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
        let info = tip(
            text(short(&file.filename, 32)).size(LABEL).width(Fill),
            &file.filename,
        );
        let card = row![
            glyph(
                if file.image { Icon::Photo } else { Icon::File },
                p.secondary,
                ICON
            ),
            container(info).width(Fill),
            text(size).size(CAPTION).color(p.muted),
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
    pub(super) fn viewer<'a>(
        &'a self,
        id: &'a ItemId,
        preview: &'a Option<Outcome<image::Handle>>,
    ) -> View<'a> {
        let p = self.colors();
        let name = self
            .lines
            .iter()
            .find(|l| l.id == *id)
            .and_then(|l| l.media.as_ref())
            .map_or("Image", |m| &m.filename);
        let header = row![
            text(short(name, 60)).width(Fill),
            action(
                Icon::Download,
                "Save as…",
                Msg::For(id.clone(), Intent::Save),
                p
            ),
            action(
                Icon::Close,
                "Close viewer · Esc",
                Msg::Transfer(Event::Close),
                p
            )
        ]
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
            Some(Ok(h)) => image(h.clone())
                .width(Fill)
                .height(Fill)
                .content_fit(iced::ContentFit::ScaleDown)
                .into(),
        };
        opaque(
            container(column![header, container(content).center(Fill)])
                .padding(XL)
                .style(move |_| surface(p.canvas, 0.))
                .center(Fill),
        )
    }
    pub(super) fn upload(&self, file: &transfer::Pending) -> View<'_> {
        let p = self.colors();
        let discard = action(
            Icon::Close,
            "Discard attachment",
            Msg::Transfer(Event::Cancel),
            p,
        );
        if file.room != self.selected {
            let destination = self.rooms.iter().find(|r| r.id == file.room);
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
        let name = short(&file.filename(), 38);
        let status = if let Some(percent) = file.progress {
            format!("Uploading {name} · {percent}%")
        } else {
            format!("Send {name} separately")
        };
        let mut line = row![text(status).size(LABEL).width(Fill)]
            .align_y(Center)
            .spacing(SM);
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
