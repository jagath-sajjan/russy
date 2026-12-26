use super::*;
use iced::futures::stream;
use tokio::sync::oneshot;

pub struct Comparison {
    pub id: String,
    pub code: Option<String>,
    pub decision: Option<oneshot::Sender<bool>>,
}

impl App {
    pub(super) fn verify(&mut self, id: String) -> Task<Msg> {
        let Some(client) = self.client.clone() else {
            return Task::none();
        };
        let (reply, rx) = oneshot::channel();
        let (send, display) = oneshot::channel();
        self.comparison = Some(Comparison {
            id: id.clone(),
            code: None,
            decision: Some(reply),
        });
        self.verification += 1;
        let v = self.verification;
        let s = self.session;
        let show = stream::once(display).filter_map(move |result| async move {
            result.ok().map(|code| Msg::Compare(s, v, code))
        });
        Task::batch([
            Task::run(show, |msg| msg),
            Task::perform(
                matrix_service::verification::verify(
                    client,
                    id,
                    move |code| {
                        let _ = send.send(code);
                    },
                    rx,
                ),
                move |r| Msg::Verified(s, v, r),
            ),
        ])
    }
    pub(super) fn refresh_trust(&mut self) -> Task<Msg> {
        let Some(client) = self.client.clone() else {
            return Task::none();
        };
        let sid = self.session;
        if self.refreshing {
            return Task::none();
        }
        self.refreshing = true;
        Task::perform(crypto::status(client), move |s| {
            Msg::Security(sid, Arc::new(s))
        })
    }
}

impl App {
    pub(super) fn security_event(&mut self, msg: Msg) -> Task<Msg> {
        let sid = self.session;
        let g = self.generation;
        match msg {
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
            _ => {}
        }
        Task::none()
    }
}
