use super::*;
use iced::widget::text_editor::{self, Content};

#[derive(Clone, Copy)]
pub enum Intent {
    Reply,
    Edit,
    Copy,
    Link,
    React,
    Menu,
    Remove,
    Retry,
    Save,
}
#[derive(Default)]
pub struct Draft {
    pub content: Content,
    pub reply: Option<ItemId>,
    pub edit: Option<ItemId>,
    pub sending: bool,
    previous: Option<Content>,
    pub suggestions: Option<emoji::Suggestions>,
}
impl Draft {
    fn cancel(&mut self) {
        self.suggestions = None;
        self.reply = None;
        self.edit = None;
        if let Some(unsent) = self.previous.take() {
            self.content = unsent;
        }
    }
    fn finish(&mut self) {
        self.suggestions = None;
        if self.edit.is_some() {
            self.cancel();
        } else {
            self.content = Content::new();
            self.reply = None;
        }
    }
    fn edit(&mut self, id: ItemId, body: &str) {
        self.cancel();
        self.previous = Some(std::mem::replace(
            &mut self.content,
            Content::with_text(body),
        ));
        self.content
            .perform(text_editor::Action::Move(text_editor::Motion::DocumentEnd));
        self.edit = Some(id);
    }
    pub fn ready(&self) -> bool {
        !self.sending
            && !self.content.is_empty()
            && self.content.lines().any(|l| !l.text.trim().is_empty())
    }
}
impl App {
    pub(super) fn stash(&mut self) {
        let draft = std::mem::take(&mut self.draft);
        if !self.selected.is_empty()
            && (!draft.content.is_empty()
                || draft.reply.is_some()
                || draft.edit.is_some()
                || draft.sending)
        {
            self.drafts.insert(self.selected.clone(), draft);
        }
        self.last_notice = None;
    }
    pub(super) fn compose(&mut self, msg: Msg) -> Task<Msg> {
        let sid = self.session;
        let g = self.generation;
        match msg {
            Msg::Cancel if !self.draft.sending => self.draft.cancel(),
            Msg::For(id, intent) => {
                self.menu = None;
                let Some(line) = self.lines.iter().find(|l| l.id == id) else {
                    return Task::none();
                };
                match intent {
                    Intent::Menu => {
                        self.picked = Some(id);
                        self.menu = Some(Menu::Message);
                    }
                    Intent::Remove => self.menu = Some(Menu::Remove(id)),
                    Intent::Copy => {
                        self.notice = "Message copied";
                        return iced::clipboard::write(line.body.clone());
                    }
                    Intent::Link => {
                        if let (Some(c), ItemId::EventId(event)) = (self.current(), id) {
                            let url = c.room.room_id().matrix_to_event_uri(event).to_string();
                            self.notice = "Link copied";
                            return iced::clipboard::write(url);
                        }
                    }
                    Intent::React => return self.open_emoji(Some(id)),
                    Intent::Reply if !self.draft.sending && line.can_reply && self.rights.send => {
                        self.draft.cancel();
                        self.draft.reply = Some(id);
                        self.picked = None;
                        return operation::focus("composer");
                    }
                    Intent::Edit if !self.draft.sending && line.editable && self.rights.send => {
                        self.draft.edit(id, &line.body);
                        self.picked = None;
                        return operation::focus("composer");
                    }
                    Intent::Save => {
                        self.picked = Some(id);
                        return self.update(Msg::Save);
                    }
                    Intent::Retry => {
                        if let Some(t) = self.timeline.clone() {
                            return Task::perform(chat::retry(t, id), move |r| Msg::Done(g, r));
                        }
                    }
                    _ => {}
                }
            }
            Msg::Insert(key) => {
                self.menu = None;
                return Task::batch([
                    operation::focus("composer"),
                    self.compose(Msg::Draft(text_editor::Action::Edit(
                        text_editor::Edit::Paste(Arc::new(key)),
                    ))),
                ]);
            }
            Msg::Draft(a) if !self.draft.sending && self.rights.send => {
                let changed = a.is_edit();
                let typing = matches!(
                    a,
                    text_editor::Action::Edit(
                        text_editor::Edit::Insert(_) | text_editor::Edit::Backspace
                    )
                );
                self.draft.content.perform(a);
                self.suggest(typing);
                if !changed || self.prefs.no_typing {
                    return Task::none();
                }
                let active = !self.draft.content.is_empty();
                if let Some(t) = self.timeline.clone()
                    && (!active || self.last_notice.is_none_or(|i| i.elapsed().as_secs() >= 4))
                {
                    self.last_notice = active.then(Instant::now);
                    return Task::perform(
                        async move {
                            let _ = t.room().typing_notice(active).await;
                        },
                        |_| Msg::TypingSent,
                    );
                }
            }
            Msg::Send if self.draft.ready() && self.rights.send && self.menu.is_none() => {
                if let Some(t) = self.timeline.clone() {
                    self.draft.sending = true;
                    self.notice = "";
                    let body = self.draft.content.text();
                    let edit = self.draft.edit.clone();
                    let reply = self.draft.reply.clone();
                    let room = self.selected.clone();
                    let typing = t.room().clone();
                    let send = Task::perform(
                        async move {
                            if let Some(id) = edit {
                                chat::act(t, Action::Edit(id, body)).await
                            } else if let Some(id) = reply {
                                chat::act(t, Action::Reply(id, body)).await
                            } else {
                                chat::send(t, body).await
                            }
                        },
                        move |r| Msg::Sent(sid, room.clone(), r),
                    );
                    if self.prefs.no_typing {
                        return send;
                    }
                    return Task::batch([
                        send,
                        Task::perform(
                            async move {
                                let _ = typing.typing_notice(false).await;
                            },
                            |_| Msg::TypingSent,
                        ),
                    ]);
                }
            }
            Msg::Sent(s, room, result) if s == sid => {
                let active = self.selected == room;
                let draft = if active {
                    &mut self.draft
                } else if let Some(d) = self.drafts.get_mut(&room) {
                    d
                } else {
                    return Task::none();
                };
                draft.sending = false;
                if let Err(e) = result {
                    self.notice = e;
                } else {
                    draft.finish();
                    if active {
                        self.picked = None;
                        self.last_notice = None;
                        return Task::batch([
                            operation::focus("composer"),
                            self.update(Msg::Latest),
                        ]);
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
    #[test]
    fn drafts_survive_navigation_and_edits() {
        let mut app = App {
            selected: "a".into(),
            ..Default::default()
        };
        app.draft.content = Content::with_text("draft\ntext");
        let id = ItemId::EventId(matrix_sdk::ruma::EventId::parse("$original").unwrap());
        app.draft.edit(id, "original");
        app.clear_room();
        let _ = app.update(Msg::Select("a".into()));
        assert_eq!(app.draft.content.text(), "original");
        let _ = app.update(Msg::Cancel);
        assert_eq!(app.draft.content.text(), "draft\ntext");
    }

    #[test]
    fn sending_finishes_in_its_original_room_and_session() {
        let mut app = App {
            selected: "first".into(),
            ..Default::default()
        };
        app.draft.content = Content::with_text("draft before edit");
        let event = ItemId::EventId(matrix_sdk::ruma::EventId::parse("$edit").unwrap());
        app.draft.edit(event, "edited");
        app.draft.sending = true;
        let _ = app.update(Msg::Back);
        assert!(app.draft.edit.is_some());
        let _ = app.update(Msg::Select("second".into()));
        app.draft.content = Content::with_text("other room");
        let _ = app.update(Msg::Sent(0, "first".into(), Ok(())));
        assert_eq!(app.draft.content.text(), "other room");
        let _ = app.update(Msg::Select("first".into()));
        assert_eq!(app.draft.content.text(), "draft before edit");
        assert!(!app.draft.sending && app.draft.edit.is_none());
        app.reset();
        let _ = app.update(Msg::Select("first".into()));
        app.draft.content = Content::with_text("new session");
        let _ = app.update(Msg::Sent(0, "first".into(), Ok(())));
        assert_eq!(app.draft.content.text(), "new session");
    }
}
