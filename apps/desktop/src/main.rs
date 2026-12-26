mod compose;
mod keys;
mod preferences;
mod security;
mod transfer;
use compose::{Draft, Intent};
mod avatars;
mod design;
mod history;
mod icons;
mod view;
use client_core::Section;
use iced::{Size, Task, futures::StreamExt, widget::operation};
use matrix_sdk::Client;
use matrix_service::community::{self, Change, Member};
use matrix_service::{
    auth::{self, LoginOptions, Method, Outcome},
    chat::{self, Action, ItemId, Line, Timeline},
    crypto, media,
    sync::{self, Channel, Connection},
};
use std::{sync::Arc, time::Instant};

fn main() -> iced::Result {
    iced::application(App::boot, App::update, App::view)
        .title("Russy")
        .window(iced::window::Settings {
            size: Size::new(1140., 760.),
            min_size: Some(Size::new(480., 460.)),
            ..Default::default()
        })
        .centered()
        .default_font(design::SANS)
        .theme(|s: &App| design::theme(s.prefs.appearance.resolve(s.system)))
        .scale_factor(|s: &App| s.prefs.scale())
        .subscription(|_| {
            iced::Subscription::batch([
                iced::window::events().filter_map(|(_, event)| match event {
                    iced::window::Event::FileDropped(path) => {
                        Some(Msg::Transfer(transfer::Event::Drop(path)))
                    }
                    _ => None,
                }),
                iced::window::resize_events().map(|(_, s)| Msg::Resize(s)),
                iced::system::theme_changes().map(Msg::System),
                iced::keyboard::listen().filter_map(keys::shortcut),
            ])
        })
        .run()
}

#[derive(Default, Clone, Copy, PartialEq)]
enum Panel {
    Members,
    Explore,
    #[default]
    Chat,
    Account,
    Room,
}

#[derive(Clone)]
enum Menu {
    Forget,
    Account,
    Revoke(String),
    Logout,
    Message,
    Remove(ItemId),
    Emoji(Option<ItemId>),
    Community,
    Channel(String),
    Room,
}
#[derive(Default, Clone, Copy, PartialEq)]
enum Page {
    Appearance,
    Notifications,
    Privacy,
    Accessibility,
    Network,
    Advanced,
    About,
    #[default]
    Account,
    Devices,
    Recovery,
}
#[derive(Clone)]
enum Msg {
    Quick,
    First,
    Step(isize),
    Account(u64, community::Account),
    MemberQuery(String),
    Profile(Option<String>),
    RoomMembers,
    Copy(String),
    Resize(Size),
    ToggleNav,
    Menu(Menu),
    Dismiss,
    Details(String),
    TogglePeople,
    Find,
    Query(String),
    Field(String),
    Join(String),
    Create(bool),
    Search,
    Results(u64, Outcome<Vec<(String, String)>>),
    Members,
    Changed(u64),
    Loaded(u64, Outcome<Vec<Member>>),
    Change(Change, String),
    Confirm(Change, String),
    Server(String),
    User(String),
    Secret(String),
    Discover,
    Found(Outcome<LoginOptions>),
    Reset,
    Login(bool),
    Session(Outcome<Option<Client>>),
    Restore,
    Forget,
    Logout,
    LoggedOut(Outcome<bool>),
    Cached(u64, Vec<Channel>),
    Synced(u64, (Connection, Vec<Channel>)),
    Filter(String),
    Section(Section),
    Select(String),
    Opened(u64, Outcome<Arc<Timeline>>),
    Lines(u64, Vec<Line>),
    Typing(u64, String),
    Avatar(u64, String, Option<iced::widget::image::Handle>),
    Accept,
    TypingSent,
    Draft(iced::widget::text_editor::Action),
    Cancel,
    Insert(String),
    For(ItemId, Intent),
    Rights(u64, community::Rights),
    ToggleEnter,
    Send,
    Sent(u64, String, Outcome<()>),
    More,
    History(u64, Outcome<bool>),
    Latest,
    Pick(ItemId),
    Hover(ItemId, bool),
    Zone(jiff::tz::TimeZone),
    Scrolled(f32),
    Jump(ItemId),
    Newer,
    SelectText(ItemId, iced::widget::text_editor::Action),

