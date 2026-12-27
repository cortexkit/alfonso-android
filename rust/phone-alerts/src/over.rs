//! Which notifications are about something that a computer's list doesn't have any more, or that was read on this phone or elsewhere.

use phone_merge::{ApprovalId, ApprovalKey, ComputerKey, FonsoId, Millis, QuestionId, RoomId};
use phone_store::{AlertStore, Error};

use crate::Gone;
use crate::target::{Target, Ticket};

/// What a computer's list says now.
#[derive(Clone, Copy)]
pub struct List<'a> {
    /// The computer whose list it is.
    pub computer: &'a ComputerKey,
    /// The last moment at which the list was known to be right, on the clock of [`Now::steady`](crate::Now::steady): when
    /// it was asked for, or, if that was later, when its watch named something. **It may be too early, and never too late.**
    /// A notice can have waited in the phone while Android had stopped the app, and says nothing about the time since the
    /// app last surely ran.
    ///
    /// `None` when it isn't certain that the whole list is here: the computer hasn't answered, only a part of the pages has
    /// come, or the list has a row whose id can't be read. After a reading that has failed, an earlier list still counts,
    /// with its own moment.
    pub right_at: Option<Millis>,
    /// What waits.
    pub waiting: Waiting<'a>,
}

/// Everything in a list that waits for the person, also what they have kept for later.
#[derive(Clone, Copy)]
pub enum Waiting<'a> {
    /// The questions. They move with their Fonso, so one list alone doesn't say whether a question is over.
    Questions {
        /// **All questions of the merged list,** from whichever computer: `phone-merge` knows when one that is on its way
        /// between two computers still counts.
        ids: &'a [QuestionId],
        /// A question of this computer may be on another one that hasn't been read since it came there. Then nothing is
        /// over. An alert doesn't say which Fonso has asked, so this is about the computer as a whole.
        may_have_moved: bool,
    },
    /// The approvals of this computer, each card with its round. A card without one can't be read, and counts in any round.
    Approvals(&'a [(ApprovalId, Option<u64>)]),
}

/// How far the person has read a room on this phone.
///
/// Unlike a [`List`] it has no moment and no computer. A post has the same number on every computer that has the room, and what
/// was read stays read: an alert about it that comes only afterwards has nothing new to say either.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoomRead {
    /// The room.
    pub room: RoomId,
    /// The number of the last post that was read. Everything before it counts as read.
    pub through: u64,
}

/// What a computer's list of notices has, for the notifications about notices. The person has just seen that list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeenNotices {
    /// The computer whose list it is.
    pub computer: ComputerKey,
    /// When the list was asked for, on the clock of [`Now::steady`](crate::Now::steady). **It may be too early, and never too late.**
    pub asked: Millis,
    /// The notices in it that don't wait for the person any more, because somebody has read them or they are settled.
    pub settled: Vec<i64>,
    /// The notices in it that wait, and those of which nobody can say it.
    pub waiting: Vec<i64>,
    /// A notice that has changed at this moment or later, by the computer's clock, would stand in the list. [`Millis::MIN`] when it's the
    /// whole list. `None` when a row in it can't be read: then nothing is over because it's missing.
    pub back_to: Option<Millis>,
}

/// An alert carries the moment at which it was sent, and the notice can be older than that: a computer that wasn't connected sends its alerts
/// later. So a notice counts as missing only in a list that reaches so much further back than its alert.
const LATE: Millis = 24 * 60 * 60 * 1_000;

pub(crate) fn of_seen_notices(store: &AlertStore, seen: &SeenNotices) -> Result<Vec<Gone>, Error> {
    let may_be_over = about(store, |target| match target {
        Target::Notice { computer, id } => computer == seen.computer && !seen.waiting.contains(&id),
        Target::Notices => true,
        _ => false,
    })?;
    let mut over = Vec::new();
    for gone in may_be_over {
        if seen.is_over(store, &gone.tag)? {
            over.push(gone);
        }
    }
    Ok(over)
}

