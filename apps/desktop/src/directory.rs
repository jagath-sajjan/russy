//! Each explorer visit has its own form and request identity. An old search
//! must never replace the directory of a different visit or account.
use super::*;

#[derive(Default, Clone, Copy, PartialEq)]
pub enum Mode {
    #[default]
    Browse,
    Join,
    Create,
}

#[derive(Clone)]
pub enum Event {
    Switch(Mode),
    Input(String),
    Search,
    Create(bool),
    Join(String),
    Results(u64, u64, Outcome<Vec<(String, String)>>),
    Finished(u64, u64, Outcome<()>),
}
#[derive(Default)]
pub struct Directory {
    pub mode: Mode,
    pub input: String,
    pub busy: bool,
    pub results: Vec<(String, String)>,
    visit: u64,
}
impl Directory {
    pub fn reset(&mut self) {
        *self = Self {
            visit: self.visit + 1,
            ..Self::default()
        };
    }
}
impl App {
    pub(super) fn explore_event(&mut self, event: Event) -> Task<Msg> {
        if self.panel != Panel::Explore {
            return Task::none();
        }
        let sid = self.session;
        let form = &mut self.directory;
        let visit = form.visit;
        match event {
            Event::Results(s, v, result) if s == sid && v == visit => {
                form.busy = false;
                match result {
                    Ok(rooms) => {
                        self.notice = if rooms.is_empty() {
                            "No matching public rooms."
                        } else {
                            ""
                        };
                        form.results = rooms;
                    }
                    Err(e) => self.notice = e,
                }
            }
            Event::Finished(s, v, result) if s == sid && v == visit => {
                form.busy = false;
                match result {
                    Ok(()) => {
                        let _ = self.update(Msg::Back);
                        self.notice = "The room will appear after sync.";
                    }
                    Err(e) => self.notice = e,
                }
            }
            Event::Switch(mode) if !form.busy || form.mode == Mode::Browse => {
                form.reset();
                form.mode = mode;
                self.notice = "";
                return operation::focus("directory");
            }
            Event::Input(value) if !form.busy => form.input = value,
            Event::Join(address) if !form.busy && !address.trim().is_empty() => {
                if let Some(client) = self.client.clone() {
                    form.busy = true;
                    self.notice = "Joining…";
                    return Task::perform(community::join(client, address), move |r| {
                        Msg::Explore(Event::Finished(sid, visit, r))
                    });
                }
            }
            Event::Create(space) if !form.busy && !form.input.trim().is_empty() => {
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
                    form.busy = true;
                    self.notice = "Creating…";
                    return Task::perform(
                        community::create(client, form.input.clone(), space, parent),
                        move |r| Msg::Explore(Event::Finished(sid, visit, r)),
                    );
                }
            }
            Event::Search if !form.busy => {
                if let Some(client) = self.client.clone() {
                    form.busy = true;
                    self.notice = "Searching directory…";
                    form.results.clear();
                    return Task::perform(
                        community::discover(client, form.input.clone()),
                        move |r| Msg::Explore(Event::Results(sid, visit, r)),
                    );
                }
            }
            _ => {}
        }
        Task::none()
    }
}

#[test]
fn discard_results_after_switching_tasks() {
    let mut app = App {
        panel: Panel::Explore,
        ..Default::default()
    };
    let _ = app.explore_event(Event::Input("search".into()));
    let _ = app.explore_event(Event::Switch(Mode::Create));
    let _ = app.explore_event(Event::Results(0, 0, Ok(vec![("old".into(), "id".into())])));
    assert!(app.directory.input.is_empty() && app.directory.results.is_empty());
    assert!(app.directory.mode == Mode::Create);
}
