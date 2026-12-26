//! The pictures of packages. The rules of the catalog only name them, by their SHA-256.
//!
//! A picture comes from the storage or from the catalog in the web, and **only bytes with the right digest are ever shown.** The digest
//! names it for ever, so one that was kept never gets old.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use phone_feature::{Failure, Fetched, Key, Millis, Order};
use sha2::{Digest, Sha256};

use super::{Ordered, Turn};

/// So many are fetched at the same time. The core fetches at most three things from the web at once, and one of them has to be left for
/// the list itself.
const AT_ONCE: usize = 2;

/// How long all of one may take.
const PATIENCE: Millis = 30_000;

/// The pause before those that didn't come are asked for again. Each further one is twice as long, as often as `DOUBLED` says.
const PAUSE: Millis = 5_000;
const DOUBLED: u32 = 5;

/// A picture of a package.
#[derive(Clone, PartialEq, Eq)]
pub struct Picture {
    /// Its SHA-256, by which a row [names](phone_catalog::Row::picture) it. The same digest is always the same picture.
    pub digest: Arc<str>,
    /// The file, as the publisher has made it.
    pub bytes: Arc<[u8]>,
}

/// Only its size.
impl fmt::Debug for Picture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Picture({}, {} bytes)", self.digest, self.bytes.len())
    }
}

#[derive(Debug)]
enum Stands {
    /// The storage was asked for it.
    IsLookedFor,
    /// It has to be fetched, as soon as there's room.
    Waits,
    IsFetched,
    Here(Arc<[u8]>),
    /// It didn't come, and it's asked for again.
    Late,
    /// The catalog doesn't have it, or has something else in its place. It's asked for again only when the person wants that, or when
    /// it comes into sight anew.
    Nowhere,
}

#[derive(Debug, Default)]
pub(super) struct Pictures {
    /// The digests of those that are to be seen, in their order.
    wanted: Vec<Arc<str>>,
    known: BTreeMap<Arc<str>, Stands>,
    is_seen: bool,
    again_at: Option<Millis>,
    in_vain: u32,
}

const KEPT: &str = "picture-";

fn kept(digest: &str) -> Key {
    Key::passing(format!("{KEPT}{digest}"))
}

/// The digest of the picture that is kept under this key. `None` for the key of something else.
pub(super) fn digest_in(key: &Key) -> Option<&str> {
    key.name.strip_prefix(KEPT)
}

fn is_it(bytes: &[u8], digest: &str) -> bool {
    let its = Sha256::digest(bytes);
    let its = its.iter().map(|byte| format!("{byte:02x}"));
    its.collect::<String>() == digest
}

impl Pictures {
    /// These are to be seen now. One that isn't among them any more leaves the memory.
    pub fn wants(&mut self, wanted: Vec<Arc<str>>, turn: &mut Turn<'_>) {
        if wanted == self.wanted {
            return;
        }
        let gone = self
            .known
            .extract_if(.., |digest, _| !wanted.contains(digest));
        for (digest, stands) in gone {
            if matches!(stands, Stands::IsFetched) {
                turn.forgets(&Ordered::Picture(digest));
            }
        }
        for digest in &wanted {
            if !self.known.contains_key(digest) {
                self.known.insert(digest.clone(), Stands::IsLookedFor);
                turn.orders.push(Order::Find(kept(digest)));
            }
        }
        self.wanted = wanted;
        self.goes_on(turn);
    }

    /// The storage has answered.
    pub fn found(&mut self, digest: &Arc<str>, value: Option<Vec<u8>>, turn: &mut Turn<'_>) {
        if let Some(its @ Stands::IsLookedFor) = self.known.get_mut(digest) {
            let value = value.filter(|value| is_it(value, digest));
            *its = value.map_or(Stands::Waits, |value| Stands::Here(value.into()));
            self.goes_on(turn);
        }
    }

