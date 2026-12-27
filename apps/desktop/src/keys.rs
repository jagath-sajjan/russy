use super::*;
use iced::keyboard::{Event, Key, key::Named};
pub fn shortcut(event: Event) -> Option<Msg> {
    let Event::KeyPressed { key, modifiers, .. } = event else {
        return None;
    };
    match key.as_ref() {
        Key::Named(Named::ContextMenu) => Some(Msg::Context),
        Key::Named(Named::F10) if modifiers.shift() => Some(Msg::Context),
        Key::Named(Named::Tab) => Some(Msg::Tab(modifiers.shift())),
        Key::Named(Named::Escape) => Some(Msg::Back),
        Key::Character("e") if modifiers.command() => Some(Msg::Menu(Menu::Emoji(None))),
        Key::Character("g") if modifiers.command() => Some(Msg::Menu(Menu::Gifs)),
        Key::Character("k") if modifiers.command() => Some(Msg::Quick),
        Key::Character("f") if modifiers.command() => Some(Msg::Find),
        Key::Character(",") if modifiers.command() => Some(Msg::OpenSettings),
        Key::Named(Named::ArrowUp) if modifiers.alt() => Some(Msg::Step(-1)),
        Key::Named(Named::ArrowDown) if modifiers.alt() => Some(Msg::Step(1)),
        Key::Named(Named::End) if modifiers.command() => Some(Msg::Latest),
        _ => None,
    }
}
impl App {
    pub(super) fn step(&mut self, delta: isize) -> Task<Msg> {
        if self.lines.is_empty() {
            return Task::none();
        }
        if self.narrow() {
            self.hidden = true;
        }
        if self.width < design::WIDE {
            self.people = false;
        }
        let last = self.lines.len() - 1;
        let idx = self
            .picked
            .as_ref()
            .and_then(|id| self.lines.iter().position(|l| l.id == *id))
            .map_or(last, |i| i.saturating_add_signed(delta).min(last));
        self.update(Msg::Jump(self.lines[idx].id.clone()))
    }
}