    Act(Action),

    Done(u64, Outcome<()>),
    Attach,
    Transfer(transfer::Event),
    Save,
    Show(Panel),
    Back,
    Tab(bool),
    Theme(design::Appearance),
    Zoom(i8),
    Density,
    TypingPreference,
    Images,
    Counts,
    Preferences(preferences::Preferences),
    Saved(bool),
    System(iced::theme::Mode),
    Security(u64, Arc<crypto::Status>),
    Settings(Page),
    Refresh,
    Revoke(String),
    Verify(String),
    Compare(u64, u64, String),
    Decide(bool),
    Verified(u64, u64, Outcome<()>),
    Decrypt(String),
    Keys(u64, Outcome<()>),
    Recover,
    Backup,
}

impl std::fmt::Debug for Msg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Russy event")
    }
}

#[derive(Default)]
struct App {
    field: String,
    members: Vec<Member>,
    member_query: String,
    profile: Option<String>,
    account: community::Account,
    results: Vec<(String, String)>,
    pending: Option<(Change, String)>,
    server: String,
    user: String,
    secret: String,
    methods: Option<LoginOptions>,
    busy: bool,
    restore_error: bool,
    notice: &'static str,
    client: Option<Client>,
    connection: Connection,
    session: u64,
    rooms: Vec<Channel>,
    section: Section,
    filter: String,
    prefs: preferences::Preferences,
    saving: bool,
    save_again: bool,
    system: iced::theme::Mode,
    panel: Panel,
    security: Arc<crypto::Status>,
    page: Page,
    refreshing: bool,
    keys_busy: bool,
    comparison: Option<security::Comparison>,
    verification: u64,
    avatars: std::collections::HashMap<String, Option<iced::widget::image::Handle>>,
    fetching: std::collections::HashSet<String>,
    width: f32,
    hidden: bool,
    people: bool,
    menu: Option<Menu>,
    find: bool,
    query: String,
    generation: u64,
    selected: String,
    timeline: Option<Arc<Timeline>>,
    lines: Vec<Line>,
    history: history::History,
    zone: Option<jiff::tz::TimeZone>,
    images: transfer::Images,
    pending_file: Option<transfer::Pending>,
    watch: Option<iced::task::Handle>,
    poll: Option<iced::task::Handle>,
    typing: String,
    last_notice: Option<Instant>,
    draft: Draft,
    drafts: std::collections::HashMap<String, Draft>,

    rights: community::Rights,
    loading: bool,
    end: bool,
    back: usize,
    picked: Option<ItemId>,
}

impl App {
    fn boot() -> (Self, Task<Msg>) {
        (
            Self {
                server: "matrix.org".into(),
                busy: true,
                ..Default::default()
            },
            Task::batch([
                Task::perform(auth::restore(), Msg::Session),
                iced::system::theme().map(Msg::System),
                iced::window::oldest()
                    .and_then(iced::window::size)
                    .map(Msg::Resize),
                Task::perform(preferences::load(), Msg::Preferences),
                Task::perform(
                    async {
                        tokio::task::spawn_blocking(jiff::tz::TimeZone::system)
                            .await
                            .unwrap_or(jiff::tz::TimeZone::UTC)
                    },
                    Msg::Zone,
                ),
            ]),
        )
    }

    fn reset(&mut self) {
        *self = Self {
            width: self.width,
            prefs: self.prefs,
            zone: self.zone.clone(),
            saving: self.saving,
            save_again: self.save_again,
            system: self.system,
            server: self.server.clone(),
            session: self.session + 1,
            generation: self.generation + 1,
            ..Default::default()
        };
    }

