//! Matrix attachments stay inside the SDK’s authenticated path. Only decoded, downscaled
//! handles cross into Iced. At most two image requests are in flight per room.
use super::*;
use animation::Preview;
use iced::{futures::SinkExt, widget::image::Handle};
use media::Upload;
use std::{collections::HashMap, path::PathBuf};

pub const THUMBS: usize = 20;
#[derive(Clone)]
pub enum Event {
    Drop(PathBuf),
    Chosen(u64, Upload),
    Paste,
    Text(u64, Option<String>),
    Clipboard(u64, Outcome<Vec<u8>>),
    TogglePreview,
    Start,
    Cancel,
    Progress(u64, u8),
    Complete(u64, Outcome<()>),
    Preview(u64, ItemId, bool, Outcome<Preview>),
    Play(ItemId),
    External(ItemId),
    PreviewLink(u64, ItemId, gifs::klipy::Link, Outcome<Preview>),
    LoadedLink(u64, ItemId, gifs::klipy::Link, Outcome<Preview>),
    Open(ItemId),
    Retry(ItemId),
    Close,
}
#[derive(Default)]
pub struct Images {
    fetching: HashMap<ItemId, iced::task::Handle>,
    preview_links: HashMap<ItemId, gifs::klipy::Link>,
    full: Option<iced::task::Handle>,
    pub previews: HashMap<ItemId, Option<Outcome<Preview>>>,
    pub active: Option<Active>,
}
pub struct Active {
    pub id: ItemId,
    pub preview: Option<Outcome<Preview>>,
    pub playing: bool,
    viewer: bool,
    pub link: Option<gifs::klipy::Link>,
}
impl Images {
    pub fn viewer(&self) -> Option<&Active> {
        self.active.as_ref().filter(|a| a.viewer)
    }
    pub fn clear_previews(&mut self) {
        if self.viewer().is_none() {
            self.close();
        }
        self.previews.clear();
        self.fetching.clear();
        self.preview_links.clear();
    }
    pub fn close(&mut self) {
        self.active = None;
        self.full = None;
    }
}
#[derive(Clone)]
pub enum Data {
    File(Upload),
    Link(gifs::klipy::Link),
}
pub struct Pending {
    pub room: String,
    pub data: Data,
    pub preview: Option<Preview>,
    pub playing: bool,
    pub progress: Option<u8>,
    pub error: Option<&'static str>,
}
impl Pending {
    pub fn filename(&self) -> String {
        match &self.data {
            Data::File(Upload::Path(p)) => p
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            Data::File(Upload::Png(_)) => "Clipboard.png".into(),
            Data::File(Upload::Gif { filename, .. }) => filename.clone(),
            Data::Link(_) => "KLIPY GIF".into(),
        }
    }
}
impl App {
    pub(super) fn previews(&mut self) -> Task<Msg> {
        if self.prefs.no_images {
            // Explicitly started external links are independent of automatic
            // Matrix previews. Keep only the same visible, unedited URL.
            let explicit = self.images.active.as_ref().is_some_and(|a| {
                a.link.as_ref().is_some_and(|link| {
                    self.history
                        .visible
                        .get(&a.id)
                        .and_then(|d| d.klipy.as_ref())
                        == Some(link)
                })
            });
            if !explicit {
                self.images.clear_previews();
            }
            return Task::none();
        }
        let mut tasks = Vec::new();
        let g = self.generation;
        let client = self.client.clone();
        let active = self.lines[self.range()]
            .iter()
            .rev()
            .filter(|l| {
                l.media.as_ref().is_some_and(|m| m.image)
                    || self
                        .history
                        .visible
                        .get(&l.id)
                        .and_then(|d| d.klipy.as_ref())
                        .is_some()
            })
            .take(THUMBS)
            .collect::<Vec<_>>();
        if self.images.active.as_ref().is_some_and(|a| {
            !a.viewer
                && match &a.link {
                    Some(link) => {
                        self.history
                            .visible
                            .get(&a.id)
                            .and_then(|d| d.klipy.as_ref())
                            != Some(link)
                    }
                    None => !active.iter().any(|l| l.id == a.id),
                }
        }) {
            self.images.close();
        }
        self.images.previews.retain(|id, _| {
            active.iter().any(|l| {
                l.id == *id
                    && match (
                        l.media.as_ref().is_some_and(|m| m.image),
                        self.history.visible.get(id).and_then(|d| d.klipy.as_ref()),
                    ) {
                        (true, _) => true,
                        (false, Some(link)) => self.images.preview_links.get(id) == Some(link),
                        (false, None) => false,
                    }
            })
        });
        self.images
            .preview_links
            .retain(|id, _| self.images.previews.contains_key(id));
        self.images
            .fetching
            .retain(|id, _| self.images.previews.contains_key(id));
        let available = 2usize.saturating_sub(self.images.fetching.len());
        for l in active {
            if tasks.len() == available {
                break;
            }
            if self.images.previews.contains_key(&l.id) {
                continue;
            }
            if let Some(media) = &l.media {
                let Some(client) = client.clone() else {
                    continue;
                };
                let id = l.id.clone();
                self.images.previews.insert(id.clone(), None);
                let (task, handle) = load(client, media.clone(), g, id.clone(), false).abortable();
                self.images.fetching.insert(id, handle.abort_on_drop());
                tasks.push(task);
            } else if let Some(link) = self
                .history
                .visible
                .get(&l.id)
                .and_then(|d| d.klipy.clone())
            {
                let id = l.id.clone();
                self.images.previews.insert(id.clone(), None);
                self.images.preview_links.insert(id.clone(), link.clone());
                let (task, handle) = load_link(link, g, id.clone()).abortable();
                self.images.fetching.insert(id, handle.abort_on_drop());
                tasks.push(task);
            }
        }
        Task::batch(tasks)
    }
    pub(super) fn transfer(&mut self, e: Event) -> Task<Msg> {
        let g = self.generation;
        let sid = self.session;
        match e {
            Event::Drop(path) => return self.transfer(Event::Chosen(g, Upload::Path(path))),
            Event::Chosen(n, data)
                if n == g
                    && self.panel == Panel::Chat
                    && self.timeline.is_some()
                    && self.rights.send =>
            {
                if self.pending_file.is_some() {
                    self.notice = "Finish or clear the current attachment first.";
                } else if self.draft.reply.is_some() || self.draft.edit.is_some() {
                    self.notice = "Finish the reply or edit before sending a file.";
                } else {
                    self.pending_file = Some(Pending {
                        room: self.selected.clone(),
                        data: Data::File(data),
                        preview: None,
                        playing: false,
                        progress: None,
                        error: None,
                    });
                }
            }
            Event::Paste => {
                return iced::clipboard::read().map(move |s| Msg::Transfer(Event::Text(g, s)));
            }
            Event::Text(n, Some(s)) if n == g && !s.is_empty() => {
                return self.compose(Msg::Insert(s));
            }
            Event::Text(n, _) if n == g => {
                return Task::perform(
                    async {
                        tokio::task::spawn_blocking(clipboard_png)
                            .await
                            .unwrap_or(Err("Could not read clipboard."))
                    },
                    move |r| Msg::Transfer(Event::Clipboard(g, r)),
                );
            }
            Event::Clipboard(n, r) if n == g => match r {
                Ok(data) => return self.transfer(Event::Chosen(g, Upload::Png(Arc::new(data)))),
                Err(e) => self.notice = e,
            },
            Event::Cancel
                if self
                    .pending_file
                    .as_ref()
                    .is_some_and(|f| f.progress.is_none()) =>
            {
                self.pending_file = None
            }
            Event::TogglePreview => {
                if let Some(file) = &mut self.pending_file
                    && file.room == self.selected
                    && file.preview.as_ref().is_some_and(|p| p.clip.is_some())
                {
                    file.playing = !file.playing;
                    if file.playing {
                        self.images.close();
                    }
                }
            }
            Event::Start if self.rights.send => {
                if let (Some(t), Some(f)) = (self.timeline.clone(), self.pending_file.as_mut())
                    && f.room == self.selected
                    && f.progress.is_none()
                {
                    f.progress = Some(0);
                    f.error = None;
                    let data = match f.data.clone() {
                        Data::File(file) => file,
                        Data::Link(link) => {
                            return Task::perform(chat::send(t, link.url().to_owned()), move |r| {
                                Msg::Transfer(Event::Complete(sid, r))
                            });
                        }
                    };
                    return Task::run(
                        iced::stream::channel(8, async move |mut out| {
                            let mut previous = 0;
                            let r = media::transfer(t, data, |percent| {
                                if previous != percent {
                                    let _ = out.try_send(Event::Progress(sid, percent));
                                    previous = percent;
                                }
                            })
                            .await;
                            let _ = out.send(Event::Complete(sid, r)).await;
                        }),
                        Msg::Transfer,
                    );
                }
            }
            Event::Progress(s, p) if s == sid => {
                if let Some(f) = &mut self.pending_file {
                    f.progress = Some(p);
                }
            }
            Event::Complete(s, r) if s == sid => {
                if let Err(e) = r {
                    self.notice = e;
                    if let Some(f) = &mut self.pending_file {
                        f.progress = None;
                        f.error = Some(e);
                    }
                } else {
                    self.notice = if self
                        .pending_file
                        .as_ref()
                        .is_some_and(|f| matches!(f.data, Data::Link(_)))
                    {
                        "GIF link queued."
                    } else {
                        "Attachment sent."
                    };
                    self.pending_file = None;
                }
            }
            Event::Preview(n, id, full, r) if n == g => {
                if full {
                    if let Some(active) = &mut self.images.active
                        && active.id == id
                    {
                        active.preview = Some(r);
                        self.images.full = None;
                    }
                } else if self.images.fetching.remove(&id).is_some() {
                    self.images.previews.insert(id, Some(r));
                    return self.previews();
                }
            }
            Event::External(id) => return self.external_gif(id),
            Event::PreviewLink(n, id, link, r) if n == g => {
                if self.images.preview_links.get(&id) == Some(&link)
                    && self.images.fetching.remove(&id).is_some()
                {
                    self.images.previews.insert(id, Some(r));
                    return self.previews();
                }
            }
            Event::LoadedLink(n, id, link, r) if n == g => {
                if let Some(active) = &mut self.images.active
                    && active.id == id
                    && active.link.as_ref() == Some(&link)
                {
                    active.preview = Some(r);
                    self.images.full = None;
                }
            }
            Event::Open(id) => return self.open_media(id, true),
            Event::Play(id) => return self.open_media(id, false),
            Event::Retry(id) => {
                self.images.previews.remove(&id);
                return self.previews();
            }
            Event::Close => self.images.close(),
            _ => {}
        }
        Task::none()
    }

