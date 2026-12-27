use super::*;
use iced::widget::text_editor;
use std::{cell::OnceCell, collections::HashMap};

#[derive(Default)]
pub struct History {
    pub visible: HashMap<ItemId, Display>,
    pub index: HashMap<String, usize>,
    pub hover: Option<ItemId>,
    pub away: bool,
    pub new: usize,
}
pub struct Display {
    pub content: OnceCell<text_editor::Content>,
    pub body: String,
    pub klipy: Option<gifs::klipy::Link>,
    pub date: String,
    pub time: String,
    pub full: String,
    timestamp: u64,
}
impl Display {
    fn new(line: &Line, zone: &jiff::tz::TimeZone) -> Self {
        let time = jiff::Timestamp::from_millisecond(line.time as i64)
            .ok()
            .map(|t| t.to_zoned_datetime(zone.clone()));
        let format = |fmt: &str| {
            time.as_ref()
                .map(|t| t.strftime(fmt).to_string())
                .unwrap_or_else(|| "Unknown time".into())
        };
        Self {
            content: OnceCell::new(),
            body: line.body.clone(),
            klipy: gifs::klipy::Link::parse(&line.body),
            timestamp: line.time,
            date: format("%A, %B %-d, %Y"),
            time: format("%H:%M"),
            full: format("%A, %B %-d, %Y · %H:%M:%S %Z"),
        }
    }
}
impl App {
    pub(super) fn update_lines(&mut self, lines: Vec<Line>) -> Task<Msg> {
        let was_empty = self.lines.is_empty();
        let pinned = self.history.away || self.back > 0;
        if pinned
            && let Some(old) = self.lines.last()
            && let Some(i) = lines.iter().rposition(|l| l.id == old.id)
        {
            let appended = lines.len() - 1 - i;
            self.history.new += appended;
            self.back = (self.back + appended).min(lines.len().saturating_sub(1));
        }
        self.history.index = lines
            .iter()
            .enumerate()
            .filter_map(|(i, line)| match &line.id {
                ItemId::EventId(id) => Some((id.to_string(), i)),
                _ => None,
            })
            .collect();
        self.lines = lines;
        self.prepare_page();
        if was_empty || !pinned {
            bottom()
        } else {
            Task::none()
        }
    }
    pub(super) fn range(&self) -> std::ops::Range<usize> {
        let end = self.lines.len().saturating_sub(self.back);
        end.saturating_sub(60)..end
    }
    pub(super) fn prepare_page(&mut self) {
        let mut old = std::mem::take(&mut self.history.visible);
        self.history.visible.reserve(self.range().len());
        for line in &self.lines[self.range()] {
            let display = old
                .remove(&line.id)
                .filter(|d| d.body == line.body && d.timestamp == line.time)
                .unwrap_or_else(|| {
                    Display::new(line, self.zone.as_ref().unwrap_or(&jiff::tz::TimeZone::UTC))
                });
            self.history.visible.insert(line.id.clone(), display);
        }
    }
}
pub fn grouped(a: &Line, b: &Line, same_day: bool) -> bool {
    same_day
        && a.sender == b.sender
        && !b.unread_start
        && b.reply.is_none()
        && !b.locked
        && !a.locked
        && b.time.checked_sub(a.time).is_some_and(|ms| ms < 300_000)
}

#[cfg(test)]
mod tests {
    use super::*;
    pub(crate) fn sample(n: u64) -> Line {
        Line {
            id: ItemId::EventId(matrix_sdk::ruma::EventId::parse(format!("$m{n}")).unwrap()),
            sender: "@a:example.org".into(),
            name: "A".into(),
            avatar: None,
            unread_start: false,
            can_reply: true,
            removed: false,
            locked: false,
            body: "hello".into(),
            own: false,
            time: n,
            delivery: chat::Delivery::Sent,
            receipts: 0,
            warning: None,
            session_id: None,
            decrypted: false,
            edited: false,
            editable: false,
            reply: None,
            reactions: vec![],
            media: None,
        }
    }
    #[test]
    fn external_gif_is_click_to_play_and_stops_on_edit() {
        let mut app = App::default();
        app.prefs.no_images = true;
        let mut line = sample(1000);
        line.body = "https://static.klipy.com/ii/test.gif?token=example".to_owned();
        let id = line.id.clone();
        drop(app.update_lines(vec![line.clone()]));
        drop(app.previews());
        assert!(app.images.active.is_none());
        drop(app.transfer(transfer::Event::External(id.clone())));
        drop(app.previews());
        assert_eq!(app.images.active.as_ref().unwrap().id, id);
        line.body = "edited message".into();
        drop(app.update_lines(vec![line]));
        drop(app.previews());
        assert!(app.images.active.is_none());
    }

    #[test]
    fn external_gif_embeds_automatically_and_clears_on_edit() {
        let mut app = App::default();
        let mut line = sample(1000);
        line.body = "https://static.klipy.com/ii/test.gif?token=example".to_owned();
        let id = line.id.clone();
        drop(app.update_lines(vec![line.clone()]));
        drop(app.previews());
        assert!(app.images.previews.contains_key(&id));
        line.body = "edited message".into();
        drop(app.update_lines(vec![line]));
        drop(app.previews());
        assert!(!app.images.previews.contains_key(&id));
    }

    #[test]
    fn group_boundaries() {
        let a = sample(0);
        let mut b = sample(299999);
        assert!(grouped(&a, &b, true));
        assert!(!grouped(&a, &b, false));
        b.unread_start = true;
        assert!(!grouped(&a, &b, true));
        assert!(!grouped(&a, &sample(300000), true));
    }
    #[test]
    fn preserve_window_on_arrival_and_jump() {
        let mut app = App::default();
        let _ = app.update_lines((0..80).map(sample).collect());
        let _ = app.update(Msg::AtLatest(false));
        let _ = app.update_lines((0..83).map(sample).collect());
        assert_eq!(app.range(), 20..80);
        assert_eq!(app.history.new, 3);
        assert_eq!(app.history.visible.len(), 60);
        assert!(
            app.history
                .visible
                .values()
                .all(|d| d.content.get().is_none())
        );
        let _ = app.update(Msg::Jump(sample(4).id));
        assert_eq!(app.range(), 0..5);
        let _ = app.update(Msg::Latest);
        assert_eq!(app.range(), 23..83);
    }

    #[test]
    fn navigation_and_zoom_keep_the_active_conversation_reachable() {
        let mut app = App {
            width: 800.,
            selected: "room".into(),
            ..Default::default()
        };
        let _ = app.update_lines((0..80).map(sample).collect());
        let _ = app.update(Msg::Step(-1));
        assert_eq!(app.picked, Some(sample(79).id));
        let _ = app.update(Msg::Step(-1));
        assert_eq!(app.picked, Some(sample(78).id));
        let _ = app.update(Msg::Context);
        assert!(matches!(app.menu, Some(Menu::Message)));
        let _ = app.update(Msg::Step(-1));
        assert_eq!(app.picked, Some(sample(78).id));
        let _ = app.update(Msg::Back);
        assert!(app.menu.is_none());
        let _ = app.update(Msg::Step(1));
        assert_eq!(app.picked, Some(sample(79).id));
        let _ = app.update(Msg::Preferences(preferences::Preferences {
            zoom: 2,
            ..Default::default()
        }));
        assert!(app.narrow() && app.hidden);
        let _ = app.update(Msg::Resize(Size::new(1100., 700.)));
        assert!(!app.narrow() && !app.hidden);
    }
}
