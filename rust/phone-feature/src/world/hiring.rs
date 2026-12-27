//! The hires in the toy world: the real `phone_changes` with a storage of its own.

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

use phone_changes::{
    Action, Call, ChangeId, Changes, CommandId, End, Event, Found, Hire, HireLine, Outcome,
    StorageTrouble,
};
use phone_hiring::HireRequest;
use phone_link::ComputerId;
use phone_views::{ComputerKey, Millis, Now};

use crate::events::Session;
use crate::hires::{OpenHire, OpenHires};

/// What the world has to do for them.
pub(super) enum Wanted {
    /// Write this line, and delete the one with that key in the same moment.
    Store(CommandId, HireLine, Option<String>),
    Send(ChangeId, ComputerKey, Call),
}

type Paired = Vec<(ComputerId, ComputerKey, Option<Session>)>;

pub(super) struct Hiring {
    changes: Changes,
    open: OpenHires,
    /// What outlives the app: each line with its key.
    lines: BTreeMap<String, HireLine>,
    written_this_boot: BTreeMap<String, Millis>,
    lasting_offset: Millis,
    paired: Paired,
    in_front: bool,
    last: u64,
    wanted: VecDeque<Wanted>,
}

fn clocks(now: Now, lasting_offset: Millis) -> phone_changes::Now {
    phone_changes::Now {
        steady: now.steady,
        real: now.real,
        lasting: now.steady.saturating_add(lasting_offset),
    }
}

impl Hiring {
    pub fn new(now: Now) -> Self {
        let lasting_offset = now.real - now.steady;
        Self {
            changes: Changes::start(Found::default(), clocks(now, lasting_offset)).0,
            open: OpenHires::default(),
            lines: BTreeMap::new(),
            written_this_boot: BTreeMap::new(),
            lasting_offset,
            paired: Paired::new(),
            in_front: false,
            last: 0,
            wanted: VecDeque::new(),
        }
    }

    /// The app has ended. Only the lines are left.
    pub fn starts_anew(&mut self, now: Now, lasting_offset: Millis, phone_restarts: bool) {
        let (lines, last) = (std::mem::take(&mut self.lines), self.last);
        *self = Self {
            lines,
            last,
            written_this_boot: if phone_restarts {
                BTreeMap::new()
            } else {
                std::mem::take(&mut self.written_this_boot)
            },
            lasting_offset,
            changes: Changes::start(Found::default(), clocks(now, lasting_offset)).0,
            ..Self::new(now)
        };
    }

    pub fn next(&mut self) -> Option<Wanted> {
        self.wanted.pop_front()
    }

    pub fn wake_at(&self) -> Option<Millis> {
        self.changes.wake_at()
    }

    pub fn facts(&self) -> Option<Arc<[OpenHire]>> {
        self.open.facts(None)
    }

    fn tells(&mut self, event: Event, now: Now) {
        for action in self.changes.handle(event, clocks(now, self.lasting_offset)) {
            match action {
                Action::StoreHire {
                    id,
                    line,
                    instead_of,
                } => {
                    if let Some(old) = &instead_of {
                        self.open.is_gone(old);
                    }
                    self.wanted.push_back(Wanted::Store(id, line, instead_of));
                }
                Action::KeepHire(line) => self.writes(line, None, now.steady),
                Action::DeleteHire(key) => {
                    self.lines.remove(&key);
                    self.written_this_boot.remove(&key);
                    self.open.is_gone(&key);
                }
                Action::Hire {
                    key,
                    computer,
                    facts,
                    now,
                } => {
                    if let Some(computer) = self.key_of(computer) {
                        self.open.stands(&key, computer, facts, now);
                    }
                }
                Action::Reply(reply) => {
                    let is_kept = matches!(reply.end, End::Done(_));
                    self.open.has_ended(reply.id.0, is_kept);
                }
                Action::Send {
                    change,
                    computer,
                    call,
                    ..
                } => {
                    let computer = self.key_of(computer).expect("only a paired one is asked");
                    self.wanted.push_back(Wanted::Send(change, computer, call));
                }
                _ => {}
            }
        }
    }