impl SeenNotices {
    /// Whether this notification is over by the list. It's about a notice that doesn't wait in it, or about several of some computer.
    fn is_over(&self, store: &AlertStore, tag: &str) -> Result<bool, Error> {
        let Some(shown) = store.shown(tag)? else {
            return Ok(false);
        };
        // Something that began just when the list was asked for can be missing in it.
        if self.asked <= shown.arrived {
            return Ok(false);
        }
        let id = match Target::from_text(&shown.target) {
            // Its target doesn't say whose notices it sums up.
            Some(Target::Notices) => return Ok(shown.computer.as_ref() == Some(&self.computer)),
            Some(Target::Notice { id, .. }) => id,
            _ => return Ok(false),
        };
        if self.settled.contains(&id) {
            return Ok(true);
        }
        match self.back_to {
            None => Ok(false),
            Some(Millis::MIN) => Ok(true),
            Some(back_to) => {
                // The moment of the alert was noted under the name of its notification.
                let sent = store.newest(std::slice::from_ref(&self.computer), tag)?;
                Ok(sent.is_some_and(|sent| sent.saturating_sub(LATE) >= back_to))
            }
        }
    }
}

pub(crate) fn of_read_rooms(store: &AlertStore, read: &[RoomRead]) -> Result<Vec<Gone>, Error> {
    if !read.is_empty() {
        store.keep_rooms_read(read.iter().map(|read| (read.room.as_str(), read.through)))?;
    }
    about(store, |target| match target {
        Target::Room { id, post, .. } => {
            let mut read = read.iter();
            read.any(|read| read.room == id && post <= read.through)
        }
        _ => false,
    })
}

pub(crate) fn of_the_approval(
    store: &AlertStore,
    approval: &ApprovalKey,
) -> Result<Vec<Gone>, Error> {
    about(store, |target| match target {
        Target::Approval { computer, id, .. } => computer == approval.computer && id == approval.id,
        _ => false,
    })
}

pub(crate) fn of_unsent(store: &AlertStore, still: &[FonsoId]) -> Result<Vec<Gone>, Error> {
    about(store, |target| match target {
        Target::Chat { fonso } => !still.contains(&fonso),
        _ => false,
    })
}

/// All notifications whose tap opens such a thing.
fn about(store: &AlertStore, is_it: impl Fn(Target) -> bool) -> Result<Vec<Gone>, Error> {
    let shown = store.all_shown()?.into_iter();
    let gone = shown.filter(|(_, _, target)| Target::from_text(target).is_some_and(&is_it));
    let gone = gone.map(|(tag, ticket, _)| Gone {
        tag,
        ticket: Ticket(ticket),
    });
    Ok(gone.collect())
}

pub(crate) fn find<T: AsRef<str>>(
    store: &AlertStore,
    list: &List<'_>,
    on_screen: &[T],
) -> Result<Vec<Gone>, Error> {
    let Some(right_at) = list.right_at else {
        return Ok(Vec::new());
    };
    let mut gone = Vec::new();
    for tag in on_screen {
        let tag = tag.as_ref();
        // One without a record is a fixed text without a ticket, for example from a full phone. Nobody can say what it's
        // about.
        let Some(shown) = store.shown(tag)? else {
            continue;
        };
        // Something that began just when the list was asked for can be missing in it.
        if right_at <= shown.arrived {
            continue;
        }
        let is_over = match Target::from_text(&shown.target) {
            Some(target) => list.waiting.has_lost(&target, list.computer),
            None => false,
        };
        if is_over {
            gone.push(Gone {
                tag: tag.into(),
                ticket: Ticket(shown.ticket),
            });
        }
    }
    Ok(gone)
}

impl Waiting<'_> {
    /// Whether this is something that the list of this computer should have and doesn't. Everything that isn't a question or
    /// an approval stands in no list, and so does what couldn't be opened: its target is the bell.
    fn has_lost(&self, target: &Target, of: &ComputerKey) -> bool {
        match (self, target) {
            (
                Self::Questions {
                    ids,
                    may_have_moved,
                },
                Target::Question { computer, id },
            ) => computer == of && !may_have_moved && !ids.contains(id),
            (
                Self::Approvals(cards),
                Target::Approval {
                    computer,
                    id,
                    round,
                },
            ) => {
                let is_it = |(card, its): &(ApprovalId, Option<u64>)| {
                    card == id && its.is_none_or(|its| its == *round)
                };
                computer == of && !cards.iter().any(is_it)
            }
            _ => false,
        }
    }
}
