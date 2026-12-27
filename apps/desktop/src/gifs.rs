//! The picker owns a single page of stills and at most one moving preview.
//! Every page gets a new ticket, including after a room or account change.
use super::*;
use animation::Preview;
use std::{
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};
pub mod klipy;
mod library;
mod pack;

const PER_PAGE: usize = 6;
const DWELL: Duration = Duration::from_millis(140);
fn ticket() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

#[derive(Default, Copy, Clone, Eq, PartialEq)]
pub enum Shelf {
    #[default]
    Online,
    Russy,
    Mine,
}
#[derive(Clone)]
enum Source {
    Pack(&'static [u8]),
    Local(PathBuf),
    Online(Arc<klipy::Asset>),
}
#[derive(Clone)]
pub struct Item {
    pub title: String,
    source: Source,
}
impl Item {
    pub fn link(&self) -> Option<&klipy::Link> {
        match &self.source {
            Source::Online(asset) => asset.link.as_ref(),
            _ => None,
        }
    }
    async fn read(&self) -> Outcome<Arc<Vec<u8>>> {
        match &self.source {
            Source::Pack(bytes) => Ok(Arc::new(bytes.to_vec())),
            Source::Local(path) => library::read(path.clone()).await,
            Source::Online(_) => Err("Use the original KLIPY link."),
        }
    }

    async fn poster(self) -> Outcome<Poster> {
        if let Source::Online(asset) = &self.source {
            return Ok(Poster {
                preview: asset.poster().await?,
                original: None,
            });
        }
        let bytes = self.read().await?;
        let preview = transfer::prepare(bytes.clone(), false).await?;
        // Don't keep six large personal files resident. The final preview
        // always uses the same bytes the user can choose to upload.
        let original = (bytes.len() <= 1024 * 1024).then_some(bytes);
        Ok(Poster { preview, original })
    }

    async fn prepare(self, cached: Option<Arc<Vec<u8>>>) -> Outcome<Arc<Ready>> {
        if let Source::Online(asset) = self.source {
            let link = asset
                .link
                .as_ref()
                .ok_or("No playable version of this GIF is available.")?;
            let preview = asset.animated().await?;
            return Ok(Arc::new(Ready {
                data: transfer::Data::Link(link.clone()),
                preview,
            }));
        }
        let bytes = match cached {
            Some(bytes) => bytes,
            None => self.read().await?,
        };
        let preview = transfer::prepare(bytes.clone(), true).await?;
        let mut name: String = self
            .title
            .chars()
            .filter(|c| !c.is_control() && !matches!(c, '/' | '\\'))
            .take(52)
            .collect();
        if name.trim().is_empty() {
            name = "Reaction".into();
        }
        Ok(Arc::new(Ready {
            data: transfer::Data::File(media::Upload::Gif {
                filename: format!("{name}.gif"),
                bytes,
            }),
            preview,
        }))
    }
}

#[derive(Clone)]
pub struct Poster {
    pub preview: Preview,
    original: Option<Arc<Vec<u8>>>,
}
pub struct Ready {
    data: transfer::Data,
    pub preview: Preview,
}
#[derive(Clone)]
pub enum Event {
    Switch(Shelf),
    Query(String),
    Search,
    Results(u64, Outcome<klipy::Results>),
    PickConfig,
    Config(u64, Option<PathBuf>),
    CopySource(u64, usize),
    Page(isize),
    Add,
    Remove(u64, usize),
    Bookmarks(u64, Outcome<Vec<PathBuf>>),
    Poster(u64, usize, Outcome<Poster>),
    Hover(u64, usize, bool),
    Choose(u64, usize),
    Ready(u64, usize, Outcome<Arc<Ready>>),
}

#[derive(Default)]
pub struct Picker {
    pub shelf: Shelf,
    pub query: String,
    active_query: String,
    pub page: usize,
    pub version: u64,
    items: Vec<Item>,
    paths: Vec<PathBuf>,
    pub posters: Vec<Option<Outcome<Poster>>>,
    pub error: Option<&'static str>,
    pub busy: bool,
    pub searched: bool,
    batch: usize,
    more: bool,
    reverse: bool,
    pub copied: bool,
    pub ready: Option<(usize, Arc<Ready>)>,
    pub choosing: Option<usize>,
    hovering: Option<usize>,
    jobs: Option<iced::task::Handle>,
    preview: Option<iced::task::Handle>,
    bookmarks: Option<iced::task::Handle>,
}
impl Picker {
    pub fn visible(&self) -> &[Item] {
        let start = self.page * PER_PAGE;
        &self.items[start..(start + PER_PAGE).min(self.items.len())]
    }
    pub fn pages(&self) -> usize {
        self.items.len().div_ceil(PER_PAGE)
    }
    fn invalidate(&mut self) {
        self.version = ticket();
        self.copied = false;
        self.jobs = None;
        self.preview = None;
        self.ready = None;
        self.hovering = None;
        self.choosing = None;
        self.error = None;
        self.posters.clear();
    }
    fn refresh(&mut self) -> Task<Msg> {
        let query = self.query.trim().to_lowercase();
        self.items = match self.shelf {
            Shelf::Russy => pack::results(&query),
            Shelf::Online => Vec::new(),
            Shelf::Mine => self
                .paths
                .iter()
                .filter_map(|path| {
                    let title = path.file_stem()?.to_str()?.to_owned();
                    title.to_lowercase().contains(&query).then(|| Item {
                        title,
                        source: Source::Local(path.clone()),
                    })
                })
                .collect(),
        };
        self.page = self.page.min(self.pages().saturating_sub(1));
        self.load_page()
    }
    pub fn active_query(&self) -> &str {
        &self.active_query
    }
    pub fn can_submit(&self) -> bool {
        self.shelf == Shelf::Online
            && !self.busy
            && (!self.query.trim().is_empty() || self.error.is_some())
    }

