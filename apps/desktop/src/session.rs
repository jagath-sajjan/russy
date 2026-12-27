use super::*;

impl App {
    pub(super) fn session_event(&mut self, msg: Msg) -> Task<Msg> {
        let sid = self.session;
        match msg {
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
                self.index_rooms();
                if let Some(client) = self.client.clone() {
                    return Task::batch([self.sync(client), self.load_faces()]);
                }
            }
            Msg::Synced(s, (state, rooms)) if s == sid => {
                let mut rights = Task::none();
                if self.connection != Connection::Online && state == Connection::Online {
                    self.avatars.retry_missing();
                }
                self.connection = state;
                if state == Connection::Expired {
                    self.reset();
                    self.busy = true;
                    return Task::perform(auth::forget(), |r| Msg::LoggedOut(r.map(|_| false)));
                }
                let mut faces = Task::none();
                if state == Connection::Online {
                    let (list_changed, selected_changed) = self.apply_rooms(rooms);
                    if list_changed {
                        faces = self.load_faces();
                    }
                    if !self.selected.is_empty() && self.current().is_none() {
                        self.clear_room();
                    } else if selected_changed && let Some(c) = self.current() {
                        let generation = self.generation;
                        rights = Task::perform(community::rights(c.room.clone()), move |r| {
                            Msg::Rights(generation, r)
                        });
                    }
                }
                if let Some(client) = self.client.clone() {
                    return Task::batch([self.sync(client), faces, rights]);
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
            _ => {}
        }
        Task::none()
    }
}
