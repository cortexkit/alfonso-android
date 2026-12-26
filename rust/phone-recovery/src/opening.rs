//! Opening a recovery file: the file, its passkey, and the 24 words.
//!
//! [`Opening`] needs no computer and no connection, and none of its actions sends anything. It has nothing to store either.

use std::sync::Arc;

use cortexkit_recovery_file::{PasskeyFile, recovery_key_id};
use phone_approval::{Millis, Now};

use crate::limits::IN_THE_BACK;
use crate::page::short_key;
use crate::passkey::{AskPasskey, Gave, PasskeyEnd, PasskeyId, Which};
use crate::secrets::Words;
use crate::turn::Turn;

/// One dialog for a file, from [`Action::ChooseFile`] to its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FileId(u64);

/// Something that has happened. What comes for a number that is over changes nothing.
#[derive(Debug)]
pub enum Event {
    /// "Open a recovery file", or "Open another file".
    Choose,
    /// Android's dialog for a file has ended. **Every [`Action::ChooseFile`] needs an end.**
    Chosen(FileId, ChooseEnd),
    /// Android's page for the passkey has ended. **Every [`Action::AskPasskey`] needs an end,** unless [`Action::EndPasskey`]
    /// has closed it.
    Passkey(PasskeyId, PasskeyEnd),
    /// "Done", or going back. On the page with the words it leads to the one before it, and the words are gone.
    Back,
    /// The whole page is closed, or something else has taken its place.
    Closed,
    /// Whether the app is in front. Without a word it is. Android's own pages over the app aren't the back.
    InFront(bool),
    /// Nothing but the time. To be sent when [`Opening::wake_at`] has come.
    Tick,
}

/// The end of the dialog for a file.
pub enum ChooseEnd {
    /// The file's bytes. Whoever reads them stops after one more than [`LARGEST_FILE`](crate::LARGEST_FILE).
    File(Vec<u8>),
    /// The file couldn't be read.
    NotRead,
    /// The person has closed the dialog.
    Closed,
}

/// Only the size of a file.
impl std::fmt::Debug for ChooseEnd {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::File(bytes) => write!(f, "File({} bytes)", bytes.len()),
            Self::NotRead => f.write_str("NotRead"),
            Self::Closed => f.write_str("Closed"),
        }
    }
}

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Open Android's dialog for a file. Answered with [`Event::Chosen`].
    ChooseFile(FileId),
    /// Ask Android for the passkey of the file. Answered with [`Event::Passkey`].
    AskPasskey(AskPasskey),
    /// Close Android's page for this question.
    EndPasskey(PasskeyId),
}

/// What the screen shows. The sentences are the screen's.
#[derive(Clone, Debug)]
pub enum Page {
    /// "Vault recovery", with the button for a file.
    Start {
        /// Why the last file didn't open. After that the button says "Open another file".
        trouble: Option<Trouble>,
        /// One of Android's pages is open, so the button doesn't work.
        is_busy: bool,
    },
    /// "Your recovery words". Android has to forbid every picture of this page.
    Words {
        /// The words. **The screen lets go of them as soon as another page comes.** They are wiped with their last holder.
        words: Arc<Words>,
        /// The id of the recovery key: "3f9c a1d2". It's worked out from the key itself.
        short_key: String,
    },
}

/// Why a file didn't open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// "This isn't a recovery file."
    NotAFile,
    /// "No passkey on this phone opens this file."
    NotOpened(NotOpened),
}

/// What was in the way. The sentence is the same for all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotOpened {
    /// The passkey isn't there.
    NoPasskey,
    /// It's another passkey than the one that was asked for, or it has given no value.
    NoValue,
    /// What it has given doesn't open this file, or the file was changed.
    WrongValue,
    /// This phone has no passkeys.
    NotOnThisPhone,
    /// Android couldn't ask.
    Failed,
}

/// Opening files. See the [crate] for how it's used.
pub struct Opening {
    turn: Turn<Action>,
    at: At,
    trouble: Option<Trouble>,
    /// Since when the app is in the back.
    in_the_back: Option<Millis>,
}

enum At {
    Start,
    Choosing(FileId),
    Asking(PasskeyId, PasskeyFile),
    Words {
        words: Arc<Words>,
        key: String,
        since: Millis,
    },
}

impl Opening {
    /// Begins with the page "Vault recovery".
    pub fn new(now: Now) -> Self {
        Self {
            turn: Turn::new(now),
            at: At::Start,
            trouble: None,
            in_the_back: None,
        }
    }

