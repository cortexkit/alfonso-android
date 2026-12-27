//! The rows of the home page: one for each Fonso in the dock.

use std::collections::HashMap;
use std::sync::Arc;

use phone_merge::{
    ApprovalKey, Badge, BoardState, ComputerKey, FonsoId, FonsoRow, Keyed, Location, Millis, RunRow,
};
use phone_programs::Program;

use crate::{
    computers::{ComputerName, Computers},
    faces::{Face, FaceIn, Faces},
    facts::{AtWork, Facts, HeldBack, Lanes, Move, Quiet, RowPart, RunFacts, Speech},
    filter::DockFilter,
    input::{Older, Reach},
    page::Row,
};

/// After this long without a turn, a Fonso looks sleepy.
const SLEEPY_AFTER: Millis = 24 * 60 * 60 * 1_000;

/// One Fonso, with everything that the page shows of it while the dock moves.
///
/// It holds nothing else, so that a row changes only when something on the page does. Texts are shared: copying a row
/// is cheap.
#[derive(Clone, Debug, PartialEq)]
pub struct HomeRow {
    /// The Fonso.
    pub fonso: FonsoId,
    /// Its name. `None` when no computer has one that this version of the app can read.
    pub name: Option<Arc<str>>,
    /// The short word beside its name.
    pub tag: Option<Arc<str>>,
    /// Its labels.
    pub labels: Arc<[Arc<str>]>,
    /// What to call the project it works in. Never a whole path.
    pub project: Option<Arc<str>>,
    /// Its picture, in the size of the chosen Fonso in the dock, and its color.
    pub face: Face,
    /// How it looks.
    pub mood: Mood,
    /// How many questions and approvals wait at it, and how many of them it stands still for.
    pub badge: Badge,
    /// Whether it's asleep or not to be disturbed.
    pub quiet: Option<Quiet>,
    /// Where it stands.
    pub standing: Standing,
    /// What it wrote about itself.
    pub speech: Speech,
    /// The lanes of its board.
    pub lanes: Lanes,
    /// The computer it's on. `None` while only one is paired, because there is nothing to tell apart, and when the Fonso
    /// isn't on a paired computer.
    pub computer: Option<Arc<ComputerName>>,
    /// The key of the computer it's on, also while only one is paired: every command about the Fonso names it. `None` when
    /// the Fonso isn't on a paired computer.
    pub on: Option<ComputerKey>,
    /// Whether that computer answers. `None` when the Fonso isn't on a paired computer.
    pub reach: Option<Reach>,
    /// What its computer couldn't read for the moment. The row has the last values of these parts, if there were any.
    pub unreadable_parts: Arc<[RowPart]>,
    /// The person has written to it, and the words haven't left the phone for sure.
    pub unsent: Option<Unsent>,
}

/// How the person's messages to a Fonso stand that its computer doesn't have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsent {
    /// At least one waits or is on its way. It goes by itself.
    Waits,
    /// At least one has stopped, and the person has to decide about it.
    Stopped,
}

impl Keyed for HomeRow {
    type Key = FonsoId;
    fn key(&self) -> &FonsoId {
        &self.fonso
    }
}

impl Row for HomeRow {
    fn for_a_tap(&self) -> Self {
        Self {
            face: Face::default(),
            ..self.clone()
        }
    }
}

/// How a Fonso looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    /// It's in a turn right now. Only while its computer answers: that it was busy an hour ago, or before an update
    /// began, is no news.
    Working,
    /// Something waits for the person.
    Waiting,
    /// Its last turn ended more than a day ago.
    Sleepy,
    /// Nothing on its board is in work, and at least one thing waits for somebody else than the person.
    Blocked,
    /// None of these.
    Neutral,
}

