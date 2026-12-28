mod conversation;
mod directory;
mod emoji;
mod event;
mod gifs;
mod room_list;
mod rooms;
mod session;
use event::{Menu, Msg, Page, Panel};
mod compose;
mod keys;
mod preferences;
mod security;
mod transfer;
use compose::{Draft, Intent};
mod animation;
mod avatars;
mod brand;
mod design;
mod history;
mod icons;
mod launcher;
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
    #[cfg(target_os = "macos")]
    launcher::dock_icon();
    iced::application(App::boot, App::update, App::view)
        .title("Russy")
        .window(launcher::settings())
        .centered()
        .settings(design::typography())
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

#[derive(Default)]
struct App {
    invitee: String,
    topic: String,
    members: Vec<Member>,
    member_query: String,
    profile: Option<String>,
    account: community::Account,
    directory: directory::Directory,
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
    navigation: room_list::Index,
    emoji: emoji::Picker,
    gifs: gifs::Picker,
    klipy_file: Option<std::path::PathBuf>,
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
    avatars: avatars::Cache,
    width: f32,
    height: f32,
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
            height: self.height,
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
        self.directory.reset();
        self.rights = Default::default();
        self.generation += 1;
        self.invitee.clear();
        self.topic.clear();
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
        self.gifs = Default::default();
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
        let (task, handle) = Task::perform(sync::changes(client, self.connection), move |r| {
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
        self.room_by_id(&self.selected)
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
                | Msg::ReduceMotion
                | Msg::Emoji(emoji::Event::Tone(_))
                | Msg::TypingPreference
        );
        let media = matches!(
            msg,
            Msg::Lines(..) | Msg::More | Msg::Jump(_) | Msg::Latest | Msg::History(..) | Msg::Newer
        );
        let scale = self.prefs.scale();
        let task = self.dispatch(msg);
        // Zoom changes the logical viewport before a native resize arrives.
        if scale != self.prefs.scale() {
            self.height *= scale / self.prefs.scale();
            self.resize(self.width * scale / self.prefs.scale());
        }
        if save {
            return Task::batch([task, self.save_preferences()]);
        }
        if media {
            Task::batch([task, self.previews(), self.load_faces()])
        } else {
            task
        }
    }
    fn resize(&mut self, width: f32) {
        if self.narrow() && width >= design::NARROW {
            self.hidden = false;
        }
        if width < design::NARROW && !self.narrow() {
            self.hidden = !self.selected.is_empty() || self.panel != Panel::Chat;
        }
        self.width = width;
    }
    fn dispatch(&mut self, msg: Msg) -> Task<Msg> {
        if self.comparison.is_some() && matches!(msg, Msg::Back | Msg::Dismiss) {
            self.comparison = None;
            self.verification += 1;
            return Task::none();
        }

        let g = self.generation;
        let sid = self.session;
        let switch_picker = matches!(
            (&self.menu, &msg),
            (Some(Menu::Gifs), Msg::Menu(Menu::Emoji(None)))
                | (Some(Menu::Emoji(None)), Msg::Menu(Menu::Gifs))
        );
        let modal =
            self.menu.is_some() || self.comparison.is_some() || self.images.viewer().is_some();
        if (modal
            && !switch_picker
            && matches!(
                msg,
                Msg::Quick
                    | Msg::First
                    | Msg::Step(_)
                    | Msg::Find
                    | Msg::Latest
                    | Msg::OpenSettings
                    | Msg::Menu(Menu::Emoji(_) | Menu::Gifs)
                    | Msg::Context
            ))
            || (self.client.is_none() && matches!(msg, Msg::Quick | Msg::Settings(_)))
        {
            return Task::none();
        }
        match msg {
            Msg::Context if self.panel == Panel::Chat && self.picked().is_some() => {
                self.menu = Some(Menu::Message);
                return operation::focus_next();
            }
            Msg::OpenSettings => return self.update(Msg::Settings(Page::Account)),
            Msg::Quick => {
                self.panel = Panel::Chat;
                self.secret.clear();
                self.hidden = false;
                self.filter.clear();
                self.people = false;
                return Task::batch([self.filter_rooms(), operation::focus("filter")]);
            }
            Msg::First => {
                let target = self.first_room().map(Self::target);
                if let Some(target) = target {
                    return self.update(target);
                }
            }
            Msg::Step(delta) if self.panel == Panel::Chat => return self.step(delta),
            Msg::Resize(size) => {
                self.height = size.height;
                self.resize(size.width);
            }
            Msg::ToggleNav => self.hidden = !self.hidden,
            Msg::Menu(Menu::Gifs) => return self.open_gifs(),
            Msg::Gifs(event) => return self.gif_event(event),
            Msg::Menu(Menu::Emoji(target)) => {
                if switch_picker {
                    self.gifs = Default::default();
                    self.menu = None;
                }
                return self.open_emoji(target);
            }
            Msg::Back | Msg::Dismiss if matches!(self.menu, Some(Menu::Gifs)) => {
                self.gifs = Default::default();
                self.menu = None;
                return operation::focus("composer");
            }
            Msg::Emoji(event) => return self.emoji_event(event),
            Msg::Menu(m) => self.menu = Some(m),
            Msg::Back | Msg::Dismiss if matches!(self.menu, Some(Menu::Emoji(_))) => {
                let insert = matches!(self.menu, Some(Menu::Emoji(None)));
                self.menu = None;
                if insert {
                    return operation::focus("composer");
                }
            }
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
            Msg::ReduceMotion => {
                self.prefs.reduce_motion = !self.prefs.reduce_motion;
                if self.prefs.reduce_motion
                    && let Some(file) = &mut self.pending_file
                {
                    file.playing = false;
                }
                if self.prefs.reduce_motion
                    && let Some(active) = &mut self.images.active
                {
                    active.playing = false;
                }
            }
            Msg::Images => {
                self.prefs.no_images = !self.prefs.no_images;
                if self.prefs.no_images {
                    self.images.clear_previews();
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
            Msg::Server(_)
            | Msg::Secret(_)
            | Msg::User(_)
            | Msg::Discover
            | Msg::Found(_)
            | Msg::Reset
            | Msg::Restore
            | Msg::Forget
            | Msg::Login(_)
            | Msg::Session(_)
            | Msg::Cached(..)
            | Msg::Synced(..)
            | Msg::Logout
            | Msg::LoggedOut(_) => return self.session_event(msg),
            Msg::RoomsScrolled(_)
            | Msg::Filter(_)
            | Msg::Section(_)
            | Msg::Select(_)
            | Msg::Avatar(..)
            | Msg::Opened(..)
            | Msg::Typing(..)
            | Msg::Lines(..)
            | Msg::AtLatest(_)
            | Msg::Jump(_)
            | Msg::Newer
            | Msg::SelectText(..)
            | Msg::Draft(_)
            | Msg::Send
            | Msg::Sent(..)
            | Msg::For(..)
            | Msg::Insert(_)
            | Msg::Cancel
            | Msg::Rights(..)
            | Msg::ToggleEnter
            | Msg::More
            | Msg::History(..)
            | Msg::Latest
            | Msg::Zone(_)
            | Msg::Hover(..)
            | Msg::Pick(_)
            | Msg::Act(_)
            | Msg::Accept => return self.conversation_event(msg),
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
            Msg::Invitee(_)
            | Msg::Topic(_)
            | Msg::Changed(_)
            | Msg::Members
            | Msg::Loaded(..)
            | Msg::Confirm(..)
            | Msg::Change(..) => return self.rooms_event(msg),
            Msg::Settings(_)
            | Msg::Refresh
            | Msg::Verify(_)
            | Msg::Compare(..)
            | Msg::Decide(_)
            | Msg::Verified(..)
            | Msg::Revoke(_)
            | Msg::Decrypt(_)
            | Msg::Security(..)
            | Msg::Keys(..)
            | Msg::Recover
            | Msg::Backup => return self.security_event(msg),
            Msg::Explore(event) => return self.explore_event(event),
            Msg::Show(panel) => {
                self.menu = None;
                if self.narrow() {
                    self.hidden = true;
                }
                self.pending = None;
                self.invitee.clear();
                self.topic.clear();
                self.secret.clear();
                self.notice = "";
                self.directory.reset();
                self.panel = panel;
                if panel == Panel::Explore {
                    return operation::focus("directory");
                }
                if panel == Panel::Room
                    && let Some(c) = self.current()
                {
                    let room = c.room.clone();
                    self.topic = room.topic().unwrap_or_default();
                    return Task::perform(community::rights(room), move |r| Msg::Rights(g, r));
                }
                if panel == Panel::Account && matches!(self.page, Page::Recovery | Page::Devices) {
                    return self.refresh_trust();
                }
            }
            Msg::Done(n, result) if n == g => {
                self.notice = result.err().unwrap_or("");
                if self.panel == Panel::Account {
                    return self.refresh_trust();
                }
            }
            Msg::Back if self.images.viewer().is_some() => self.images.close(),
            Msg::Back if self.menu.is_some() => self.menu = None,
            Msg::Back if self.pending.is_some() => self.pending = None,
            Msg::Back
                if self.profile.is_some()
                    && ((self.people && self.panel == Panel::Chat)
                        || self.panel == Panel::Members) =>
            {
                self.profile = None
            }
            Msg::Back if self.panel == Panel::Members => self.panel = Panel::Room,
            Msg::Back if self.panel != Panel::Chat => {
                self.directory.reset();
                self.panel = Panel::Chat;
                self.secret.clear();
                self.notice = "";
                if self.timeline.is_none() {
                    self.hidden = false;
                    self.clear_room();
                }
            }
            Msg::Back
                if !self.draft.sending
                    && (self.draft.reply.is_some() || self.draft.edit.is_some()) =>
            {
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
