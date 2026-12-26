//! Which computer is asked for which genomes, and when again.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId, Millis};
use phone_views::Picture;

use crate::events::{Action, Fingerprint, LookId};
use crate::limits::{CALL, IN_A_CALL, PAUSES, REPORT};
use crate::reply::{self, Asked};
use crate::turn::Turn;

/// How long something rests after failures.
#[derive(Clone, Copy, Debug, Default)]
struct Rest {
    failures: usize,
    until: Until,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Until {
    #[default]
    Now,
    At(Millis),
    TheNextSession,
}

impl Rest {
    fn failed(&mut self, turn: &Turn) {
        self.until = match PAUSES.get(self.failures) {
            Some(pause) => Until::At(turn.after(*pause)),
            None => Until::TheNextSession,
        };
        self.failures += 1;
    }
}

#[derive(Debug)]
struct Out {
    look: LookId,
    asked: Vec<Asked>,
    until: Millis,
    /// The computer has sent other names since. The answer may be from before them, so it doesn't say what the computer
    /// has now.
    is_older_than_the_names: bool,
}

/// A call that has ended.
pub(crate) struct Ended {
    pub computer: ComputerKey,
    pub asked: Vec<Asked>,
    is_older_than_the_names: bool,
}

#[derive(Debug, Default)]
struct Computer {
    answers: bool,
    /// There is one call at a time.
    out: Option<Out>,
    rest: Rest,
    /// It has named this picture for the Fonso, and when it was asked, it had another one or none. Asking again is no use
    /// before it names the pictures anew: two computers that disagree would be asked in turns for ever.
    disagrees: HashSet<(FonsoId, Fingerprint)>,
    /// What came for these couldn't be used.
    broken: HashMap<(FonsoId, Fingerprint), Rest>,
}

/// All computers, as far as they're asked for genomes.
#[derive(Debug, Default)]
pub(crate) struct Fetch {
    computers: BTreeMap<ComputerKey, Computer>,
}

impl Fetch {
    /// A session has begun. What was asked in an older one is over.
    pub fn answers(&mut self, computer: ComputerKey) {
        let computer = self.computers.entry(computer).or_default();
        computer.answers = true;
        computer.out = None;
        computer.rest = Rest::default();
        computer.broken.clear();
    }

    pub fn silent(&mut self, computer: &ComputerKey) {
        if let Some(computer) = self.computers.get_mut(computer) {
            computer.answers = false;
            computer.out = None;
        }
    }

    pub fn names_changed(&mut self, computer: &ComputerKey) {
        if let Some(computer) = self.computers.get_mut(computer) {
            computer.disagrees.clear();
            if let Some(out) = &mut computer.out {
                out.is_older_than_the_names = true;
            }
        }
    }

    /// The call with this number. `None` if it's over already.
    pub fn takes(&mut self, look: LookId) -> Option<Ended> {
        self.computers.iter_mut().find_map(|(key, computer)| {
            let out = computer.out.take_if(|out| out.look == look)?;
            Some(Ended {
                computer: key.clone(),
                asked: out.asked,
                is_older_than_the_names: out.is_older_than_the_names,
            })
        })
    }

    /// The computer was asked and has said nothing useful at all.
    pub fn failed(&mut self, computer: &ComputerKey, turn: &Turn) {
        if let Some(computer) = self.computers.get_mut(computer) {
            computer.rest.failed(turn);
        }
    }

    pub fn succeeded(&mut self, computer: &ComputerKey) {
        if let Some(computer) = self.computers.get_mut(computer) {
            computer.rest = Rest::default();
        }
    }

    /// The computer has another picture for this Fonso than the one it has named, or none.
    pub fn disagrees(&mut self, call: &Ended, asked: &Asked) {
        if let Some(computer) = self.computers.get_mut(&call.computer)
            && !call.is_older_than_the_names
        {
            computer.disagrees.insert(pair(asked));
        }
    }

    pub fn is_broken(&mut self, computer: &ComputerKey, asked: &Asked, turn: &Turn) {
        if let Some(computer) = self.computers.get_mut(computer) {
            let rest = computer.broken.entry(pair(asked)).or_default();
            rest.failed(turn);
        }
    }

    /// Ends the calls whose end was never reported.
    pub fn end_what_is_lost(&mut self, turn: &mut Turn) {
        for computer in self.computers.values_mut() {
            if computer
                .out
                .take_if(|out| turn.is_overdue(out.until))
                .is_some()
            {
                computer.rest.failed(turn);
            }
        }
    }

    /// Asks for the genomes of these, the most important first. Each goes to the first of its computers that has nothing
    /// else to do.
    pub fn ask<'a>(
        &mut self,
        wanted: impl Iterator<Item = (&'a FonsoId, &'a Arc<Picture>)>,
        turn: &mut Turn,
    ) {
        let out = self.computers.values().filter_map(|one| one.out.as_ref());
        let mut asked: HashSet<Fingerprint> = (out.flat_map(|out| &out.asked))
            .map(|asked| Arc::clone(&asked.picture.fingerprint))
            .collect();
        let mut calls: BTreeMap<&ComputerKey, Vec<Asked>> = BTreeMap::new();
        for (fonso, picture) in wanted {
            if asked.contains(&picture.fingerprint) {
                continue;
            }
            let one = Asked {
                fonso: fonso.clone(),
                picture: Arc::clone(picture),
            };
            let key = pair(&one);
            let mut earliest = None;
            let mut goes_to = None;
            for name in picture.computers.iter() {
                let Some(computer) = self.computers.get(name).filter(|one| one.answers) else {
                    continue;
                };
                if computer.disagrees.contains(&key) {
                    continue;
                }
                let broken = computer.broken.get(&key).map(|rest| rest.until);
                let rests = [Some(computer.rest.until), broken];
                if rests.contains(&Some(Until::TheNextSession)) {
                    continue;
                }
                let until = rests.into_iter().flatten().filter_map(|until| match until {
                    Until::At(at) if at > turn.now.steady => Some(at),
                    _ => None,
                });
                if let Some(at) = until.max() {
                    earliest = Some(earliest.map_or(at, |earliest: Millis| earliest.min(at)));
                    continue;
                }
                if computer.out.is_some() {
                    continue;
                }
                // The answer names the Fonso, so one call can't ask for two pictures of the same.
                let has_room = calls.get(name).is_none_or(|call| {
                    call.len() < IN_A_CALL && call.iter().all(|other| other.fonso != *fonso)
                });
                if has_room {
                    goes_to = Some(name);
                    break;
                }
            }
            if let Some(name) = goes_to {
                asked.insert(Arc::clone(&picture.fingerprint));
                calls.entry(name).or_default().push(one);
            } else if let Some(at) = earliest {
                turn.has_come(at);
            }
        }
        for (name, asked) in calls {
            let look = turn.look_number();
            turn.act(Action::Look {
                look,
                computer: name.clone(),
                call: reply::call(&asked),
                time: CALL,
            });
            let until = turn.after(CALL + REPORT);
            // It hasn't come, of course, but the machine has to be woken for it.
            turn.has_come(until);
            if let Some(computer) = self.computers.get_mut(name) {
                computer.out = Some(Out {
                    look,
                    asked,
                    until,
                    is_older_than_the_names: false,
                });
            }
        }
    }
}

fn pair(asked: &Asked) -> (FonsoId, Fingerprint) {
    let fingerprint = Arc::clone(&asked.picture.fingerprint);
    (asked.fonso.clone(), fingerprint)
}