    pub fn can_previous(&self) -> bool {
        self.page > 0 || self.batch > 0
    }
    pub fn can_next(&self) -> bool {
        self.page + 1 < self.pages() || self.more
    }
    pub fn page_number(&self) -> String {
        if self.shelf == Shelf::Online {
            format!("Page {}", self.batch * 2 + self.page + 1)
        } else {
            format!("{} / {}", self.page + 1, self.pages())
        }
    }
    fn search(&mut self, term: String, batch: usize, file: Option<PathBuf>) -> Task<Msg> {
        self.active_query = term;
        self.reverse = batch < self.batch;
        self.batch = batch;
        self.more = false;
        self.invalidate();
        self.busy = true;
        self.searched = true;
        self.page = 0;
        self.items.clear();
        let version = self.version;
        let (task, handle) = Task::perform(
            klipy::search(self.active_query.clone(), batch + 1, file),
            move |r| Msg::Gifs(Event::Results(version, r)),
        )
        .abortable();
        self.jobs = Some(handle.abort_on_drop());
        task
    }

    fn load_page(&mut self) -> Task<Msg> {
        self.invalidate();
        let version = self.version;
        let items = self.visible().to_vec();
        self.posters.resize(items.len(), None);
        if items.is_empty() {
            return Task::none();
        }
        let stream = iced::futures::stream::iter(items.into_iter().enumerate())
            .map(|(i, item)| async move { (i, item.poster().await) })
            .buffer_unordered(2);
        let (task, handle) = Task::run(stream, move |(i, r)| {
            Msg::Gifs(Event::Poster(version, i, r))
        })
        .abortable();
        self.jobs = Some(handle.abort_on_drop());
        task
    }
    fn local(
        &mut self,
        future: impl Future<Output = Outcome<Vec<PathBuf>>> + Send + 'static,
    ) -> Task<Msg> {
        self.invalidate();
        self.busy = true;
        let version = self.version;
        let (task, handle) =
            Task::perform(future, move |r| Msg::Gifs(Event::Bookmarks(version, r))).abortable();
        self.bookmarks = Some(handle.abort_on_drop());
        task
    }
    fn switch(&mut self, shelf: Shelf, file: Option<PathBuf>) -> Task<Msg> {
        *self = Self {
            shelf,
            ..Self::default()
        };
        let task = match shelf {
            Shelf::Russy => self.refresh(),
            Shelf::Online => self.search(String::new(), 0, file),
            Shelf::Mine => self.local(async { library::load(&library::index()?).await }),
        };
        Task::batch([operation::focus("gif-search"), task])
    }
    fn preview(&mut self, i: usize, immediate: bool) -> Task<Msg> {
        let item = self.visible()[i].clone();
        let cached = self.posters[i]
            .as_ref()
            .and_then(|result| result.as_ref().ok())
            .and_then(|p| p.original.clone());
        self.ready = None;
        self.error = None;
        let version = self.version;
        let (task, handle) = Task::perform(
            async move {
                if !immediate {
                    tokio::time::sleep(DWELL).await;
                }
                item.prepare(cached).await
            },
            move |r| Msg::Gifs(Event::Ready(version, i, r)),
        )
        .abortable();
        self.preview = Some(handle.abort_on_drop());
        task
    }
}

impl App {
    pub(super) fn can_attach(&self) -> bool {
        self.panel == Panel::Chat
            && self.timeline.is_some()
            && !self.selected.is_empty()
            && self.rights.send
            && !self.draft.sending
            && self.pending_file.is_none()
            && self.draft.reply.is_none()
            && self.draft.edit.is_none()
    }
    pub(super) fn open_gifs(&mut self) -> Task<Msg> {
        if !self.can_attach() {
            return Task::none();
        }
        self.draft.suggestions = None;
        self.images.close();
        self.menu = Some(Menu::Gifs);
        self.gifs.switch(Shelf::Online, self.klipy_file.clone())
    }
    fn stage_gif(&mut self, ready: Arc<Ready>) -> Task<Msg> {
        self.menu = None;
        self.gifs = Picker::default();
        if !self.can_attach() {
            self.notice = "You can’t attach a GIF here right now.";
            return Task::none();
        }
        self.pending_file = Some(transfer::Pending {
            room: self.selected.clone(),
            data: ready.data.clone(),
            preview: Some(ready.preview.clone()),
            playing: !self.prefs.reduce_motion,
            progress: None,
            error: None,
        });
        operation::focus("composer")
    }
    pub(super) fn gif_event(&mut self, event: Event) -> Task<Msg> {
        if !matches!(self.menu, Some(Menu::Gifs)) {
            return Task::none();
        }
        let p = &mut self.gifs;
        let valid = |v, i| v == p.version && i < p.posters.len() && p.choosing.is_none();
        match event {
            Event::Switch(shelf) => return p.switch(shelf, self.klipy_file.clone()),
            Event::Query(q) if q != p.query => {
                p.query = q;
                if p.shelf == Shelf::Online {
                    if p.query.trim().is_empty() && !p.active_query.is_empty() {
                        return p.search(String::new(), 0, self.klipy_file.clone());
                    }
                    return Task::none();
                }
                p.page = 0;
                if !p.busy {
                    return p.refresh();
                }
            }
            Event::Search if p.can_submit() => {
                return p.search(p.query.trim().to_owned(), 0, self.klipy_file.clone());
            }
            Event::PickConfig if p.shelf == Shelf::Online && !p.busy => {
                let version = p.version;
                return Task::perform(
                    async {
                        rfd::AsyncFileDialog::new()
                            .set_title("Choose the .env containing RUSSY_CROSS")
                            .pick_file()
                            .await
                            .map(|file| file.path().to_owned())
                    },
                    move |path| Msg::Gifs(Event::Config(version, path)),
                );
            }
            Event::Config(v, Some(file)) if v == p.version && p.shelf == Shelf::Online => {
                self.klipy_file = Some(file);
                return Task::batch([
                    operation::focus("gif-search"),
                    p.search(p.active_query.clone(), 0, self.klipy_file.clone()),
                ]);
            }
            Event::Results(v, result) if v == p.version && p.shelf == Shelf::Online && p.busy => {
                p.busy = false;
                p.jobs = None;
                match result {
                    Ok(result) => {
                        p.items = result.items;
                        p.more = result.more;
                        if p.reverse {
                            p.page = p.pages().saturating_sub(1);
                        }
                        return p.load_page();
                    }
                    Err(e) => p.error = Some(e),
                }
            }
            Event::CopySource(v, i) if valid(v, i) => {
                if let Some(asset) = p.visible()[i].link() {
                    let link = asset.url().to_owned();
                    p.copied = true;
                    return iced::clipboard::write(link);
                }
            }
            Event::Page(by) if !p.busy && (p.can_previous() || p.can_next()) => {
                if p.page == 0 && by < 0 && p.batch > 0 {
                    return p.search(p.active_query.clone(), p.batch - 1, self.klipy_file.clone());
                }
                if p.page + 1 >= p.pages() && by > 0 && p.more {
                    return p.search(p.active_query.clone(), p.batch + 1, self.klipy_file.clone());
                }
                if p.pages() == 0 {
                    return Task::none();
                }
                p.page = p.page.saturating_add_signed(by).min(p.pages() - 1);
                return p.load_page();
            }
            Event::Add if p.shelf == Shelf::Mine && !p.busy => {
                p.query.clear();
                p.page = 0;
                return p.local(library::choose());
            }
            Event::Remove(v, i) if valid(v, i) => {
                if let Source::Local(path) = p.visible()[i].source.clone() {
                    return p
                        .local(async move { library::remove(&library::index()?, &path).await });
                }
            }
            Event::Bookmarks(v, result) if v == p.version && p.busy && p.shelf == Shelf::Mine => {
                p.busy = false;
                p.bookmarks = None;
                let error = match result {
                    Ok(paths) => {
                        p.paths = paths;
                        None
                    }
                    Err(message) => Some(message),
                };
                let task = p.refresh();
                p.error = error;
                return task;
            }
            Event::Poster(v, i, r) if v == p.version => {
                if let Some(tile) = p.posters.get_mut(i) {
                    let loaded = r.is_ok();
                    *tile = Some(r);
                    if loaded && p.hovering == Some(i) && p.choosing.is_none() {
                        return p.preview(i, false);
                    }
                }
            }
            Event::Hover(v, i, true) if valid(v, i) && !self.prefs.reduce_motion => {
                p.hovering = Some(i);
                if matches!(p.posters[i], Some(Ok(_))) {
                    return p.preview(i, false);
                }
            }
            Event::Hover(v, i, false) if valid(v, i) && p.hovering == Some(i) => {
                p.hovering = None;
                p.preview = None;
                p.ready = None;
            }
            Event::Choose(v, i) if valid(v, i) => {
                if p.shelf == Shelf::Online && p.posters[i].is_none() {
                    return Task::none();
                }
                if let Some((j, ready)) = p.ready.take()
                    && i == j
                {
                    return self.stage_gif(ready);
                }
                p.choosing = Some(i);
                if p.hovering != Some(i) || p.preview.is_none() {
                    return p.preview(i, true);
                }
            }
            Event::Ready(v, i, r) if v == p.version && p.choosing.or(p.hovering) == Some(i) => {
                p.preview = None;
                match r {
                    Ok(ready) if p.choosing.is_some() => return self.stage_gif(ready),
                    Ok(ready) => p.ready = Some((i, ready)),
                    Err(e) => {
                        if p.choosing.take().is_some() {
                            p.error = Some(e);
                        }
                        p.posters[i] = Some(Err(e));
                    }
                }
            }
            _ => {}
        }
        Task::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picker() -> App {
        let mut app = App {
            menu: Some(Menu::Gifs),
            ..Default::default()
        };
        drop(app.gifs.switch(Shelf::Russy, None));
        app
    }

    #[test]
    fn stale_events_cannot_change_a_new_page_room_or_session() {
        let mut app = picker();
        let v = app.gifs.version;
        assert_eq!(app.gifs.visible().len(), PER_PAGE);
        assert_eq!(app.gifs.pages(), 2);
        drop(app.gif_event(Event::Page(1)));
        assert_ne!(app.gifs.version, v);
        drop(app.gif_event(Event::Choose(v, 1)));
        assert!(app.gifs.choosing.is_none());
        let next = app.gifs.version;
        drop(app.gif_event(Event::Choose(next, 1)));
        assert_eq!(app.gifs.choosing, Some(1));
        drop(app.gif_event(Event::Query("Rocket".into())));
        assert_eq!(app.gifs.visible().len(), 1);
        assert_eq!(app.gifs.page, 0);
        drop(app.gif_event(Event::Ready(next, 1, Err("late"))));
        assert!(app.gifs.error.is_none());
        app.clear_room();
        assert!(app.gifs.posters.is_empty() && app.gifs.query.is_empty());
        app.reset();
        app.menu = Some(Menu::Gifs);
        drop(app.gifs.switch(Shelf::Russy, None));
        drop(app.gif_event(Event::Poster(v, 0, Err("late"))));
        assert!(app.gifs.posters[0].is_none());
        assert!(app.pending_file.is_none());
    }

    #[test]
    fn read_only_and_reduced_motion_do_not_start_previews() {
        let mut app = App::default();
        app.selected.push_str("!room:example.org");
        drop(app.update(Msg::Menu(Menu::Gifs)));
        assert!(app.menu.is_none());
        let mut app = picker();
        app.prefs.reduce_motion = true;
        drop(app.gif_event(Event::Hover(app.gifs.version, 0, true)));
        assert!(app.gifs.preview.is_none());
        drop(app.update(Msg::Back));
        assert!(app.menu.is_none() && app.gifs.visible().is_empty());
    }

    #[test]
    fn online_default_loads_trending_without_inheriting_private_terms() {
        let mut app = picker();
        drop(app.gif_event(Event::Query("personal filename".into())));
        drop(app.gif_event(Event::Switch(Shelf::Online)));
        assert!(app.gifs.query.is_empty());
        assert!(app.gifs.active_query().is_empty());
        assert!(app.gifs.busy && app.gifs.jobs.is_some());
        let trending = app.gifs.version;
        drop(app.gif_event(Event::Query("earth".into())));
        assert_eq!(app.gifs.active_query(), "");
        assert!(app.gifs.busy && app.gifs.jobs.is_some());
        drop(app.gif_event(Event::Results(trending, Err("missing"))));
        assert!(!app.gifs.busy && app.gifs.can_submit());
        drop(app.gif_event(Event::Search));
        assert_eq!(app.gifs.active_query(), "earth");
        assert!(app.gifs.busy && app.gifs.jobs.is_some());
        let search_v = app.gifs.version;
        drop(app.gif_event(Event::Query(String::new())));
        assert_eq!(app.gifs.active_query(), "");
        assert!(app.gifs.busy && app.gifs.jobs.is_some());
        drop(app.gif_event(Event::Results(search_v, Err("stale"))));
        assert!(app.gifs.error.is_none() && app.gifs.visible().is_empty());
        drop(app.update(Msg::Dismiss));
        assert!(app.gifs.query.is_empty() && app.gifs.jobs.is_none());
    }

    #[tokio::test]
    async fn preview_keeps_the_selected_bytes_until_upload() {
        let item = pack::results("coffee").pop().unwrap();
        let still = item.clone().poster().await.unwrap();
        assert!(still.preview.clip.is_none());
        let original = still.original.unwrap();
        let selected = item.prepare(Some(original.clone())).await.unwrap();
        let transfer::Data::File(media::Upload::Gif { filename, bytes }) = &selected.data else {
            panic!("expected a file")
        };
        assert!(Arc::ptr_eq(&original, bytes));
        assert_eq!(filename, "Coffee.gif");
        assert!(selected.preview.clip.is_some());
    }
}