    fn external_gif(&mut self, id: ItemId) -> Task<Msg> {
        let Some(link) = self.history.visible.get(&id).and_then(|d| d.klipy.clone()) else {
            return Task::none();
        };
        if let Some(file) = &mut self.pending_file {
            file.playing = false;
        }
        if let Some(active) = &mut self.images.active
            && active.id == id
            && active.link.as_ref() == Some(&link)
            && !matches!(active.preview, Some(Err(_)))
        {
            active.playing = !active.playing;
            return Task::none();
        }
        self.images.active = Some(Active {
            id: id.clone(),
            link: Some(link.clone()),
            preview: None,
            playing: true,
            viewer: false,
        });
        let g = self.generation;
        let target = link.clone();
        let (task, handle) = Task::perform(async move { target.play().await }, move |r| {
            Msg::Transfer(Event::LoadedLink(g, id.clone(), link.clone(), r))
        })
        .abortable();
        self.images.full = Some(handle.abort_on_drop());
        task
    }

    fn open_media(&mut self, id: ItemId, viewer: bool) -> Task<Msg> {
        let Some(file) = self
            .lines
            .iter()
            .find(|l| l.id == id)
            .and_then(|l| l.media.clone())
        else {
            return Task::none();
        };
        let Some(client) = self.client.clone() else {
            return Task::none();
        };
        if let Some(file) = &mut self.pending_file {
            file.playing = false;
        }
        if let Some(active) = &mut self.images.active
            && active.id == id
            && !matches!(active.preview, Some(Err(_)))
        {
            if viewer {
                active.viewer = true;
                active.playing = !self.prefs.reduce_motion;
            } else {
                active.playing = !active.playing;
            }
            return Task::none();
        }
        let viewer = viewer || self.images.viewer().is_some();
        self.images.active = Some(Active {
            id: id.clone(),
            preview: None,
            playing: !viewer || !self.prefs.reduce_motion,
            viewer,
            link: None,
        });
        let (task, handle) = load(client, file, self.generation, id, true).abortable();
        self.images.full = Some(handle.abort_on_drop());
        task
    }
}