/// Where a Fonso stands. Of all that apply, it's the one that comes first here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Standing {
    /// Its computer doesn't accept this phone any more.
    Refused {
        /// When that has answered last.
        last_answer: Option<Millis>,
    },
    /// Its computer and this app can't talk to each other until one of the two is updated.
    TooOld {
        /// Which one needs the update.
        older: Older,
        /// When the computer has answered last.
        last_answer: Option<Millis>,
    },
    /// Its computer doesn't answer.
    NotAnswering {
        /// When it has answered last. The page shows how long ago that is from 90 seconds on.
        last_answer: Option<Millis>,
    },
    /// The phone is just connecting to its computer.
    Connecting {
        /// When that has answered last.
        last_answer: Option<Millis>,
    },
    /// Its computer, or a service of it, is being updated and will be back within two minutes.
    Updating,
    /// It rests in an archive. Such a Fonso isn't in the dock, so no row of the home page has this.
    Archived,
    /// It's moving to another harness.
    SwitchingTo {
        /// Which program that is.
        program: Program,
    },
    /// Its move to another harness can't go on by itself.
    SwitchStuck {
        /// Which program that is.
        program: Program,
    },
    /// It's moving to another computer.
    MovingTo {
        /// That computer, if its name is known.
        computer: Option<Arc<ComputerName>>,
        /// Everything is ready, and only that computer has to take it over.
        waiting: bool,
    },
    /// It's on a computer that doesn't answer to this phone.
    Elsewhere {
        /// The name that computer gave itself.
        name: Option<Arc<str>>,
        /// Whether it's certain that this phone isn't paired with it.
        not_paired: bool,
    },
    /// Nobody can say where it is.
    Unknown,
    /// Its computer hasn't said since the start of the app what runs there.
    NotReadYet,
    /// Its computer has said it, and this version of the app can't read it.
    Unreadable,
    /// It has gone to another computer, and the phone doesn't know yet to which.
    MovedAway {
        /// When its computer let go of it.
        at: Millis,
    },
    /// It doesn't run.
    NotRunning {
        /// When it ended, if its computer saw that.
        ended_at: Option<Millis>,
    },
    /// It should run and takes no turns.
    Held {
        /// What it waits for.
        why: HeldBack,
        /// The computer's own sentence about it. It stands in the place of the Fonso's words.
        says: Option<Arc<str>>,
        /// The approval for which it waits, as long as that is open. A tap on the sentence opens it.
        card: Option<ApprovalKey>,
    },
    /// It works.
    Working,
    /// It can't go on, by its own word. Only when its computer can't tell whether it's in a turn.
    Blocked,
    /// Its last turn ended with an error that hasn't been seen in the chat.
    Failed {
        /// When the computer saw the failure.
        at: Millis,
    },
    /// It isn't in a turn.
    Idle {
        /// Since when, if its computer can tell.
        since: Option<Millis>,
    },
}

/// What stands beside the rows of the home page.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HomeFacts {
    /// The Fonso in the middle of the dock. `None` while it has no row, because its computer's names weren't read yet.
    pub chosen: Option<FonsoId>,
    /// Whether any names were read yet. While they weren't, an empty page doesn't mean that there is no Fonso.
    pub names_read: bool,
    /// Whether this phone is paired with any computer.
    pub paired: bool,
    /// The phone itself has no network. Then it isn't the computers' fault that they don't answer.
    pub offline: bool,
    /// Whether the dock shows only some of the Fonsos.
    pub filter: DockFilter,
    /// Something in a room names the person, and they haven't read it. The menu has a dot at "Rooms" then.
    pub rooms_name_you: bool,
}

pub(crate) fn home_row(
    from: &FonsoRow<Facts>,
    computers: &Computers<'_>,
    faces: &Faces,
    unsent: &HashMap<FonsoId, Unsent>,
    seen_failures: &HashMap<FonsoId, Millis>,
    real: Millis,
) -> HomeRow {
    let holder = match &from.location {
        Location::On(computer) => computers.find(computer),
        _ => None,
    };
    let run = from.run.as_ref();
    let facts = run.map(|run| &*run.carry);
    let who = &from.name.who;
    // A computer that was read and has no row for the Fonso has no board for it either.
    let has_said = match (&from.location, holder) {
        (Location::On(_), Some(holder)) => holder.fleet_is_read,
        (Location::NotRunning, _) => true,
        _ => false,
    };
    let standing = standing(from, computers, seen_failures.get(&from.fonso).copied());
    HomeRow {
        fonso: from.fonso.clone(),
        name: who.name.clone(),
        tag: who.tag.clone(),
        labels: who.labels.clone(),
        project: (who.project.clone()).or_else(|| facts.and_then(|facts| facts.project.clone())),
        face: faces.of(&from.fonso, FaceIn::Home),
        mood: match &standing {
            Standing::Failed { .. } => Mood::Neutral,
            _ => mood(from, computers, real),
        },
        badge: from.badge,
        quiet: facts.and_then(|facts| facts.quiet),
        standing,
        speech: match facts {
            Some(facts) => facts.speech.clone(),
            None if has_said => Speech::NothingPosted,
            None => Speech::NotReadYet,
        },
        lanes: match facts {
            Some(facts) => facts.lanes.clone(),
            None if has_said => Lanes::NoBoard,
            None => Lanes::NotReadYet,
        },
        computer: holder
            .filter(|_| computers.are_several())
            .map(|its| its.name.clone()),
        on: holder.and(match &from.location {
            Location::On(computer) => Some(computer.clone()),
            _ => None,
        }),
        reach: holder.map(|holder| holder.reach),
        unreadable_parts: facts
            .map(|facts| facts.unreadable_parts.clone())
            .unwrap_or_default(),
        unsent: unsent.get(&from.fonso).copied(),
    }
}