    fn key_of(&self, computer: phone_changes::ComputerId) -> Option<ComputerKey> {
        let its = self.paired.iter().find(|(id, ..)| id.0 == computer.0)?;
        Some(its.1.clone())
    }

    /// The computers and the app as they are now.
    pub fn sees(&mut self, paired: Paired, in_front: bool, now: Now) {
        let before = std::mem::replace(&mut self.paired, paired.clone());
        let is_paired = |key: &ComputerKey| paired.iter().any(|(_, its, _)| its == key);
        self.open.are_paired(is_paired);
        for (id, ..) in &before {
            if !paired.iter().any(|(its, ..)| its == id) {
                self.tells(Event::Unpaired(phone_changes::ComputerId(id.0)), now);
            }
        }
        for (id, _, session) in paired {
            let known = before.iter().find(|(its, ..)| *its == id);
            let known = known.and_then(|(.., session)| *session);
            let id = phone_changes::ComputerId(id.0);
            match session {
                Some(_) if session != known => self.tells(Event::SessionUp(id), now),
                None if known.is_some() => self.tells(Event::SessionDown(id), now),
                _ => {}
            }
        }
        if self.in_front != in_front {
            self.in_front = in_front;
            self.tells(Event::InFront(in_front), now);
        }
    }

    /// The storage has deleted everything of this computer.
    pub fn is_unpaired(&mut self, computer: &ComputerKey) {
        let its = self.paired.iter().find(|(_, key, _)| key == computer);
        let Some((id, ..)) = its else { return };
        self.lines.retain(|_, line| line.computer.0 != id.0);
    }

    // What the person does

    pub fn hires(&mut self, hire: HireRequest, now: Now) {
        let its = self.paired.iter().find(|(_, key, _)| *key == hire.computer);
        let Some(id) = its.map(|(id, ..)| id.0) else {
            return;
        };
        self.last += 1;
        self.open.begins(self.last, hire.clone());
        let hire = Hire {
            key: hire.key,
            computer: phone_changes::ComputerId(id),
            params: hire.params,
            standing: hire.standing,
            instead_of: hire.instead_of,
        };
        let hires = Event::Hire {
            id: CommandId(self.last),
            again: false,
            hire,
        };
        self.tells(hires, now);
    }

    pub fn hires_again(&mut self, key: String, now: Now) {
        self.tells(Event::HireAgain(key), now);
    }

    pub fn was_seen(&mut self, key: String, now: Now) {
        self.open.was_seen(&key);
        self.tells(Event::HireSeen(key), now);
    }

    // What the storage and the computers say

    pub fn finds(&mut self, now: Now) {
        let young: Vec<_> = (self.written_this_boot.iter())
            .filter(|&(_, at)| now.steady - *at < 7 * 24 * 60 * 60 * 1_000)
            .filter_map(|(key, _)| {
                let line = self.lines.get(key)?;
                self.key_of(line.computer).is_some().then_some(key.clone())
            })
            .collect();
        let lines = self.lines.values().cloned().collect();
        self.tells(Event::HiresFound(lines), now);
        assert!(
            young.iter().all(|key| self.lines.contains_key(key)),
            "a young hire disappeared after reopening"
        );
        self.open.are_known();
    }

    pub fn writes(&mut self, line: HireLine, instead_of: Option<String>, at: Millis) {
        if let Some(old) = instead_of {
            self.lines.remove(&old);
            self.written_this_boot.remove(&old);
        }
        if !self.lines.contains_key(&line.key) {
            self.written_this_boot.insert(line.key.clone(), at);
        }
        self.lines.insert(line.key.clone(), line);
    }

    pub fn is_stored(&mut self, command: CommandId, trouble: Option<StorageTrouble>, now: Now) {
        let event = match trouble {
            None => Event::HireStored(command),
            Some(trouble) => Event::HireNotStored(command, trouble),
        };
        self.tells(event, now);
    }

    pub fn has_ended(&mut self, change: ChangeId, outcome: Outcome, now: Now) {
        self.tells(Event::Ended(change, outcome), now);
    }

    pub fn ticks(&mut self, now: Now) {
        self.tells(Event::Tick, now);
    }
}
