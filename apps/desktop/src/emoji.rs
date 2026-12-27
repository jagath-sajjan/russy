//! Picker state shared by message composition and Matrix reactions.
mod catalog;
pub use catalog::{Glyph, TONES, toned};

use super::*;
use emojis::Group;
use iced::widget::text_editor::{Action as EditorAction, Content, Edit};

pub const COLUMNS: usize = 9;
pub const PAGE: usize = COLUMNS * 5;
const RECENT: usize = COLUMNS * 2;
const SUGGESTIONS: usize = 5;

#[derive(Clone)]
pub enum Event {
    Search(String),
    Category(Option<Group>),
    Page(isize),
    ShowTones,
    Tone(u8),
    Choose(Glyph),
    Cycle(isize),
    Complete(usize),
    HideSuggestions,
}

#[derive(Default)]
pub struct Picker {
    pub group: Option<Group>,
    pub query: String,
    pub tones: bool,
    pub page: usize,
    pub items: Vec<Glyph>,
    recent: Vec<Glyph>,
}
impl Picker {
    fn show(&mut self, group: Option<Group>) {
        self.query.clear();
        self.group = group;
        self.tones = false;
        self.page = 0;
        self.items.clear();
        if let Some(group) = group {
            self.items.extend(group.emojis().filter(catalog::available));
        } else {
            self.items.extend_from_slice(&self.recent);
            self.items.extend(
                catalog::QUICK
                    .split_whitespace()
                    .filter_map(emojis::get)
                    .filter(|g| !self.recent.contains(g)),
            );
            self.items.truncate(PAGE);
        }
    }
    fn remember(&mut self, glyph: Glyph) {
        let base = toned(glyph, 0);
        self.recent.retain(|g| *g != base);
        self.recent.insert(0, base);
        self.recent.truncate(RECENT);
    }
    pub fn pages(&self) -> usize {
        self.items.len().div_ceil(PAGE).max(1)
    }
    pub fn visible(&self) -> &[Glyph] {
        let start = self.page * PAGE;
        &self.items[start..self.items.len().min(start + PAGE)]
    }
    pub fn has_recent(&self) -> bool {
        !self.recent.is_empty()
    }
}

pub struct Suggestions {
    pub choices: Vec<Glyph>,
    pub active: usize,
    token: String,
}

fn at_cursor(content: &Content) -> Option<String> {
    let cursor = content.cursor();
    if cursor.selection.is_some() {
        return None;
    }
    let pos = cursor.position;
    let line = content.line(pos.line)?;
    catalog::token(&line.text, pos.column).map(str::to_owned)
}

fn replace(content: &mut Content, code: &str, glyph: Glyph) {
    let mut cursor = content.cursor();
    let mut start = cursor.position;
    start.column -= 1 + code.len();
    cursor.selection = Some(start);
    content.move_to(cursor);
    content.perform(EditorAction::Edit(Edit::Paste(Arc::new(
        glyph.as_str().into(),
    ))));
}

impl App {
    pub(super) fn open_emoji(&mut self, target: Option<ItemId>) -> Task<Msg> {
        if self.panel != Panel::Chat
            || self.selected.is_empty()
            || target
                .as_ref()
                .map_or(self.draft.sending || !self.rights.send, |id| {
                    !self.can_react(id, false)
                })
        {
            return Task::none();
        }
        self.draft.suggestions = None;
        self.menu = Some(Menu::Emoji(target));
        self.emoji.show(None);
        operation::focus("emoji-search")
    }

    pub(super) fn can_react(&self, id: &ItemId, removing: bool) -> bool {
        let allowed = if removing {
            self.rights.own
        } else {
            self.rights.react
        };
        allowed
            && matches!(id, ItemId::EventId(_))
            && self
                .lines
                .iter()
                .any(|l| &l.id == id && !l.removed && !l.locked)
    }

    /// Only refresh while typing a potential shortcode. Paste and navigation
    /// must leave literal text intact.
    pub(super) fn suggest(&mut self, typing: bool) {
        self.draft.suggestions = None;
        if !typing {
            return;
        }
        let Some(token) = at_cursor(&self.draft.content) else {
            return;
        };
        if let Some(code) = token.strip_suffix(':') {
            if let Some(glyph) = emojis::get_by_shortcode(code) {
                self.emoji.remember(glyph);
                replace(
                    &mut self.draft.content,
                    &token,
                    toned(glyph, self.prefs.tone),
                );
            }
            return;
        }
        let mut choices = catalog::search(&token);
        choices.truncate(SUGGESTIONS);
        if !choices.is_empty() {
            self.draft.suggestions = Some(Suggestions {
                token,
                choices,
                active: 0,
            });
        }
    }