/// The first line that applies counts, so the order here is the rule.
pub(crate) fn standing(
    from: &FonsoRow<Facts>,
    computers: &Computers<'_>,
    seen_failure: Option<Millis>,
) -> Standing {
    let holder = match &from.location {
        Location::On(computer) => computers.find(computer),
        _ => None,
    };
    match holder.map(|holder| holder.reach) {
        Some(Reach::Refused { last_answer } | Reach::NotPaired { last_answer }) => {
            return Standing::Refused { last_answer };
        }
        Some(Reach::TooOld { older, last_answer }) => {
            return Standing::TooOld { older, last_answer };
        }
        Some(Reach::Silent { last_answer, .. }) => return Standing::NotAnswering { last_answer },
        Some(Reach::Connecting { last_answer }) => return Standing::Connecting { last_answer },
        Some(Reach::Updating) => return Standing::Updating,
        Some(Reach::Answering) | None => {}
    }
    if from.location == Location::Archived {
        return Standing::Archived;
    }
    // What the disk has kept of a computer that answers is old. Its answer about this is a moment away.
    let is_new = holder.is_none_or(|holder| holder.fleet_is_new);
    let run = from.run.as_ref().filter(|_| is_new);
    let facts = run.map(|run| &*run.carry);
    if let Some((harness, stuck)) = facts.and_then(|facts| facts.switch.as_ref()) {
        let program = Program::named(harness);
        return if *stuck {
            Standing::SwitchStuck { program }
        } else {
            Standing::SwitchingTo { program }
        };
    }
    if let Some(Move { to, waiting, .. }) = from.place.as_ref().and_then(|place| place.as_deref()) {
        return Standing::MovingTo {
            computer: computers.target(to),
            waiting: *waiting,
        };
    }
    match &from.location {
        Location::Elsewhere { name, not_paired } => Standing::Elsewhere {
            name: name.as_deref().map(Into::into),
            not_paired: *not_paired,
        },
        Location::Unknown | Location::Archived => Standing::Unknown,
        Location::On(_) if !is_new => Standing::NotReadYet,
        Location::On(_) | Location::NotRunning => match (run, facts) {
            (Some(run), Some(facts)) => doing(run, facts, &from.location, seen_failure),
            _ => Standing::NotRunning { ended_at: None },
        },
    }
}

/// What a Fonso does by the word of its computer.
fn doing(
    run: &RunRow<Arc<RunFacts>>,
    facts: &RunFacts,
    location: &Location,
    seen_failure: Option<Millis>,
) -> Standing {
    if !facts.readable {
        return Standing::Unreadable;
    }
    if !run.running {
        return match facts.released {
            Some(released) if released.moved => Standing::MovedAway { at: released.at },
            released => Standing::NotRunning {
                ended_at: (released.filter(|released| released.confirmed))
                    .map(|released| released.at),
            },
        };
    }
    if let Some(held) = &facts.held {
        let on = match location {
            Location::On(computer) => Some(computer),
            _ => None,
        };
        let card = on
            .zip(held.card.as_ref())
            .map(|(computer, id)| ApprovalKey {
                computer: computer.clone(),
                id: (&**id).into(),
            });
        return Standing::Held {
            why: held.why,
            says: held.says.clone(),
            card,
        };
    }
    let working = matches!(
        (facts.at_work, run.board),
        (AtWork::Busy, _) | (AtWork::CantTell, Some(BoardState::Working))
    );
    if !working && let Some(at) = facts.last_failed {
        if seen_failure.is_none_or(|seen| at > seen) {
            return Standing::Failed { at };
        }
        let since = match facts.at_work {
            AtWork::Idle(since) => since,
            _ => None,
        };
        return Standing::Idle { since };
    }
    match (facts.at_work, run.board) {
        (AtWork::Busy, _) => Standing::Working,
        (AtWork::Idle(since), _) => Standing::Idle { since },
        (AtWork::CantTell, Some(BoardState::Working)) => Standing::Working,
        (AtWork::CantTell, Some(BoardState::Blocked)) => Standing::Blocked,
        (AtWork::CantTell, _) => Standing::Idle { since: None },
    }
}

/// As in [`standing`], the first that applies counts.
pub(crate) fn mood(from: &FonsoRow<Facts>, computers: &Computers<'_>, real: Millis) -> Mood {
    let holder = match &from.location {
        Location::On(computer) => computers.find(computer),
        _ => None,
    };
    let says_it_now =
        holder.is_some_and(|holder| holder.reach == Reach::Answering && holder.fleet_is_new);
    let facts = from.run.as_ref().map(|run| &*run.carry);
    let is_held = facts.is_some_and(|facts| facts.held.is_some());
    let is_busy =
        (from.run.as_ref()).is_some_and(|run| run.running && run.carry.at_work == AtWork::Busy);
    if is_busy && says_it_now && !is_held {
        return Mood::Working;
    }
    if from.badge.waiting > 0 {
        return Mood::Waiting;
    }
    if gets_sleepy_at(from).is_some_and(|at| real >= at) {
        return Mood::Sleepy;
    }
    if is_held && says_it_now {
        return Mood::Blocked;
    }
    if let Some(Lanes::Listed { lanes, .. }) = facts.map(|facts| &facts.lanes)
        && lanes.iter().all(|lane| lane.active == 0)
        && lanes.iter().any(|lane| lane.waiting_for_others > 0)
    {
        return Mood::Blocked;
    }
    Mood::Neutral
}

/// When a Fonso begins to look sleepy without anything happening.
pub(crate) fn gets_sleepy_at(from: &FonsoRow<Facts>) -> Option<Millis> {
    match from.run.as_ref()?.carry.at_work {
        AtWork::Idle(since) => Some(since?.saturating_add(SLEEPY_AFTER)),
        AtWork::Busy | AtWork::CantTell => None,
    }
}
