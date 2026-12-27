//! Room IDs, badges and group order only change on filter, section or sync.
//! Retain indices instead of rebuilding the groups on every composer edit.
use super::*;
use std::{
    collections::{HashMap, HashSet},
    ops::Range,
};

#[derive(Default, Clone, Copy)]
pub struct Counts {
    pub unread: u64,
    pub mentions: u64,
}

impl Counts {
    fn add(&mut self, channel: &Channel) {
        self.unread = self.unread.saturating_add(channel.unread);
        self.mentions = self.mentions.saturating_add(channel.mentions);
    }
}

#[derive(Clone, Copy)]
pub enum Row {
    Heading(&'static str),
    Room(usize),
}

#[derive(Default, Clone, Copy, PartialEq)]
pub struct Window {
    top: usize,
    rows: usize,
}

impl Window {
    // Retain nearby rows for fast wheel updates and keyboard traversal.
    const BUFFER: usize = 10;
    pub const THRESHOLD: usize = 80;

    pub fn at(offset: f32, height: f32) -> Self {
        Self {
            top: (offset / design::ROW_STEP) as usize,
            rows: (height / design::ROW_STEP).ceil() as usize,
        }
    }
    pub fn range(self, total: usize) -> Range<usize> {
        if total <= Self::THRESHOLD {
            return 0..total;
        }
        let rows = if self.rows == 0 {
            Self::THRESHOLD
        } else {
            self.rows
        };
        let top = self.top.min(total.saturating_sub(rows));
        let start = top.saturating_sub(Self::BUFFER);
        let end = total.min(top.saturating_add(rows).saturating_add(Self::BUFFER));
        start..end
    }
}

#[derive(Default)]
pub struct Index {
    by_id: HashMap<String, usize>,
    pub home: Counts,
    pub direct: Counts,
    pub spaces: Vec<(usize, Counts)>,
    pub rows: Vec<Row>,
    pub window: Window,
}

impl App {
    /// Replace only affected rows and re-sort only when the ordering can change.
    /// Returns whether the list and the active room respectively need a refresh.
    pub(super) fn apply_rooms(&mut self, updates: sync::RoomUpdates) -> (bool, bool) {
        match updates {
            sync::RoomUpdates::All(rooms) => {
                self.rooms = rooms;
                self.index_rooms();
                (true, true)
            }
            sync::RoomUpdates::Delta { changed, removed } => {
                let selected_changed = changed.iter().any(|c| c.id == self.selected);
                let mut reorder = false;
                let mut refresh = false;
                for c in changed {
                    if let Some(&i) = self.navigation.by_id.get(&c.id) {
                        let old = &self.rooms[i];
                        reorder |= old.name != c.name;
                        refresh |= old.unread != c.unread
                            || old.mentions != c.mentions
                            || old.direct != c.direct
                            || old.space != c.space
                            || old.invited != c.invited
                            || old.avatar != c.avatar
                            || old.children != c.children;
                        self.rooms[i] = c;
                    } else {
                        self.rooms.push(c);
                        reorder = true;
                    }
                }
                if !removed.is_empty() {
                    let removed: HashSet<_> = removed.into_iter().collect();
                    self.rooms.retain(|c| !removed.contains(&c.id));
                    refresh = true;
                }
                if reorder {
                    self.rooms.sort_by_cached_key(|c| c.name.to_lowercase());
                }
                if reorder || refresh {
                    self.index_rooms();
                }
                (reorder || refresh, selected_changed)
            }
        }
    }

    pub(super) fn index_rooms(&mut self) {
        let index = &mut self.navigation;
        index.by_id.clear();
        index.spaces.clear();
        index.home = Counts::default();
        index.direct = Counts::default();
        for (i, room) in self.rooms.iter().enumerate() {
            index.by_id.insert(room.id.clone(), i);
            if !room.space {
                index.home.add(room);
                if room.direct {
                    index.direct.add(room);
                }
            }
        }
        for (i, room) in self
            .rooms
            .iter()
            .enumerate()
            .filter(|(_, r)| r.space && !r.invited)
        {
            let mut counts = Counts::default();
            for child in &room.children {
                if let Some(&child) = index.by_id.get(child)
                    && !self.rooms[child].space
                {
                    counts.add(&self.rooms[child]);
                }
            }
            index.spaces.push((i, counts));
        }
        if let Section::Space(id) = &self.section
            && !self
                .room_by_id(id)
                .is_some_and(|room| room.space && !room.invited)
        {
            self.section = Section::Home;
            self.navigation.window = Window::default();
        }
        self.regroup();
    }

    pub(super) fn first_room(&self) -> Option<&Channel> {
        self.navigation.rows.iter().find_map(|row| match row {
            Row::Room(i) => self.rooms.get(*i),
            Row::Heading(_) => None,
        })
    }

    pub(super) fn room_by_id(&self, id: &str) -> Option<&Channel> {
        self.navigation
            .by_id
            .get(id)
            .and_then(|&i| self.rooms.get(i))
    }

    pub(super) fn parent(&self) -> Option<&Channel> {
        if let Section::Space(id) = &self.section {
            self.room_by_id(id)
        } else {
            None
        }
    }

    fn regroup(&mut self) {
        let children = self
            .parent()
            .map(|r| r.children.iter().collect::<HashSet<_>>());
        let filter = self.filter.trim().to_lowercase();
        let mut groups: [Vec<Row>; 4] = Default::default();
        for (i, room) in self.rooms.iter().enumerate() {
            let included = match &self.section {
                Section::Space(id) => {
                    room.id != *id && children.as_ref().is_some_and(|ids| ids.contains(&room.id))
                }
                Section::Direct => room.direct && !room.space,
                Section::Home => !room.space || room.invited,
            };
            if !included || (!filter.is_empty() && !room.name.to_lowercase().contains(&filter)) {
                continue;
            }
            let group = if room.invited {
                0
            } else if room.space {
                1
            } else if room.direct {
                3
            } else {
                2
            };
            groups[group].push(Row::Room(i));
        }
        let rows = &mut self.navigation.rows;
        rows.clear();
        for (title, group) in ["Invitations", "Spaces", "Channels", "Direct messages"]
            .into_iter()
            .zip(groups)
        {
            if !group.is_empty() {
                rows.push(Row::Heading(title));
                rows.extend(group);
            }
        }
    }

    pub(super) fn filter_rooms(&mut self) -> Task<Msg> {
        self.regroup();
        self.navigation.window = Window::default();
        Task::batch([
            operation::snap_to("rooms", operation::RelativeOffset::START),
            self.load_faces(),
        ])
    }

    pub(super) fn visible_rooms(&self) -> impl Iterator<Item = &Channel> {
        let rows = &self.navigation.rows;
        rows[self.navigation.window.range(rows.len())]
            .iter()
            .filter_map(|row| match row {
                Row::Room(i) => self.rooms.get(*i),
                Row::Heading(_) => None,
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_window_follows_scroll_and_shrinking_lists() {
        assert_eq!(Window::default().range(5), 0..5);
        let w = Window::at(900. * design::ROW_STEP, 20. * design::ROW_STEP);
        assert_eq!(w.range(1500), 890..930);
        assert_eq!(w.range(500), 470..500);
        assert_eq!(w.range(0), 0..0);
        for n in 0..=1500 {
            let visible = Window::at(n as f32 * design::ROW_STEP, 760.).range(1500);
            assert!(visible.contains(&n.min(1499)) && visible.len() <= 40);
        }
    }
}