    pub(super) fn emoji_event(&mut self, event: Event) -> Task<Msg> {
        let Some(Menu::Emoji(target)) = self.menu.as_ref() else {
            if self.menu.is_none() && !self.draft.sending && self.rights.send {
                return self.completion(event);
            }
            return Task::none();
        };
        let picker = &mut self.emoji;
        match event {
            Event::Search(query) => {
                if query.trim().is_empty() {
                    picker.show(picker.group);
                } else {
                    picker.page = 0;
                    picker.tones = false;
                    picker.query = query.chars().take(80).collect();
                    picker.items = catalog::search(&picker.query);
                }
            }
            Event::Category(group) => {
                picker.show(group);
                return operation::focus("emoji-search");
            }
            Event::Page(delta) => {
                picker.page = picker
                    .page
                    .saturating_add_signed(delta)
                    .min(picker.pages() - 1)
            }
            Event::ShowTones => picker.tones = !picker.tones,
            Event::Tone(tone) if usize::from(tone) < TONES.len() => {
                self.prefs.tone = tone;
                picker.tones = false;
                return operation::focus("emoji-search");
            }
            Event::Choose(glyph) => {
                let glyph = if emojis::get(&picker.query) == Some(glyph) {
                    glyph
                } else {
                    toned(glyph, self.prefs.tone)
                };
                picker.remember(glyph);
                let key = glyph.as_str().to_owned();
                return match target {
                    None => self.compose(Msg::Insert(key)),
                    Some(id) => self.update(Msg::Act(Action::React(id.clone(), key))),
                };
            }
            _ => {}
        }
        Task::none()
    }

    fn completion(&mut self, event: Event) -> Task<Msg> {
        let Some(s) = &mut self.draft.suggestions else {
            return Task::none();
        };
        match event {
            Event::Cycle(by) => {
                s.active = (s.active as isize + by).rem_euclid(s.choices.len() as isize) as usize;
            }
            Event::HideSuggestions => self.draft.suggestions = None,
            Event::Complete(index) => {
                if let Some(&glyph) = s.choices.get(index)
                    && at_cursor(&self.draft.content).as_ref() == Some(&s.token)
                {
                    self.emoji.remember(glyph);
                    replace(
                        &mut self.draft.content,
                        &s.token,
                        toned(glyph, self.prefs.tone),
                    );
                }
                self.draft.suggestions = None;
                return operation::focus("composer");
            }
            _ => {}
        }
        Task::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn typing(text: &str) -> App {
        let mut app = App::default();
        app.rights.send = true;
        app.prefs.no_typing = true;
        app.prefs.tone = 3;
        for c in text.chars() {
            let _ = app.update(Msg::Draft(EditorAction::Edit(Edit::Insert(c))));
        }
        app
    }
    #[test]
    fn shortcode_completion_preserves_unicode_and_pasted_text() {
        let mut app = typing("👋 :thumbsup:");
        assert_eq!(app.draft.content.text(), "👋 👍🏽");
        assert!(app.emoji.has_recent());
        let _ = app.update(Msg::Insert(" :joy:".into()));
        assert_eq!(app.draft.content.text(), "👋 👍🏽 :joy:");
        let mut app = typing("hi :smile");
        let _ = app.update(Msg::Emoji(Event::Complete(0)));
        assert_eq!(app.draft.content.text(), "hi 😄");
        assert!(app.draft.suggestions.is_none());
    }
    #[test]
    fn recent_choices_and_paging_are_bounded() {
        let mut picker = Picker::default();
        for glyph in emojis::iter().take(300) {
            picker.remember(glyph);
        }
        assert_eq!(picker.recent.len(), RECENT);
        let first = picker.recent[0];
        picker.remember(first);
        picker.show(None);
        assert_eq!(picker.items[0], first);
        assert_eq!(picker.items.iter().filter(|g| **g == first).count(), 1);
        for group in Group::iter() {
            picker.show(Some(group));
            let mut seen = vec![];
            for n in 0..picker.pages() {
                picker.page = n;
                assert!(picker.visible().len() <= PAGE);
                seen.extend_from_slice(picker.visible());
            }
            assert!(
                seen.into_iter()
                    .eq(group.emojis().filter(catalog::available))
            );
        }
    }
}
