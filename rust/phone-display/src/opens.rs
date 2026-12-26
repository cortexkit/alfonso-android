//! What a tap on a part of a page opens.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, PoisonError};

/// A thing of the app that a card may lead to. There is nothing else: no address, and nothing outside the app.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Opens {
    /// A question to the person, by its id.
    Question(String),
    /// Something that a Fonso has made or sent, by its id.
    Artifact(String),
    /// A piece of work, by its id.
    Work(String),
    /// What this chat's Fonso and another one have written to each other, by the other one's id.
    Fonso(String),
    /// A command that runs or ran in the background, by its id.
    Shell(String),
}

/// What the app can open beside questions and artifacts, which it asks the computer for by their id alone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CanOpen {
    /// The Fonsos that the app knows.
    pub fonsos: BTreeSet<String>,
    /// The commands that the computer still lists for the Fonso of the chat.
    pub shells: BTreeSet<String>,
    /// The pieces of work whose card the app could show now.
    pub works: Works,
}

/// The pieces of work that the app can show, by their ids. It also remembers which others a page has named, because only a page that is
/// made says which work it leads to.
#[derive(Clone, Debug, Default)]
pub struct Works {
    known: Arc<BTreeSet<String>>,
    missed: Arc<Mutex<BTreeSet<String>>>,
}

impl Works {
    /// These are known.
    pub fn new(known: Arc<BTreeSet<String>>) -> Self {
        Self::default().with(known)
    }

    /// These are known from now on. What was missed until now is still remembered.
    #[must_use]
    pub fn with(&self, known: Arc<BTreeSet<String>>) -> Self {
        Self {
            known,
            missed: self.missed.clone(),
        }
    }

    /// Whether a page has named a work since the last call that isn't known. That page has no button for it.
    pub fn has_missed_one(&self) -> bool {
        let mut missed = self.missed.lock().unwrap_or_else(PoisonError::into_inner);
        !std::mem::take(&mut *missed).is_empty()
    }

    fn has(&self, id: &str) -> bool {
        let is_known = self.known.contains(id);
        if !is_known {
            let mut missed = self.missed.lock().unwrap_or_else(PoisonError::into_inner);
            missed.insert(id.to_owned());
        }
        is_known
    }
}

/// What was missed says nothing about what can be opened.
impl PartialEq for Works {
    fn eq(&self, other: &Self) -> bool {
        self.known == other.known
    }
}

impl Eq for Works {}

impl CanOpen {
    /// What this id leads to, if the app can open it.
    pub(crate) fn of(&self, id: &str) -> Option<Opens> {
        // An id goes back to the computer as it is, so it has to look like one.
        let is_id = |id: &str| {
            let is_sign = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-');
            (1..=128).contains(&id.len()) && id.bytes().all(is_sign)
        };
        let whole = || Some(id.to_owned()).filter(|id| is_id(id));
        if let Some(fonso) = id.strip_prefix("peer:") {
            let is_one = fonso.starts_with("agent_") && is_id(fonso);
            (is_one && self.fonsos.contains(fonso)).then(|| Opens::Fonso(fonso.to_owned()))
        } else if let Some(shell) = id.strip_prefix("shell:") {
            (is_id(shell) && self.shells.contains(shell)).then(|| Opens::Shell(shell.to_owned()))
        } else if id.starts_with("ask_") {
            whole().map(Opens::Question)
        } else if id.starts_with("art_") {
            whole().map(Opens::Artifact)
        } else if id.starts_with("wi_") {
            whole().filter(|id| self.works.has(id)).map(Opens::Work)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_the_app_can_open_is_opened() {
        let can = CanOpen {
            fonsos: ["agent_1".to_owned()].into(),
            shells: ["bash-1".to_owned()].into(),
            works: Works::new(Arc::new(["wi_1".to_owned()].into())),
        };
        assert_eq!(can.of("ask_1"), Some(Opens::Question("ask_1".into())));
        assert_eq!(can.of("art_1"), Some(Opens::Artifact("art_1".into())));
        assert_eq!(can.of("wi_1"), Some(Opens::Work("wi_1".into())));
        assert_eq!(can.of("peer:agent_1"), Some(Opens::Fonso("agent_1".into())));
        assert_eq!(can.of("shell:bash-1"), Some(Opens::Shell("bash-1".into())));
        let nothing = [
            "",
            "https://example.com",
            "peer:agent_2",
            "peer:1",
            "shell:bash-2",
            "wi_2",
            "ask_1/../2",
            "art_\u{202E}",
            "file:/etc/passwd",
        ];
        for id in nothing {
            assert_eq!(can.of(id), None, "{id}");
        }
        assert!(can.works.has_missed_one());
        assert!(!can.works.has_missed_one());
        assert_eq!(can.of("wi_1/../2"), None);
        // An id that isn't one is no work that somebody could ask for.
        assert!(!can.works.has_missed_one());
    }
}
