use super::*;

impl App {
    pub(super) fn rooms_event(&mut self, msg: Msg) -> Task<Msg> {
        let g = self.generation;
        match msg {
            Msg::Invitee(v) => self.invitee = v,
            Msg::Topic(v) => self.topic = v,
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
                    if matches!(what, Change::Invite) {
                        self.invitee.clear();
                    }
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
            _ => {}
        }
        Task::none()
    }
}