    /// Takes one event and says what to do now.
    pub fn handle(&mut self, event: Event, now: Now) -> Vec<Action> {
        self.turn.begins(now, matches!(event, Event::Tick));
        // The words were due before whatever happens now.
        self.drops_the_words();
        self.turn.wake = None;
        self.take(event);
        self.drops_the_words();
        std::mem::take(&mut self.turn.actions)
    }

    /// When [`Event::Tick`] is to be sent, unless something else happens before.
    pub fn wake_at(&self) -> Option<Millis> {
        self.turn.wake
    }

    /// What the screen shows now.
    pub fn page(&self) -> Page {
        match &self.at {
            At::Words { words, key, .. } => Page::Words {
                words: Arc::clone(words),
                short_key: short_key(key),
            },
            at => Page::Start {
                trouble: self.trouble,
                is_busy: !matches!(at, At::Start),
            },
        }
    }

    fn take(&mut self, event: Event) {
        match event {
            Event::Choose => {
                if let At::Start = self.at {
                    let id = FileId(self.turn.number());
                    self.trouble = None;
                    self.at = At::Choosing(id);
                    self.turn.act(Action::ChooseFile(id));
                }
            }
            Event::Chosen(id, end) => {
                if matches!(self.at, At::Choosing(asked) if asked == id) {
                    self.chosen(end);
                }
            }
            Event::Passkey(id, end) => {
                if matches!(self.at, At::Asking(asked, _) if asked == id) {
                    self.passkey(end);
                }
            }
            Event::Back => {
                if let At::Words { .. } = self.at {
                    self.at = At::Start;
                }
            }
            Event::Closed => {
                if let At::Asking(id, _) = self.at {
                    self.turn.act(Action::EndPasskey(id));
                }
                self.at = At::Start;
                self.trouble = None;
            }
            Event::InFront(true) => self.in_the_back = None,
            Event::InFront(false) => {
                self.in_the_back.get_or_insert(self.turn.now.steady);
            }
            Event::Tick => {}
        }
    }

    fn chosen(&mut self, end: ChooseEnd) {
        self.at = At::Start;
        let file = match end {
            ChooseEnd::Closed => return,
            ChooseEnd::NotRead => None,
            ChooseEnd::File(bytes) => PasskeyFile::from_bytes(bytes).ok(),
        };
        let Some(file) = file else {
            self.trouble = Some(Trouble::NotAFile);
            return;
        };
        let id = PasskeyId(self.turn.number());
        self.turn.act(Action::AskPasskey(AskPasskey {
            id,
            which: Which::This {
                credential: file.credential_id().to_vec(),
                only_here: false,
            },
            // The file has the finished input. Made from it once more, it would open nothing.
            input: *file.prf_input(),
        }));
        self.at = At::Asking(id, file);
    }

    fn passkey(&mut self, end: PasskeyEnd) {
        let At::Asking(_, file) = std::mem::replace(&mut self.at, At::Start) else {
            return;
        };
        let why = match end {
            PasskeyEnd::Cancelled => return,
            PasskeyEnd::NoneThere => NotOpened::NoPasskey,
            PasskeyEnd::NotOnThisPhone => NotOpened::NotOnThisPhone,
            PasskeyEnd::Failed => NotOpened::Failed,
            PasskeyEnd::Passkey { credential, gave } => match gave.checked() {
                Gave::Value(value) if credential == file.credential_id() => {
                    let key = value.output().and_then(|value| file.open(&value).ok());
                    if let Some(key) = key {
                        self.at = At::Words {
                            words: Arc::new(Words::of(&key)),
                            key: recovery_key_id(&key),
                            since: self.turn.now.steady,
                        };
                        return;
                    }
                    NotOpened::WrongValue
                }
                _ => NotOpened::NoValue,
            },
        };
        self.trouble = Some(Trouble::NotOpened(why));
    }

    /// The words are gone after half a minute in the back, also when nothing has woken the app meanwhile.
    fn drops_the_words(&mut self) {
        if let (At::Words { since, .. }, Some(left)) = (&self.at, self.in_the_back) {
            // The password manager may have been in front for a while before the words were there.
            let until = left.max(*since).saturating_add(IN_THE_BACK);
            if self.turn.has_come(until) {
                self.at = At::Start;
            }
        }
    }
}
