//! What is kept of an attempt, so that a start of the app can go on with it or say why it can't.
//!
//! Android ends the app while the person reads their mail or is in the browser, nearly always on a phone with little memory.
//! So a sign-in that waits for one of these is kept with all it needs. A sign-in that is used up, and a pairing whose
//! code is used up, can't go on. Of these only the fact is kept, so that the next start has a reason to tell.
//!
//! A finished token and its context are never in here. The caller seals the record before it writes it anywhere.

use std::borrow::Cow;
use std::fmt;

use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::events::{Millis, Now};
use crate::page::Way;
use crate::secret::{Address, Secret, secret_json};
use crate::turn::Ending;

/// The first byte of a record. A record with another one is from another version of the app and counts as none.
const VERSION: u8 = 1;

/// A record of an open attempt, as bytes. It holds secrets, so it has to be sealed before it's written.
#[derive(Clone, PartialEq, Eq)]
pub struct Record(Zeroizing<Vec<u8>>);

impl Record {
    /// Takes over what was kept.
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(Zeroizing::new(bytes))
    }

    /// What has to be sealed and kept.
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl fmt::Debug for Record {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Record")
    }
}

/// What a record says.
#[derive(Debug, PartialEq)]
pub(crate) enum Kept {
    /// A mail is on its way, or there.
    Email {
        address: Address,
        handle: Secret,
        ends: Ending,
        /// When another mail can be asked for.
        again: Ending,
    },
    /// The person is at GitHub or at Apple.
    Browser {
        way: Way,
        handle: Secret,
        verifier: Secret,
        ends: Ending,
    },
    /// The sign-in is used up, and the phone hasn't joined yet.
    SignInUsed { ends: Ending },
    /// The person has stopped waiting for the approval, and either that isn't done yet, or somebody has approved the phone all the
    /// same and the person hasn't closed the page that says so. Whether the phone has joined, the library knows.
    StoppedWaiting { ends: Ending },
    /// The code of a pairing is used up, and the pairing has no result yet.
    PairingUsed {
        name: Option<String>,
        /// The person has said yes, so the computer may be saved.
        accepted: bool,
        ends: Ending,
    },
}

#[derive(Serialize, Deserialize)]
struct End {
    at: Millis,
    given: Millis,
}

impl End {
    fn new(ending: Ending) -> Self {
        Self {
            at: ending.real,
            given: ending.given,
        }
    }

    fn restored(&self, now: Now) -> Option<Ending> {
        Ending::restored(self.at, self.given, now)
    }
}

/// Whose page the browser shows.
#[derive(Clone, Copy, Serialize, Deserialize)]
enum Provider {
    GitHub,
    Apple,
}

#[derive(Serialize, Deserialize)]
enum Wire<'a> {
    Email {
        #[serde(borrow)]
        address: Cow<'a, str>,
        #[serde(borrow)]
        handle: Cow<'a, str>,
        ends: End,
        again: End,
    },
    Browser {
        at: Provider,
        #[serde(borrow)]
        handle: Cow<'a, str>,
        #[serde(borrow)]
        verifier: Cow<'a, str>,
        ends: End,
    },
    SignInUsed {
        ends: End,
    },
    StoppedWaiting {
        ends: End,
    },
    PairingUsed {
        #[serde(borrow)]
        name: Option<Cow<'a, str>>,
        accepted: bool,
        ends: End,
    },
}

impl Kept {
    pub fn write(&self) -> Record {
        let json = secret_json(&match self {
            Self::Email {
                address,
                handle,
                ends,
                again,
            } => Wire::Email {
                address: address.as_str().into(),
                handle: handle.expose().into(),
                ends: End::new(*ends),
                again: End::new(*again),
            },
            Self::Browser {
                way,
                handle,
                verifier,
                ends,
            } => Wire::Browser {
                at: match way {
                    Way::Apple => Provider::Apple,
                    _ => Provider::GitHub,
                },
                handle: handle.expose().into(),
                verifier: verifier.expose().into(),
                ends: End::new(*ends),
            },
            Self::SignInUsed { ends } => Wire::SignInUsed {
                ends: End::new(*ends),
            },
            Self::StoppedWaiting { ends } => Wire::StoppedWaiting {
                ends: End::new(*ends),
            },
            Self::PairingUsed {
                name,
                accepted,
                ends,
            } => Wire::PairingUsed {
                name: name.as_deref().map(Into::into),
                accepted: *accepted,
                ends: End::new(*ends),
            },
        });
        let mut bytes = Vec::with_capacity(1 + json.len());
        bytes.push(VERSION);
        bytes.extend_from_slice(&json);
        Record::new(bytes)
    }

    /// `None` if there is nothing to go on with: an unknown version, bytes that can't be read, or an attempt whose time
    /// is over.
    pub fn read(record: &Record, now: Now) -> Option<Self> {
        let json = record.bytes().strip_prefix(&[VERSION])?;
        Some(match serde_json::from_slice(json).ok()? {
            Wire::Email {
                address,
                handle,
                ends,
                again,
            } => Self::Email {
                address: Address::new(&address),
                handle: Secret::new(handle),
                ends: ends.restored(now)?,
                again: again.restored(now).unwrap_or_else(|| Ending::after(0, now)),
            },
            Wire::Browser {
                at,
                handle,
                verifier,
                ends,
            } => Self::Browser {
                way: match at {
                    Provider::GitHub => Way::GitHub,
                    Provider::Apple => Way::Apple,
                },
                handle: Secret::new(handle),
                verifier: Secret::new(verifier),
                ends: ends.restored(now)?,
            },
            Wire::SignInUsed { ends } => Self::SignInUsed {
                ends: ends.restored(now)?,
            },
            Wire::StoppedWaiting { ends } => Self::StoppedWaiting {
                ends: ends.restored(now)?,
            },
            Wire::PairingUsed {
                name,
                accepted,
                ends,
            } => Self::PairingUsed {
                name: name.map(Cow::into_owned),
                accepted,
                ends: ends.restored(now)?,
            },
        })
    }
}
