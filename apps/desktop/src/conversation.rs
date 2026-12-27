use super::*;

impl App {
    pub(super) fn conversation_event(&mut self, msg: Msg) -> Task<Msg> {
        let g = self.generation;
        let sid = self.session;
        match msg {
            Msg::RoomsScrolled(window) if window != self.navigation.window => {
                self.navigation.window = window;
                return self.load_faces();
            }
            Msg::Filter(v) => {
                self.filter = v;
                return self.filter_rooms();
            }
            Msg::Section(section) => {
                self.clear_room();
                self.hidden = false;
                self.section = section;
                self.filter.clear();
                return self.filter_rooms();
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
            Msg::Avatar(n, url, a) if n == sid => return self.store_face(url, a),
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
            Msg::AtLatest(at_bottom) => {
                self.history.away = !at_bottom;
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
                    && let Some(content) = display.content.get_mut()
                {
                    content.perform(a);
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
                if let Action::React(id, key) = &action {
                    let removing = self
                        .lines
                        .iter()
                        .find(|l| &l.id == id)
                        .is_some_and(|l| l.reactions.iter().any(|r| r.key == *key && r.own));
                    if !self.can_react(id, removing) {
                        self.notice = "This reaction is unavailable.";
                        return Task::none();
                    }
                }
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
            _ => {}
        }
        Task::none()
    }
}