pub async fn prepare(bytes: Arc<Vec<u8>>, full: bool) -> Outcome<Preview> {
    static SLOTS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(2);
    let permit = SLOTS
        .acquire()
        .await
        .map_err(|_| "Image decoder unavailable.")?;
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        Preview::decode(&bytes, full)
    })
    .await
    .map_err(|_| "Preview unavailable.")?
}

fn load_link(link: gifs::klipy::Link, g: u64, id: ItemId) -> Task<Msg> {
    let target = link.clone();
    Task::perform(async move { target.poster().await }, move |r| {
        Msg::Transfer(Event::PreviewLink(g, id.clone(), link.clone(), r))
    })
}

fn load(client: Client, file: media::Attachment, g: u64, id: ItemId, full: bool) -> Task<Msg> {
    Task::perform(
        async move {
            let bytes = media::preview(client, file, full).await?;
            prepare(Arc::new(bytes), full).await
        },
        move |r| Msg::Transfer(Event::Preview(g, id.clone(), full, r)),
    )
}
pub(super) fn decode(bytes: &[u8], full: bool) -> Outcome<Handle> {
    let err = "Unsupported or oversized image.";
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| err)?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    let image = reader.decode().map_err(|_| err)?;
    let (w, h) = if full { (2560, 2560) } else { (640, 420) };
    let rgba = if image.width() > w || image.height() > h {
        image.thumbnail(w, h).into_rgba8()
    } else {
        image.into_rgba8()
    };
    Ok(Handle::from_rgba(
        rgba.width(),
        rgba.height(),
        rgba.into_raw(),
    ))
}
fn clipboard_png() -> Outcome<Vec<u8>> {
    let err = "No supported clipboard image.";
    let data = arboard::Clipboard::new()
        .and_then(|mut c| c.get_image())
        .map_err(|_| err)?;
    if data.width > 8192 || data.height > 8192 || data.bytes.len() > 64 * 1024 * 1024 {
        return Err("Clipboard image too large.");
    }
    let mut bytes = Vec::new();
    image::ImageEncoder::write_image(
        image::codecs::png::PngEncoder::new(&mut bytes),
        &data.bytes,
        data.width as u32,
        data.height as u32,
        image::ExtendedColorType::Rgba8,
    )
    .map_err(|_| err)?;
    if bytes.len() as u64 > media::LIMIT {
        return Err("Image exceeds 20 MiB.");
    }
    Ok(bytes)
}

#[test]
fn rejects_invalid_preview() {
    assert!(decode(b"not an image", false).is_err());
}

#[test]
fn failed_upload_stays_bound_to_the_original_room() {
    let mut app = App {
        selected: "first".into(),
        pending_file: Some(Pending {
            room: "first".into(),
            data: Data::File(Upload::Path("test.png".into())),
            preview: None,
            playing: false,
            progress: Some(40),
            error: None,
        }),
        ..Default::default()
    };
    let _ = app.update(Msg::Select("second".into()));
    let _ = app.transfer(Event::Complete(0, Err("transfer failed")));
    let _ = app.update(Msg::Select("first".into()));
    let file = app.pending_file.as_ref().unwrap();
    assert_eq!(file.room, "first");
    assert!(file.progress.is_none() && file.error.is_some());
    let _ = app.transfer(Event::Cancel);
    assert!(app.pending_file.is_none());
}
