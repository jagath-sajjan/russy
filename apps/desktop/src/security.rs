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