    fn clear_room(&mut self) {
        self.stash();
        self.rights = Default::default();
        self.generation += 1;
        self.field.clear();
        self.members.clear();
        self.member_query.clear();
        self.profile = None;
        self.pending = None;
        self.watch = None;
        self.menu = None;
        self.people = false;
        self.find = false;
        self.query.clear();
        self.timeline = None;
        self.selected.clear();
        self.lines.clear();
        self.history = Default::default();
        self.images = Default::default();
        if self
            .pending_file
            .as_ref()
            .is_some_and(|f| f.progress.is_none())
        {
            self.pending_file = None;
        }

        self.secret.clear();
        self.typing.clear();
        self.picked = None;

        self.back = 0;
        self.loading = false;

        self.end = false;
        self.panel = Panel::Chat;
        self.notice = "";
    }

    fn sync(&mut self, client: Client) -> Task<Msg> {
        let session = self.session;
        let (task, handle) = Task::perform(sync::poll(client, self.connection), move |r| {
            Msg::Synced(session, r)
        })
        .abortable();
        self.poll = Some(handle.abort_on_drop());
        task
    }

    fn matching_people(&self) -> impl Iterator<Item = &Member> {
        let q = self.member_query.to_lowercase();
        self.members.iter().filter(move |m| {
            q.is_empty() || m.name.to_lowercase().contains(&q) || m.id.to_lowercase().contains(&q)
        })
    }
    fn current(&self) -> Option<&Channel> {
        self.rooms.iter().find(|r| r.id == self.selected)
    }
    fn picked(&self) -> Option<&Line> {
        self.lines
            .iter()
            .find(|l| Some(&l.id) == self.picked.as_ref())
    }