    /// The catalog has answered, or it hasn't.
    pub fn fetched(
        &mut self,
        digest: &Arc<str>,
        result: Result<Fetched, Failure>,
        turn: &mut Turn<'_>,
    ) {
        if let Some(its @ Stands::IsFetched) = self.known.get_mut(digest) {
            *its = match result {
                Ok(Fetched { status: 200, body }) if is_it(&body, digest) => {
                    self.in_vain = 0;
                    turn.orders.push(Order::Keep {
                        key: kept(digest),
                        about: None,
                        value: Some(body.clone()),
                    });
                    Stands::Here(body.into())
                }
                Ok(Fetched {
                    status: 200 | 400..=499,
                    ..
                }) => Stands::Nowhere,
                Ok(_) | Err(_) => Stands::Late,
            };
            self.goes_on(turn);
        }
    }

    /// Whether the person sees the page. While the app isn't in front, nothing is fetched.
    pub fn is_seen(&mut self, is_seen: bool, turn: &mut Turn<'_>) {
        self.is_seen = is_seen;
        for (digest, stands) in &mut self.known {
            if matches!(stands, Stands::IsFetched) {
                turn.forgets(&Ordered::Picture(digest.clone()));
                *stands = Stands::Waits;
            }
        }
        self.goes_on(turn);
    }

    pub fn closes(&mut self, turn: &mut Turn<'_>) {
        self.wants(Vec::new(), turn);
        (self.is_seen, self.in_vain) = (false, 0);
    }

    /// The person wants another try.
    pub fn tries_again(&mut self, turn: &mut Turn<'_>) {
        self.in_vain = 0;
        for stands in self.known.values_mut() {
            if matches!(stands, Stands::Late | Stands::Nowhere) {
                *stands = Stands::Waits;
            }
        }
        self.goes_on(turn);
    }

    pub fn wakes(&mut self, turn: &mut Turn<'_>) {
        if self.again_at.is_some_and(|at| at <= turn.now.steady) {
            self.again_at = None;
            for stands in self.known.values_mut() {
                if matches!(stands, Stands::Late) {
                    *stands = Stands::Waits;
                }
            }
            self.goes_on(turn);
        }
    }

    /// Fetches the next ones, and names the moment for those that didn't come.
    fn goes_on(&mut self, turn: &mut Turn<'_>) {
        let is_late = |known: &BTreeMap<_, Stands>| {
            known.values().any(|stands| matches!(stands, Stands::Late))
        };
        if !self.is_seen || !is_late(&self.known) {
            self.again_at = None;
        } else if self.again_at.is_none() {
            let pause = PAUSE << self.in_vain.min(DOUBLED);
            self.again_at = Some(turn.now.steady.saturating_add(pause));
            self.in_vain += 1;
        }
        if !self.is_seen {
            return;
        }
        let out = self.known.values();
        let out = out.filter(|stands| matches!(stands, Stands::IsFetched));
        let mut free = AT_ONCE.saturating_sub(out.count());
        for digest in &self.wanted {
            if free == 0 {
                break;
            }
            if let Some(stands @ Stands::Waits) = self.known.get_mut(digest) {
                *stands = Stands::IsFetched;
                free -= 1;
                let number = turn.numbers.give(Ordered::Picture(digest.clone()));
                turn.orders.push(Order::Fetch {
                    number,
                    // The address that a row names beside the digest is never used: it could lead anywhere.
                    path: format!("/v1/connectors/icons/{digest}"),
                    patience: PATIENCE,
                });
            }
        }
    }

    /// Those that are there, in the order in which they're to be seen.
    pub fn shown(&self) -> impl Iterator<Item = Picture> + '_ {
        self.wanted.iter().filter_map(|digest| {
            let Some(Stands::Here(bytes)) = self.known.get(digest) else {
                return None;
            };
            let (digest, bytes) = (digest.clone(), bytes.clone());
            Some(Picture { digest, bytes })
        })
    }

    pub fn wake_at(&self) -> Option<Millis> {
        self.again_at
    }
}
