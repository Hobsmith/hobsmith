//! A note that reaches an agent while it works (PI-SMT-108). Some agents read messages all the time: one that is written to a running
//! session is taken up at its next step. The note stands in the item's text in any case (PI-SMT-105); this only makes it arrive sooner.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};

#[derive(Default)]
struct Box_ {
    /// Notes that were not handed to the session yet.
    waiting: Vec<String>,
    /// The item's text with the notes in it, as it was when the last one was given.
    whole: Option<String>,
}

/// The items whose author has a session that takes messages now.
static OPEN: Mutex<BTreeMap<String, Box_>> = Mutex::new(BTreeMap::new());
/// The text that the author of an item knew when its session ended.
static KNOWN: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Tell the author of an item something now. False when it has no session that takes messages.
pub fn tell(item: &str, note: &str, whole: &str) -> bool {
    let mut open = lock(&OPEN);
    let Some(b) = open.get_mut(item) else { return false };
    b.waiting.push(note.to_string());
    b.whole = Some(whole.to_string());
    true
}

/// Whether the author who worked on the item last had every note in this text.
pub fn knew(item: &str, whole: &str) -> bool {
    lock(&KNOWN).remove(item).is_some_and(|w| w == whole)
}

/// A session that takes messages, for as long as it is held.
pub struct Session(String);

impl Session {
    pub fn open(item: &str) -> Session {
        lock(&KNOWN).remove(item);
        lock(&OPEN).insert(item.to_string(), Box_::default());
        Session(item.to_string())
    }

    /// The notes to hand on now.
    pub fn notes(&self) -> Vec<String> {
        lock(&OPEN).get_mut(&self.0).map(|b| std::mem::take(&mut b.waiting)).unwrap_or_default()
    }

    /// End it, unless a note came in at this moment. `all` says whether the agent took up every note it was handed.
    pub fn close(&self, all: bool) -> bool {
        let mut open = lock(&OPEN);
        let Some(b) = open.get(&self.0) else { return true };
        if !b.waiting.is_empty() {
            return false;
        }
        if let Some(b) = open.remove(&self.0)
            && let Some(w) = b.whole.filter(|_| all)
        {
            lock(&KNOWN).insert(self.0.clone(), w);
        }
        true
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        lock(&OPEN).remove(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_ends_only_when_every_note_was_taken_up() {
        assert!(!tell("PI-L-1", "a", "text a"), "nobody listens");
        let s = Session::open("PI-L-1");
        assert!(tell("PI-L-1", "a", "text a") && !s.close(true));
        assert_eq!(s.notes(), ["a"]);
        assert!(s.close(true) && !tell("PI-L-1", "b", "text a b"));
        assert!(knew("PI-L-1", "text a") && !knew("PI-L-1", "text a"), "it is asked once");
        // One that ended without taking a note up did not know it.
        let s = Session::open("PI-L-1");
        assert!(tell("PI-L-1", "c", "text c"));
        s.notes();
        assert!(s.close(false) && !knew("PI-L-1", "text c"));
    }
}
