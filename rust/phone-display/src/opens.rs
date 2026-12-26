//! What a tap on a part of a page opens.

use std::collections::BTreeSet;

/// A thing of the app that a card may lead to. There is nothing else: no address, and nothing outside the app.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Opens {
    /// A question to the person, by its id.
    Question {
        /// The id.
        id: String,
    },
    /// Something that a Fonso has made or sent, by its id.
    Artifact {
        /// The id.
        id: String,
    },
    /// A piece of work, by its id.
    Work {
        /// The id.
        id: String,
    },
    /// What this chat's Fonso and another one have written to each other, by the other one's id.
    Fonso {
        /// The id.
        id: String,
    },
    /// A command that runs or ran in the background, by its id.
    Shell {
        /// The id.
        id: String,
    },
}

/// What the app can open beside the things that it asks the computer for by their id alone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CanOpen {
    /// The Fonsos that the app knows.
    pub fonsos: BTreeSet<String>,
    /// The commands that the computer still lists for the Fonso of the chat.
    pub shells: BTreeSet<String>,
}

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
            (is_one && self.fonsos.contains(fonso)).then(|| Opens::Fonso {
                id: fonso.to_owned(),
            })
        } else if let Some(shell) = id.strip_prefix("shell:") {
            (is_id(shell) && self.shells.contains(shell)).then(|| Opens::Shell {
                id: shell.to_owned(),
            })
        } else if id.starts_with("ask_") {
            whole().map(|id| Opens::Question { id })
        } else if id.starts_with("art_") {
            whole().map(|id| Opens::Artifact { id })
        } else if id.starts_with("wi_") {
            whole().map(|id| Opens::Work { id })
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
        };
        assert_eq!(
            can.of("ask_1"),
            Some(Opens::Question { id: "ask_1".into() })
        );
        assert_eq!(
            can.of("art_1"),
            Some(Opens::Artifact { id: "art_1".into() })
        );
        assert_eq!(can.of("wi_1"), Some(Opens::Work { id: "wi_1".into() }));
        assert_eq!(
            can.of("peer:agent_1"),
            Some(Opens::Fonso {
                id: "agent_1".into()
            })
        );
        assert_eq!(
            can.of("shell:bash-1"),
            Some(Opens::Shell {
                id: "bash-1".into()
            })
        );
        let nothing = [
            "",
            "https://example.com",
            "peer:agent_2",
            "peer:1",
            "shell:bash-2",
            "ask_1/../2",
            "art_\u{202E}",
            "file:/etc/passwd",
        ];
        for id in nothing {
            assert_eq!(can.of(id), None, "{id}");
        }
    }
}
