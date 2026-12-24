use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrackRef {
    Local(u32),
}

impl TrackRef {
    pub fn id(self) -> u32 {
        let Self::Local(id) = self;
        id
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum Repeat {
    #[default]
    Off,
    One,
    All,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub key: u32,
    pub track: TrackRef,
}

/// The playlist a queue was made from. Its songs have consecutive keys.
#[derive(Clone, Copy, Serialize, Deserialize)]
struct Source {
    playlist: u32,
    first: u32,
    count: u32,
}

/// The playlist that is playing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Type)]
pub struct PlayingList {
    pub id: u32,
    /// Where the current song was in it. `None` for a song queued by hand.
    pub place: Option<u32>,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Orders {
    canonical: Vec<Entry>,
    shuffled: Option<Vec<Entry>>,
    next_key: u32,
    /// Missing in queues saved by older versions.
    #[serde(default)]
    source: Option<Source>,
}

#[derive(Default)]
pub struct Queue {
    pub orders: Orders,
    pub cursor: usize,
    pub repeat: Repeat,
}

impl Queue {
    pub fn entries(&self) -> &[Entry] {
        self.orders
            .shuffled
            .as_deref()
            .unwrap_or(&self.orders.canonical)
    }

    pub fn current(&self) -> Option<Entry> {
        self.entries().get(self.cursor).copied()
    }

    pub fn shuffled(&self) -> bool {
        self.orders.shuffled.is_some()
    }

    /// Remembers that all songs in the queue come from this playlist.
    pub fn mark_playlist(&mut self, playlist: u32) {
        self.orders.source = self.orders.canonical.first().map(|entry| Source {
            playlist,
            first: entry.key,
            count: self.orders.canonical.len() as u32,
        });
    }

    pub fn playlist(&self) -> Option<PlayingList> {
        let source = self.orders.source?;
        Some(PlayingList {
            id: source.playlist,
            place: self
                .current()
                .and_then(|entry| entry.key.checked_sub(source.first))
                .filter(|place| *place < source.count),
        })
    }

    pub fn select(&mut self, key: u32) -> bool {
        let Some(index) = self.entries().iter().position(|e| e.key == key) else {
            return false;
        };
        self.cursor = index;
        true
    }

    pub fn replace(&mut self, tracks: Vec<TrackRef>, start: Option<usize>) {
        let shuffle = self.orders.shuffled.take().is_some();
        self.orders.canonical.clear();
        self.orders.source = None;
        self.cursor = 0;
        self.add(&tracks, false);
        if let Some(index) = start.filter(|i| *i < self.entries().len()) {
            self.cursor = index;
        }
        if shuffle {
            if start.is_none() && !self.entries().is_empty() {
                self.cursor = fastrand::usize(..self.entries().len());
            }
            self.set_shuffle(true);
        }
    }

    pub fn set_shuffle(&mut self, enabled: bool) {
        if self.shuffled() == enabled {
            return;
        }
        if enabled {
            let mut order = self.orders.canonical.clone();
            if !order.is_empty() {
                order.swap(0, self.cursor);
                fastrand::shuffle(&mut order[1..]);
            }
            self.orders.shuffled = Some(order);
            self.cursor = 0;
        } else {
            let current = self.current();
            self.orders.shuffled = None;
            if let Some(entry) = current {
                self.select(entry.key);
            }
        }
    }

    pub fn add(&mut self, tracks: &[TrackRef], next: bool) {
        let entries: Vec<Entry> = tracks
            .iter()
            .map(|&track| {
                self.orders.next_key += 1;
                Entry {
                    key: self.orders.next_key,
                    track,
                }
            })
            .collect();
        let current = self.current();
        let insert = |order: &mut Vec<Entry>| {
            let at = if next {
                current
                    .and_then(|item| order.iter().position(|e| *e == item))
                    .map(|i| i + 1)
            } else {
                None
            };
            let at = at.unwrap_or(order.len());
            order.splice(at..at, entries.iter().copied());
        };
        insert(&mut self.orders.canonical);
        if let Some(order) = &mut self.orders.shuffled {
            insert(order);
        }
    }

    pub fn move_to(&mut self, key: u32, to: usize) -> bool {
        let Some(current) = self.current() else {
            return false;
        };
        let order = self
            .orders
            .shuffled
            .as_mut()
            .unwrap_or(&mut self.orders.canonical);
        let Some(from) = order.iter().position(|e| e.key == key) else {
            return false;
        };
        if to >= order.len() || from == to {
            return false;
        }
        let item = order.remove(from);
        order.insert(to, item);
        self.select(current.key);
        true
    }

    pub fn remove(&mut self, key: u32) -> bool {
        let Some(at) = self.entries().iter().position(|e| e.key == key) else {
            return false;
        };
        self.orders.canonical.retain(|e| e.key != key);
        if let Some(order) = &mut self.orders.shuffled {
            order.remove(at);
        }
        if self.orders.canonical.is_empty() {
            self.orders.source = None;
        }
        if at < self.cursor {
            self.cursor -= 1;
        }
        if self.cursor >= self.entries().len() {
            self.cursor = if self.repeat == Repeat::All {
                0
            } else {
                self.entries().len().saturating_sub(1)
            };
        }
        true
    }

    // A bounded traversal prevents repeat-all from spinning on an offline library.
    pub fn candidates(
        &self,
        backward: bool,
        include_current: bool,
    ) -> impl Iterator<Item = usize> + use<> {
        let len = self.entries().len();
        let cursor = self.cursor;
        let wrap = self.repeat == Repeat::All;
        let first = usize::from(!include_current);
        (first..len + first).map_while(move |step| {
            if backward {
                if !wrap && step > cursor {
                    return None;
                }
                Some((cursor + len - step) % len)
            } else {
                if !wrap && cursor + step >= len {
                    return None;
                }
                Some((cursor + step) % len)
            }
        })
    }

    pub fn next(&self, automatic: bool) -> Option<usize> {
        self.candidates(false, automatic && self.repeat == Repeat::One)
            .next()
    }

    pub fn previous(&self, position_ms: u32) -> Option<usize> {
        self.candidates(true, position_ms >= 3000)
            .next()
            .or_else(|| self.current().map(|_| self.cursor))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use TrackRef::Local;

    #[test]
    fn duplicate_selection_survives_shuffle_and_edits() {
        let mut q = Queue::default();
        q.replace(vec![Local(4), Local(8), Local(4)], None);
        q.cursor = 2;
        let selected = q.current().unwrap();
        let original = q.entries().to_vec();
        q.set_shuffle(true);
        q.move_to(selected.key, 1);
        q.add(&[Local(10), Local(11)], true);
        assert_eq!(q.current(), Some(selected));
        assert_eq!(q.entries()[2].track, Local(10));
        assert_eq!(q.entries()[3].track, Local(11));
        q.set_shuffle(false);
        assert_eq!(&q.entries()[..3], &original);
        assert_eq!(q.cursor, 2);
        q.remove(selected.key);
        assert_eq!(q.current().unwrap().track, Local(10));
        q.remove(original[0].key);
        assert_eq!(q.cursor, 1);
    }

    #[test]
    fn a_queue_remembers_its_playlist() {
        let list = |id, place| Some(PlayingList { id, place });
        let mut q = Queue::default();
        q.replace(vec![Local(9)], None);
        assert_eq!(q.playlist(), None);
        // The same song twice, and the second one plays.
        q.replace(vec![Local(4), Local(8), Local(4)], Some(2));
        q.mark_playlist(7);
        assert_eq!(q.playlist(), list(7, Some(2)));
        q.set_shuffle(true);
        assert_eq!(q.playlist(), list(7, Some(2)));
        // Songs queued by hand play in between.
        q.add(&[Local(5)], true);
        q.cursor = 1;
        assert_eq!(q.playlist(), list(7, None));
        // It survives a restart, and older queues can still be read.
        let saved = serde_json::to_string(&q.orders).unwrap();
        q.orders = serde_json::from_str(&saved).unwrap();
        assert_eq!(q.playlist(), list(7, None));
        let old = r#"{"canonical":[{"key":3,"track":{"Local":4}}],"shuffled":null,"next_key":3}"#;
        let old = Queue {
            orders: serde_json::from_str(old).unwrap(),
            ..Default::default()
        };
        assert_eq!((old.current().unwrap().key, old.playlist()), (3, None));
        // Emptied or replaced, it is something else.
        for entry in q.entries().to_vec() {
            q.remove(entry.key);
        }
        q.add(&[Local(4)], false);
        assert_eq!(q.playlist(), None);
        q.mark_playlist(7);
        q.replace(vec![Local(4)], None);
        assert_eq!(q.playlist(), None);
    }

    #[test]
    fn repeat_navigation_and_missing_queue_are_bounded() {
        let mut q = Queue::default();
        q.replace(vec![Local(1), Local(2)], None);
        assert_eq!(q.previous(0), Some(0));
        q.repeat = Repeat::One;
        assert_eq!(q.next(true), Some(0));
        assert_eq!(q.next(false), Some(1));
        q.cursor = 1;
        q.repeat = Repeat::Off;
        assert_eq!(q.next(true), None);
        assert_eq!(q.previous(3000), Some(1));
        assert_eq!(q.previous(2999), Some(0));
        q.repeat = Repeat::All;
        assert_eq!(q.next(true), Some(0));
        assert_eq!(q.candidates(false, false).collect::<Vec<_>>(), [0, 1]);
        q.cursor = 0;
        assert_eq!(q.previous(0), Some(1));
        q.replace(vec![], None);
        assert_eq!(q.next(true), None);
    }
}