    fn save_preferences(&mut self) -> Task<Msg> {
        if self.saving {
            self.save_again = true;
            return Task::none();
        }
        self.saving = true;
        Task::perform(preferences::save(self.prefs), Msg::Saved)
    }
    fn update(&mut self, msg: Msg) -> Task<Msg> {
        let save = matches!(
            msg,
            Msg::Theme(_)
                | Msg::Zoom(_)
                | Msg::Density
                | Msg::ToggleEnter
                | Msg::Counts
                | Msg::Images
                | Msg::TypingPreference
        );
        let media = matches!(
            msg,
            Msg::Lines(..) | Msg::More | Msg::Jump(_) | Msg::Latest | Msg::History(..) | Msg::Newer
        );
        let task = self.dispatch(msg);
        if save {
            return Task::batch([task, self.save_preferences()]);
        }
        if media {
            Task::batch([task, self.previews()])
        } else {
            task
        }
    }
    fn dispatch(&mut self, msg: Msg) -> Task<Msg> {
        if self.comparison.is_some() && matches!(msg, Msg::Back | Msg::Dismiss) {
            self.comparison = None;
            self.verification += 1;
            return Task::none();
        }

        let g = self.generation;
        let sid = self.session;
        let modal =
            self.menu.is_some() || self.comparison.is_some() || self.images.viewer.is_some();
        if (modal
            && matches!(
                msg,
                Msg::Quick | Msg::First | Msg::Step(_) | Msg::Find | Msg::Latest
            ))
            || (self.client.is_none() && matches!(msg, Msg::Quick | Msg::Settings(_)))
        {
            return Task::none();
        }
        match msg {
            Msg::Quick => {
                self.panel = Panel::Chat;
                self.secret.clear();
                self.hidden = false;
                self.filter.clear();
                return operation::focus("filter");
            }
            Msg::First => {
                let target = self.filtered().next().map(Self::target);
                if let Some(target) = target {
                    return self.update(target);
                }
            }
            Msg::Step(delta) if self.panel == Panel::Chat => return self.step(delta),
            Msg::Resize(size) => {
                if self.narrow() && size.width >= design::NARROW {
                    self.hidden = false;
                }
                if size.width < design::NARROW && !self.narrow() {
                    self.hidden = !self.selected.is_empty() || self.panel != Panel::Chat;
                }
                self.width = size.width;
            }
            Msg::ToggleNav => self.hidden = !self.hidden,
            Msg::Menu(m) => self.menu = Some(m),
            Msg::Dismiss => {
                self.menu = None;
                self.notice = "";
            }
            Msg::Details(id) => {
                self.menu = None;
                if self.selected != id {
                    self.clear_room();
                    self.draft = self.drafts.remove(&id).unwrap_or_default();
                    self.selected = id;
                }
                return self.update(Msg::Show(Panel::Room));
            }
            Msg::Copy(value) => {
                self.notice = "Copied to clipboard.";
                return iced::clipboard::write(value);
            }
            Msg::Account(s, account) if s == sid => {
                self.account = account;
                return self.load_faces();
            }
            Msg::MemberQuery(q) => {
                self.member_query = q;
                self.profile = None;
                self.pending = None;
                return self.load_faces();
            }
            Msg::Profile(id) => {
                self.pending = None;
                self.profile = id;
            }
            Msg::RoomMembers => {
                self.panel = Panel::Members;
                return self.update(Msg::Members);
            }
            Msg::TogglePeople if self.panel == Panel::Members => self.panel = Panel::Room,
            Msg::TogglePeople => {
                self.people = !self.people;
                if self.people {
                    return self.update(Msg::Members);
                }
            }
            Msg::Find if self.timeline.is_some() && self.panel == Panel::Chat => {
                self.people = false;
                if self.narrow() {
                    self.hidden = true;
                }
                self.find = !self.find;
                self.query.clear();
                if self.find {
                    return operation::focus("query");
                }
            }
            Msg::Query(q) => self.query = q,
            Msg::Tab(reverse) => {
                return if reverse {
                    operation::focus_previous()
                } else {
                    operation::focus_next()
                };
            }
            Msg::System(m) => self.system = m,
            Msg::Preferences(mut p) => {
                p.zoom = p.zoom.clamp(-1, 3);
                self.prefs = p;
            }
            Msg::Theme(mode) => self.prefs.appearance = mode,
            Msg::Zoom(step) => self.prefs.zoom = (self.prefs.zoom + step).clamp(-1, 3),
            Msg::Density => self.prefs.compact = !self.prefs.compact,
            Msg::Counts => self.prefs.hide_counts = !self.prefs.hide_counts,
            Msg::Images => {
                self.prefs.no_images = !self.prefs.no_images;
                if self.prefs.no_images {
                    self.images.previews.clear();
                } else {
                    return self.previews();
                }
            }
            Msg::TypingPreference => self.prefs.no_typing = !self.prefs.no_typing,
            Msg::Saved(ok) => {
                self.saving = false;
                if !ok {
                    self.notice = "Could not save preferences.";
                }
                if self.save_again {
                    self.save_again = false;
                    return self.save_preferences();
                }
            }
            Msg::Server(v) => self.server = v,
            Msg::Secret(v) => self.secret = v,
            Msg::User(v) => self.user = v,
            Msg::Discover if !self.busy => {
                if self.server.trim().is_empty() {
                    self.notice = "Enter your Matrix homeserver.";
                    return Task::none();
                }
                self.busy = true;
                self.notice = "";
                return Task::perform(auth::discover(self.server.clone()), Msg::Found);
            }
            Msg::Found(result) => {
                self.busy = false;
                match result {
                    Ok(m) => self.methods = Some(m),
                    Err(e) => self.notice = e,
                }
            }
            Msg::Reset => self.reset(),
            Msg::Restore => {
                self.busy = true;
                return Task::perform(auth::restore(), Msg::Session);
            }
            Msg::Forget => {
                self.menu = None;
                self.busy = true;
                return Task::perform(auth::forget(), |r| Msg::LoggedOut(r.map(|_| false)));
            }
            Msg::Login(browser) if !self.busy => {
                if !browser && (self.user.trim().is_empty() || self.secret.is_empty()) {
                    self.notice = "Enter your username and password.";
                    return Task::none();
                }
                if let Some(options) = self.methods.clone() {
                    self.busy = true;
                    self.notice = "";
                    let password = std::mem::take(&mut self.secret);
                    let method = if browser {
                        Method::Browser
                    } else {
                        Method::Password(self.user.clone(), password)
                    };
                    return Task::perform(auth::login(options, method), |r| {
                        Msg::Session(r.map(Some))
                    });
                }
            }

            Msg::Session(result) => {
                self.busy = false;
                self.notice = "";
                match result {
                    Ok(Some(client)) => {
                        self.client = Some(client.clone());
                        self.restore_error = false;
                        return Task::batch([
                            Task::perform(community::account(client.clone()), move |r| {
                                Msg::Account(sid, r)
                            }),
                            Task::perform(async move { sync::rooms(&client).await }, move |r| {
                                Msg::Cached(sid, r)
                            }),
                        ]);
                    }
                    Ok(None) => self.reset(),
                    Err(e) => {
                        self.restore_error = self.methods.is_none();
                        self.notice = e;
                    }
                }
            }
            Msg::Cached(s, rooms) if s == sid => {
                self.rooms = rooms;
                if let Some(client) = self.client.clone() {
                    return Task::batch([self.sync(client), self.load_faces()]);
                }
            }
            Msg::Synced(s, (state, rooms)) if s == sid => {
                self.connection = state;
                if state == Connection::Expired {
                    self.reset();
                    self.busy = true;
                    return Task::perform(auth::forget(), |r| Msg::LoggedOut(r.map(|_| false)));
                }
                if state == Connection::Online {
                    self.rooms = rooms;
                    if !self.selected.is_empty() && self.current().is_none() {
                        self.clear_room();
                    }
                }
                if let Some(client) = self.client.clone() {
                    return Task::batch([self.sync(client), self.load_faces()]);
                }
            }
            Msg::Logout => {
                if let Some(client) = self.client.take() {
                    self.reset();
                    self.busy = true;
                    return Task::perform(auth::logout(client), Msg::LoggedOut);
                }
            }
            Msg::LoggedOut(result) => {
                self.reset();
                match result {
                    Ok(true) => self.notice = "Signed out.",
                    Ok(false) => {
                        self.notice =
                            "Session cleared locally. Check active devices in your other client."
                    }
                    Err(e) => {
                        self.restore_error = true;
                        self.notice = e
                    }
                }
            }
            Msg::Filter(v) => self.filter = v,
            Msg::Section(section) => {
                self.clear_room();
                self.hidden = false;
                self.section = section;
                self.filter.clear();
            }
            Msg::Select(id) => {
                self.clear_room();
                self.hidden = self.narrow();
                self.draft = self.drafts.remove(&id).unwrap_or_default();
                self.selected = id;
                if let Some(c) = self.current() {
                    if c.invited || c.space {
                        self.panel = Panel::Room;
                        return self.update(Msg::Show(Panel::Room));
                    } else {
                        let g = self.generation;
                        let room = c.room.clone();
                        self.loading = true;
                        return Task::batch([
                            Task::perform(community::rights(room.clone()), move |r| {
                                Msg::Rights(g, r)
                            }),
                            Task::perform(chat::open(room), move |r| Msg::Opened(g, r)),
                        ]);
                    }
                }
            }
            Msg::Avatar(n, url, a) if n == sid => self.store_face(url, a),
            Msg::Opened(n, r) if n == g => {
                self.loading = false;
                match r {
                    Err(e) => self.notice = e,
                    Ok(t) => {
                        self.timeline = Some(t.clone());
                        let typing =
                            Task::run(chat::typing(t.room().clone()), move |s| Msg::Typing(g, s));
                        let stream = iced::futures::stream::once(chat::watch(t)).flatten();
                        let (task, h) =
                            Task::batch([typing, Task::run(stream, move |v| Msg::Lines(g, v))])
                                .abortable();
                        self.watch = Some(h.abort_on_drop());
                        return task;
                    }
                }
            }
            Msg::Typing(n, s) if n == g => self.typing = s,
            Msg::Lines(n, v) if n == g => return self.update_lines(v),
            Msg::Scrolled(y) => {
                self.history.away = y > 24.;
                if !self.history.away && self.back == 0 {
                    self.history.new = 0;
                }
            }
            Msg::Jump(id) => {
                if let Some(i) = self.lines.iter().position(|l| l.id == id) {
                    self.query.clear();
                    self.find = false;
                    self.picked = Some(id);
                    self.back = self.lines.len() - i - 1;
                    self.prepare_page();
                    return bottom();
                }
            }
            Msg::Newer => {
                self.back = self.back.saturating_sub(50);
                self.history.away = true;
                self.prepare_page();
                return operation::snap_to_end("history");
            }
            Msg::SelectText(id, a) => {
                if !a.is_edit()
                    && let Some(display) = self.history.visible.get_mut(&id)
                {
                    display.content.perform(a);
                    self.picked = Some(id);
                }
            }
            Msg::Draft(_)
            | Msg::Send
            | Msg::Sent(..)
            | Msg::For(..)
            | Msg::Insert(_)
            | Msg::Cancel => return self.compose(msg),
            Msg::Rights(n, r) if n == g => self.rights = r,
            Msg::ToggleEnter => self.prefs.newline = !self.prefs.newline,
            Msg::More if !self.loading => {
                if client_core::page(self.lines.len(), self.back).start > 0 {
                    self.back = (self.back + 50).min(self.lines.len().saturating_sub(60));
                    self.prepare_page();
                    return bottom();
                } else if let Some(t) = self.timeline.clone() {
                    self.loading = true;
                    return Task::perform(chat::older(t), move |r| Msg::History(g, r));
                }
            }
            Msg::History(n, r) if n == g => {
                self.loading = false;
                match r {
                    Ok(end) => {
                        self.end = end;
                        self.back = self.lines.len().saturating_sub(60);
                        self.prepare_page();
                    }
                    Err(e) => self.notice = e,
                }
            }
            Msg::Latest => {
                self.back = 0;
                self.history.away = false;
                self.history.new = 0;
                self.prepare_page();
                return bottom();
            }
            Msg::Zone(zone) => {
                self.zone = Some(zone);
                self.history.visible.clear();
                self.prepare_page();
            }
            Msg::Hover(id, enter) => {
                if enter {
                    self.history.hover = Some(id)
                } else if self.history.hover.as_ref() == Some(&id) {
                    self.history.hover = None;
                }
            }
            Msg::Pick(id) => self.picked = Some(id),
            Msg::Act(action) => {
                self.menu = None;
                self.picked = None;
                if let Some(t) = self.timeline.clone() {
                    return Task::perform(chat::act(t, action), move |r| Msg::Done(g, r));
                }
            }
            Msg::Accept => {
                if let Some(c) = self.current() {
                    let room = c.room.clone();
                    return Task::perform(
                        async move {
                            room.join()
                                .await
                                .map(|_| ())
                                .map_err(|_| "Could not join room.")
                        },
                        move |r| Msg::Done(g, r),
                    );
                }
            }
            Msg::Transfer(e) => return self.transfer(e),
            Msg::Attach => {
                return Task::perform(
                    async {
                        rfd::AsyncFileDialog::new()
                            .set_title("Choose a file up to 20 MiB")
                            .pick_file()
                            .await
                    },
                    move |file| {
                        file.map_or(Msg::TypingSent, |f| {
                            Msg::Transfer(transfer::Event::Chosen(
                                g,
                                media::Upload::Path(f.path().to_owned()),
                            ))
                        })
                    },
                );
            }
            Msg::Save => {
                if let (Some(t), Some(src)) = (
                    self.timeline.clone(),
                    self.picked().and_then(|l| l.media.clone()),
                ) {
                    return Task::perform(
                        async move {
                            if let Some(f) = rfd::AsyncFileDialog::new()
                                .set_title("Save decrypted file to a new path")
                                .save_file()
                                .await
                            {
                                media::download(t, src.source, f.path().to_owned()).await?;
                            }
                            Ok(())
                        },
                        move |r| Msg::Done(g, r),
                    );
                }
            }
            Msg::Field(v) => self.field = v,
            Msg::Join(address) => {
                if let Some(client) = self.client.clone() {
                    self.notice = "Joining…";
                    return Task::perform(community::join(client, address), move |r| {
                        Msg::Done(g, r)
                    });
                }
            }
            Msg::Create(space) => {
                if let Some(client) = self.client.clone() {
                    let parent = if let Section::Space(id) = &self.section {
                        let Some(p) = self.rooms.iter().find(|c| &c.id == id) else {
                            self.notice = "Space unavailable.";
                            return Task::none();
                        };
                        Some(p.room.clone())
                    } else {
                        None
                    };
                    self.notice = "Creating…";
                    return Task::perform(
                        community::create(client, std::mem::take(&mut self.field), space, parent),
                        move |r| Msg::Done(g, r),
                    );
                }
            }
            Msg::Search => {
                if let Some(client) = self.client.clone() {
                    self.notice = "Searching directory…";
                    self.results.clear();
                    return Task::perform(
                        community::discover(client, self.field.clone()),
                        move |r| Msg::Results(g, r),
                    );
                }
            }
            Msg::Results(n, r) if n == g => match r {
                Ok(v) => {
                    self.notice = if v.is_empty() { "No results." } else { "" };
                    self.results = v
                }
                Err(e) => self.notice = e,
            },
            Msg::Changed(n) if n == g => {
                self.notice = "Room updated.";
                if self.people || self.panel == Panel::Members {
                    return self.update(Msg::Members);
                }
            }
            Msg::Members => {
                if let Some(c) = self.current() {
                    let room = c.room.clone();
                    self.notice = "Loading members…";
                    return Task::perform(community::members(room), move |r| Msg::Loaded(g, r));
                }
            }
            Msg::Loaded(n, r) if n == g => match r {
                Ok(v) => {
                    self.notice = "";
                    self.members = v;
                    return self.load_faces();
                }
                Err(e) => self.notice = e,
            },
            Msg::Confirm(what, v) => self.pending = Some((what, v)),
            Msg::Change(what, v) => {
                self.pending = None;
                if let Some(c) = self.current() {
                    let room = c.room.clone();
                    self.profile = None;
                    self.field.clear();
                    self.notice = "Updating…";
                    return Task::perform(community::change(room, what, v), move |r| {
                        if r.is_ok() {
                            Msg::Changed(g)
                        } else {
                            Msg::Done(g, r)
                        }
                    });
                }
            }
            Msg::Settings(page) => {
                self.page = page;
                return self.update(Msg::Show(Panel::Account));
            }
            Msg::Refresh => return self.refresh_trust(),
            Msg::Verify(id) => return self.verify(id),
            Msg::Compare(s, v, code) if s == sid && v == self.verification => {
                if let Some(c) = &mut self.comparison {
                    c.code = Some(code)
                }
            }
            Msg::Decide(value) => {
                if let Some(c) = &mut self.comparison
                    && c.code.is_some()
                    && let Some(tx) = c.decision.take()
                {
                    let _ = tx.send(value);
                }
            }
            Msg::Verified(s, v, r) if s == sid && v == self.verification => {
                self.comparison = None;
                self.notice = r.err().unwrap_or("Device verified.");
                return self.refresh_trust();
            }
            Msg::Revoke(id) => {
                self.menu = None;
                if let Some(client) = self.client.clone() {
                    return Task::perform(crypto::revoke(client, id), move |r| Msg::Done(g, r));
                }
            }
            Msg::Decrypt(session) => {
                if let Some(t) = self.timeline.clone() {
                    self.notice = "Retrying decryption with available keys…";
                    return Task::perform(
                        async move {
                            t.retry_decryption([session]).await;
                        },
                        move |_| Msg::Done(g, Ok(())),
                    );
                }
            }
            Msg::Show(panel) => {
                self.menu = None;
                if self.narrow() {
                    self.hidden = true;
                }
                self.pending = None;
                self.field.clear();
                self.secret.clear();
                self.panel = panel;
                if panel == Panel::Room
                    && let Some(c) = self.current()
                {
                    return Task::perform(community::rights(c.room.clone()), move |r| {
                        Msg::Rights(g, r)
                    });
                }
                if panel == Panel::Account && matches!(self.page, Page::Recovery | Page::Devices) {
                    return self.refresh_trust();
                }
            }
            Msg::Security(s, value) if s == sid => {
                self.refreshing = false;
                self.security = value;
            }
            Msg::Keys(s, r) if s == sid => {
                self.keys_busy = false;
                self.notice = r.err().unwrap_or("Key settings updated.");
                return self.refresh_trust();
            }
            Msg::Recover | Msg::Backup if !self.keys_busy => {
                self.keys_busy = true;
                if let Some(client) = self.client.clone() {
                    let key = std::mem::take(&mut self.secret);
                    let backup = matches!(msg, Msg::Backup);
                    self.notice = "Updating keys…";
                    return Task::perform(
                        async move {
                            if backup {
                                crypto::backup(client).await
                            } else {
                                crypto::recover(client, key).await
                            }
                        },
                        move |r| Msg::Keys(sid, r),
                    );
                }
            }
            Msg::Done(n, result) if n == g => {
                self.notice = result.err().unwrap_or("");
                if self.panel == Panel::Account {
                    return self.refresh_trust();
                }
            }
            Msg::Back if self.images.viewer.is_some() => self.images.viewer = None,
            Msg::Back if self.menu.is_some() => self.menu = None,
            Msg::Back if self.panel == Panel::Members => self.panel = Panel::Room,
            Msg::Back if self.panel != Panel::Chat => {
                self.panel = Panel::Chat;
                self.secret.clear();
                self.notice = "";
                if self.timeline.is_none() {
                    self.hidden = false;
                    self.clear_room();
                }
            }
            Msg::Back if self.draft.reply.is_some() || self.draft.edit.is_some() => {
                return self.compose(Msg::Cancel);
            }
            Msg::Back if self.find => {
                self.find = false;
                self.query.clear();
            }
            Msg::Back if self.people => self.people = false,
            Msg::Back => {
                self.panel = Panel::Chat;
                self.secret.clear();
                self.notice = "";
                self.picked = None;
            }
            _ => {}
        }
        Task::none()
    }
}

fn bottom() -> Task<Msg> {
    operation::snap_to("history", operation::RelativeOffset::START)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reset_drops_private_state_and_ignores_old_updates() {
        let mut app = App {
            secret: "input".into(),
            draft: Draft::default(),
            ..Default::default()
        };
        app.draft.content = iced::widget::text_editor::Content::with_text("draft");
        app.reset();
        let _ = app.update(Msg::Typing(0, "old".into()));
        assert!(app.secret.is_empty() && app.draft.content.is_empty() && app.typing.is_empty());
        assert!(!format!("{:?}", Msg::Secret("input".into())).contains("input"));
    }
}
