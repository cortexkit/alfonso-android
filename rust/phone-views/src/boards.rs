//! The boards that the phone holds: whose they are, from which computer, and until when each was surely so.
//!
//! A person looks at a board for two seconds and believes it. So a copy only counts as current while three things hold:
//! it came from the computer that has the Fonso now, a watch on that computer stands, and the last word of this watch named
//! exactly this version. In every other case the page says until when it was so.

use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    mem,
    sync::Arc,
};

use phone_board::{Board, Reading, Told, read_board, read_versions};
use phone_merge::{ComputerKey, FonsoId, Millis};

use crate::{
    disk::Pace,
    fonso::{BoardState, BoardTrouble},
    input::{BoardAsked, BoardNews, BoardSaid, BoardSeen, KeptBoard, Now, StoreAction},
};

/// So many boards are kept, those whose pages were shown or that were read last. All of them come from the disk at each start and stay
/// in memory: whoever moves the dock sees twenty Fonsos in a second, and none of them waits for the storage. Few people have as many
/// Fonsos, and for those who do the start doesn't get slower and slower.
const KEPT: usize = 100;

/// A larger board isn't kept on the disk.
const LARGEST_ON_DISK: usize = 64 * 1024;

/// A reading that fails is news for the person only when nothing has come for so long. Most often the next try a moment
/// later brings the board, and a line that comes and goes makes the page look broken.
const FAILS_FOR: Millis = 10_000;

/// When a Fonso moves away, its computer may say that it knows no such board before the phone has heard of the move. So a
/// board that was there counts as gone only when the Fonso is still on this computer after so long. Until then the copy
/// stays, with its age.
const GONE_AFTER: Millis = 10_000;

/// Everything that is known of the boards.
#[derive(Default)]
pub(crate) struct Boards {
    all: BTreeMap<FonsoId, OneBoard>,
    /// Counts the boards that were shown or read. A higher number is later. The time of day can jump, so it wouldn't do.
    last_used: i64,
    /// These have to go from the disk.
    gone: Vec<FonsoId>,
    /// How many were read from their bytes for a page so far.
    read: u64,
}

/// One board, and what is known about it now.
#[derive(Default)]
struct OneBoard {
    copy: Option<Held>,
    /// The computer that has the Fonso now. Only its word counts.
    holder: Option<ComputerKey>,
    /// The computers on which a watch of this board stands and has said something. Beside the holder's it can be the one
    /// of a computer from which the Fonso has just moved away.
    watched: BTreeSet<ComputerKey>,
    /// Only a reading with a higher number than this brings what is so now.
    needed_after: Option<u64>,
    /// The number of the reading that the copy is from. An answer to an earlier one could bring an older state back.
    newest: u64,
    failing: Option<Failing>,
    /// The holder doesn't give the board to this phone.
    refused: bool,
    /// The last word of the watch was that there's nothing to read.
    in_vain: bool,
    /// Since when the computer that the copy is from says that it knows no such board, on the clock that only runs
    /// forward.
    gone_since: Option<Millis>,
    used: i64,
}

/// Readings fail, and nothing has come since.
#[derive(Clone, Copy)]
struct Failing {
    /// On the clock that only runs forward.
    since: Millis,
    /// Something came each time, or would have come, and this app can't take it.
    cant_be_read: bool,
}

/// What a computer said last about a board.
struct Held {
    computer: ComputerKey,
    what: What,
    version: Option<Arc<str>>,
    /// The time of day until which it was surely so. It can be older than the truth and is never newer.
    at: Millis,
    /// See [`BoardSeen::row`].
    row: Option<Millis>,
    /// The disk should have it.
    belongs_on_disk: bool,
    /// The body, until it's on the disk.
    unwritten: Option<Vec<u8>>,
    pace: Pace,
    /// What the disk has of it, if it has this Fonso's board at all.
    on_disk: Option<BoardSeen>,
}

enum What {
    /// The computer knows no board of this Fonso.
    NoBoard,
    Board(Board),
    /// As it came from the disk. Most boards are never looked at between two starts, so each is read when its page opens.
    Unread(Vec<u8>),
}

/// What the rest of the phone knows at the moment.
pub(crate) struct Around {
    /// The computer that has the Fonso.
    pub holder: Option<ComputerKey>,
    /// When the Fonso's board has last changed, by its row of the fleet.
    pub row: Option<Millis>,
    /// The number of the last reading begun anywhere.
    pub last: u64,
    pub now: Now,
}

/// What a page needs to know of a board beside its lanes.
pub(crate) struct Stands {
    pub state: BoardState,
    /// The holder's watch says that the copy is right.
    pub is_confirmed: bool,
    pub at: Option<Millis>,
    pub trouble: Option<BoardTrouble>,
    /// When something here is different although nothing happens, on the clock that only runs forward.
    pub look_again_at: Option<Millis>,
}

/// The later of two moments, of which `new` is known to be no later than now. A moment in the future was written down
/// when the phone's clock was wrong.
fn later(old: Millis, new: Millis, now: Now) -> Millis {
    if old > now.real { new } else { old.max(new) }
}

impl OneBoard {
    /// The copy came from the computer that has the Fonso now.
    fn is_from(&self, computer: &ComputerKey) -> bool {
        (self.copy.as_ref()).is_some_and(|copy| copy.computer == *computer)
    }

    fn is_confirmed(&self) -> bool {
        self.needed_after.is_none()
            && (self.holder.as_ref())
                .is_some_and(|holder| self.watched.contains(holder) && self.is_from(holder))
    }

    /// The watch has surely stood until this moment, and so the board was as the copy until then.
    fn lived_until(&mut self, until: Option<Millis>) {
        if self.is_confirmed()
            && let (Some(copy), Some(until)) = (&mut self.copy, until)
        {
            copy.at = until;
        }
    }

    fn watch_is_over(&mut self, computer: &ComputerKey, until: Option<Millis>) {
        if self.holder.as_ref() == Some(computer) {
            self.lived_until(until);
        }
        self.watched.remove(computer);
    }

    fn fails(&mut self, cant_be_read: bool, now: Now) {
        let since = self.failing.map_or(now.steady, |failing| failing.since);
        self.failing = Some(Failing {
            since,
            cant_be_read,
        });
    }

    /// The holder has said what is so. `newest` is the number of the reading, or that of the last one begun when it was a
    /// notice.
    fn is_right(&mut self, newest: u64) {
        self.newest = newest;
        if self.needed_after.is_some_and(|after| after < newest) {
            self.needed_after = None;
        }
        self.failing = None;
        self.refused = false;
        self.in_vain = false;
        self.gone_since = None;
    }

    /// The holder has a Fonso without a board.
    fn has_none(&mut self, at: Millis, row: Option<Millis>, last: u64) {
        let on_disk = self.copy.take().and_then(|copy| copy.on_disk);
        self.copy = self.holder.clone().map(|computer| Held {
            computer,
            what: What::NoBoard,
            version: None,
            at,
            row,
            belongs_on_disk: false,
            unwritten: None,
            pace: Pace::default(),
            on_disk,
        });
        self.needed_after = None;
        self.is_right(last);
    }

    /// See [`GONE_AFTER`]. Says when to look again.
    fn look_whether_it_is_gone(&mut self, now: Now) -> Option<Millis> {
        let at = self.gone_since?.saturating_add(GONE_AFTER);
        if at > now.steady {
            return Some(at);
        }
        let row = self.copy.as_ref().and_then(|copy| copy.row);
        self.has_none(now.real, row, self.newest);
        None
    }

    /// Takes in a notice of the holder's watch. Says also whether the copy is another one now.
    fn notice(
        &mut self,
        fonso: &FonsoId,
        (opened_at, lived_until): (Millis, Option<Millis>),
        body: &[u8],
        around: &Around,
    ) -> (BoardSaid, bool) {
        self.lived_until(lived_until);
        let told = match read_versions(body, fonso) {
            Ok(told) => told,
            Err(why) => {
                self.needed_after = Some(around.last);
                return (BoardSaid::Unreadable(why.reason().to_owned()), false);
            }
        };
        let is_its_own = (around.holder.as_ref()).is_some_and(|holder| self.is_from(holder));
        match told {
            Told::Version(version)
                if is_its_own && self.version().is_some_and(|held| *held == version) =>
            {
                if let Some(copy) = &mut self.copy {
                    // The watch was opened before the computer looked, so at that moment or later it was so.
                    copy.at = later(copy.at, opened_at, around.now);
                    copy.row = around.row;
                }
                self.needed_after = None;
                self.is_right(around.last);
                (BoardSaid::Right, false)
            }
            Told::NoBoard if self.has_board() => {
                // A computer to which a Fonso has just moved may not know it yet, and the one it comes from may know it no
                // longer. That is no reason to say that there is no board, so the last one stays, with its age.
                self.needed_after = Some(around.last);
                self.newest = around.last;
                self.in_vain = true;
                self.failing = None;
                self.refused = false;
                if is_its_own {
                    self.gone_since.get_or_insert(around.now.steady);
                }
                (BoardSaid::Right, false)
            }
            Told::NoBoard => {
                self.has_none(opened_at, around.row, around.last);
                (BoardSaid::Right, true)
            }
            Told::Refused => {
                self.needed_after = Some(around.last);
                self.newest = around.last;
                self.in_vain = true;
                self.refused = true;
                self.failing = None;
                (BoardSaid::Right, false)
            }
            Told::Version(_) | Told::Nothing => {
                self.needed_after = Some(around.last);
                self.in_vain = false;
                self.refused = false;
                self.gone_since = None;
                (BoardSaid::MustBeRead, false)
            }
        }
    }

    /// Takes in an answer of the holder. Says also whether the copy is another one now.
    fn answer(
        &mut self,
        fonso: &FonsoId,
        asked: &BoardAsked,
        body: Vec<u8>,
        computer: &ComputerKey,
        now: Now,
    ) -> Result<bool, String> {
        let reading = read_board(&body).map_err(|why| why.reason().to_owned())?;
        let board = match reading {
            Reading::Unchanged { version } => {
                let repeats = version.is_none() || version == asked.version;
                if repeats && self.is_still(asked.version.as_ref(), computer, asked, now) {
                    return Ok(false);
                }
                return Err("unchanged, although that isn't the board that is held".to_owned());
            }
            Reading::Board(board) => board,
        };
        if board.fonso().is_some_and(|its| its != fonso) {
            return Err("the board of another Fonso".to_owned());
        }
        let version: Option<Arc<str>> = board.version().map(Into::into);
        if self.is_still(version.as_ref(), computer, asked, now) {
            return Ok(false);
        }
        let old = self.copy.take();
        let on_disk = old.as_ref().and_then(|copy| copy.on_disk);
        let fits = body.len() <= LARGEST_ON_DISK;
        let mut pace = old.map(|copy| copy.pace).unwrap_or_default();
        pace.touch();
        self.copy = Some(Held {
            computer: computer.clone(),
            what: What::Board(board),
            version,
            at: asked.at,
            row: asked.row,
            belongs_on_disk: fits,
            unwritten: fits.then_some(body),
            pace,
            on_disk,
        });
        Ok(true)
    }

    fn has_board(&self) -> bool {
        let what = self.copy.as_ref().map(|copy| &copy.what);
        what.is_some_and(|what| !matches!(what, What::NoBoard))
    }

    fn version(&self) -> Option<&Arc<str>> {
        self.copy.as_ref()?.version.as_ref()
    }

    /// Whether the copy is the board of this computer with this version. If so, the reading has found it to be right.
    fn is_still(
        &mut self,
        version: Option<&Arc<str>>,
        computer: &ComputerKey,
        asked: &BoardAsked,
        now: Now,
    ) -> bool {
        let is_still = version.is_some() && self.version() == version && self.is_from(computer);
        if is_still && let Some(copy) = &mut self.copy {
            copy.at = later(copy.at, asked.at, now);
            copy.row = asked.row;
        }
        is_still
    }

    fn trouble(&self, now: Now) -> (Option<BoardTrouble>, Option<Millis>) {
        if self.refused {
            return (Some(BoardTrouble::NotOffered), None);
        }
        let Some(failing) = self.failing else {
            return (None, None);
        };
        let at = failing.since.saturating_add(FAILS_FOR);
        if at > now.steady {
            return (None, Some(at));
        }
        let trouble = if failing.cant_be_read {
            BoardTrouble::CantBeRead
        } else {
            BoardTrouble::Fails
        };
        (Some(trouble), None)
    }
}

impl Held {
    fn seen(&self, used: i64) -> BoardSeen {
        BoardSeen {
            at: self.at,
            row: self.row,
            used,
        }
    }
}

impl Boards {
    fn one(&mut self, fonso: &FonsoId, holder: Option<ComputerKey>) -> &mut OneBoard {
        self.all.entry(fonso.clone()).or_insert_with(|| OneBoard {
            holder,
            ..OneBoard::default()
        })
    }

    fn use_it(&mut self, fonso: &FonsoId) {
        self.last_used += 1;
        if let Some(one) = self.all.get_mut(fonso) {
            one.used = self.last_used;
        }
    }

    /// Takes in a board from the disk. One that a computer has sent since is newer.
    pub(crate) fn restore(&mut self, kept: KeptBoard, holder: Option<ComputerKey>) {
        let KeptBoard {
            computer,
            fonso,
            version,
            body,
            seen,
        } = kept;
        let one = self.one(&fonso, holder);
        if one.copy.is_some() {
            return;
        }
        one.used = seen.used;
        one.copy = Some(Held {
            computer,
            what: What::Unread(body),
            version: version.map(Into::into),
            at: seen.at,
            row: seen.row,
            belongs_on_disk: true,
            unwritten: None,
            pace: Pace::default(),
            on_disk: Some(seen),
        });
        self.last_used = self.last_used.max(seen.used);
    }

    /// A board on the disk that nobody needs any more.
    pub(crate) fn drop_kept(&mut self, fonso: FonsoId) {
        self.gone.push(fonso);
    }

    /// The page of this Fonso is shown from now on. `rests` says that somebody looks at it: one that only goes by with the dock doesn't
    /// count as used.
    pub(crate) fn show(&mut self, fonso: &FonsoId, holder: Option<ComputerKey>, rests: bool) {
        let one = self.one(fonso, holder);
        // Whatever failed while nobody looked, the ten seconds are those of the person.
        one.failing = None;
        if one.watched.is_empty() {
            // A new watch says anew whether there is a board.
            one.gone_since = None;
        }
        if rests {
            self.use_it(fonso);
        }
    }

    /// See [`Views::boards_read`](crate::Views::boards_read).
    pub(crate) fn read(&self) -> u64 {
        self.read
    }

    /// Names a reading that begins now.
    pub(crate) fn begin(
        &mut self,
        fonso: &FonsoId,
        computer: &ComputerKey,
        number: u64,
        around: &Around,
    ) -> BoardAsked {
        let copy = self.all.get(fonso).and_then(|one| one.copy.as_ref());
        // A version of another computer means nothing to this one.
        let copy = copy.filter(|copy| copy.computer == *computer);
        BoardAsked {
            number,
            version: copy.and_then(|copy| copy.version.clone()),
            at: around.now.real,
            row: around.row,
        }
    }

    /// Takes in what has happened to one board. Says also whether the copy is another one now.
    pub(crate) fn take(
        &mut self,
        computer: &ComputerKey,
        fonso: &FonsoId,
        news: BoardNews,
        around: &Around,
    ) -> (Option<BoardSaid>, bool) {
        let one = self.one(fonso, around.holder.clone());
        let is_holder = around.holder.as_ref() == Some(computer);
        match news {
            BoardNews::Notice {
                opened_at,
                lived_until,
                body,
            } => {
                let (said, changed) = if is_holder {
                    one.notice(fonso, (opened_at, lived_until), &body, around)
                } else {
                    // Should the Fonso come back to this computer, everything is asked anew, see `set_holders`.
                    (BoardSaid::Right, false)
                };
                one.watched.insert(computer.clone());
                (Some(said), changed)
            }
            BoardNews::Answer { asked, body } => {
                if !is_holder || asked.number <= one.newest {
                    return (Some(BoardSaid::Right), false);
                }
                match one.answer(fonso, &asked, body, computer, around.now) {
                    Ok(changed) => {
                        one.is_right(asked.number);
                        self.use_it(fonso);
                        (Some(BoardSaid::Right), changed)
                    }
                    Err(why) => {
                        one.fails(true, around.now);
                        (Some(BoardSaid::Unreadable(why)), false)
                    }
                }
            }
            BoardNews::Failed | BoardNews::TooLarge => {
                if is_holder {
                    one.fails(news == BoardNews::TooLarge, around.now);
                }
                (None, false)
            }
            BoardNews::NotOffered => {
                one.refused |= is_holder;
                (None, false)
            }
            BoardNews::Stands { lived_until } => {
                if is_holder {
                    one.lived_until(Some(lived_until));
                }
                (None, false)
            }
            BoardNews::Over { lived_until } => {
                one.watch_is_over(computer, lived_until);
                (None, false)
            }
        }
    }

    /// The session with this computer is over, and every watch in it. That isn't a reading that fails: the page says that
    /// the computer doesn't answer.
    pub(crate) fn session_is_over(&mut self, computer: &ComputerKey, lived_until: Option<Millis>) {
        for one in self.all.values_mut() {
            one.watch_is_over(computer, lived_until);
            if one.holder.as_ref() == Some(computer) {
                one.failing = None;
            }
        }
    }

    /// Notes which computer has each Fonso now. Whatever was said before about the board of one that has moved has to be
    /// said anew, also when it comes back: notices of a computer that hasn't the Fonso don't count.
    pub(crate) fn set_holders<'a>(
        &mut self,
        fonsos: impl Iterator<Item = (&'a FonsoId, Option<&'a ComputerKey>)>,
        last: u64,
    ) {
        // There can be many more Fonsos than boards, so the list is walked once and not once for each board.
        let holders: BTreeMap<&FonsoId, Option<&ComputerKey>> = fonsos
            .filter(|(fonso, _)| self.all.contains_key(*fonso))
            .collect();
        for (fonso, one) in &mut self.all {
            let holder = holders.get(fonso).copied().flatten().cloned();
            if one.holder != holder {
                one.holder = holder;
                one.needed_after = Some(last);
                one.failing = None;
                one.refused = false;
                one.in_vain = false;
                one.gone_since = None;
            }
        }
    }

    /// Forgets what this computer said, because it isn't paired any more.
    pub(crate) fn forget_computer(&mut self, computer: &ComputerKey) {
        for (fonso, one) in &mut self.all {
            one.watched.remove(computer);
            if one.is_from(computer) {
                forget(fonso, one, &mut self.gone);
            }
        }
    }

    /// Forgets the boards of all Fonsos but these.
    pub(crate) fn keep_only(&mut self, known: &HashSet<&FonsoId>) {
        for (fonso, one) in &mut self.all {
            if !known.contains(fonso) {
                forget(fonso, one, &mut self.gone);
            }
        }
    }

    /// Lets go of what is too much. Never of the page that is shown, nor of a board that is still watched: its next
    /// notice would find nobody who knows what came before.
    pub(crate) fn tidy(&mut self, shown: Option<&FonsoId>) {
        let is_free =
            |fonso: &FonsoId, one: &OneBoard| Some(fonso) != shown && one.watched.is_empty();
        self.all
            .retain(|fonso, one| one.copy.is_some() || !is_free(fonso, one));
        while self.all.values().filter(|one| one.copy.is_some()).count() > KEPT {
            let free = self.all.iter().filter(|(fonso, one)| is_free(fonso, one));
            let Some(oldest) = free.min_by_key(|(_, one)| one.used) else {
                break;
            };
            let oldest = oldest.0.clone();
            if let Some(mut one) = self.all.remove(&oldest) {
                forget(&oldest, &mut one, &mut self.gone);
            }
        }
    }

    /// The board of a page, and what is known about it.
    ///
    /// A board from the disk is read here for the first time. One that can't be read is as good as not there.
    pub(crate) fn look(&mut self, fonso: &FonsoId, now: Now) -> Stands {
        let Some(one) = self.all.get_mut(fonso) else {
            return Stands {
                state: BoardState::NotReadYet,
                is_confirmed: false,
                at: None,
                trouble: None,
                look_again_at: None,
            };
        };
        if let Some(copy) = &mut one.copy
            && let What::Unread(body) = &copy.what
        {
            self.read += 1;
            match read_board(body) {
                Ok(Reading::Board(board)) => copy.what = What::Board(board),
                _ => forget(fonso, one, &mut self.gone),
            }
        }
        let gone_at = one.look_whether_it_is_gone(now);
        let (trouble, trouble_at) = one.trouble(now);
        Stands {
            state: match one.copy.as_ref().map(|copy| &copy.what) {
                None => BoardState::NotReadYet,
                Some(What::NoBoard) => BoardState::NoBoard,
                Some(What::Board(_) | What::Unread(_)) => BoardState::Board,
            },
            is_confirmed: one.is_confirmed(),
            at: one.copy.as_ref().map(|copy| copy.at),
            trouble,
            look_again_at: trouble_at.into_iter().chain(gone_at).min(),
        }
    }

    /// The board that is held of a Fonso, after [`look`](Self::look) has read it.
    pub(crate) fn board(&self, fonso: &FonsoId) -> Option<&Board> {
        match &self.all.get(fonso)?.copy.as_ref()?.what {
            What::Board(board) => Some(board),
            What::NoBoard | What::Unread(_) => None,
        }
    }

    /// Whether a watch of the holder stands and has said something, and still the copy isn't known to be right.
    pub(crate) fn must_be_read(&self, fonso: &FonsoId) -> bool {
        self.all.get(fonso).is_some_and(|one| {
            let is_watched = |holder| one.watched.contains(holder);
            one.holder.as_ref().is_some_and(is_watched) && !one.is_confirmed() && !one.in_vain
        })
    }

    /// Whether the board has changed since the phone has read it, by the word of the fleet's row. Two numbers of one
    /// computer are compared, never its clock with the phone's.
    pub(crate) fn has_changed(&self, fonso: &FonsoId, row: Option<Millis>) -> bool {
        let copy = self.all.get(fonso).and_then(|one| one.copy.as_ref());
        row.is_some() && copy.is_none_or(|copy| copy.row != row)
    }

    /// Hands out what has to be written now. `leaving` leaves nothing behind.
    ///
    /// How long a board was right moves on with each page that is opened. That alone is written only when the app leaves
    /// the front: if the app ends without it, the moment on the disk is older than the truth, and that's allowed.
    pub(crate) fn write(&mut self, now: Now, leaving: bool, store: &mut Vec<StoreAction>) {
        store.extend(
            mem::take(&mut self.gone)
                .into_iter()
                .map(StoreAction::ForgetBoard),
        );
        for (fonso, one) in &mut self.all {
            let Some(copy) = &mut one.copy else {
                continue;
            };
            let seen = copy.seen(one.used);
            if copy.on_disk.is_some() && !copy.belongs_on_disk {
                // It would come back at the next start, older than the board that the person has seen by then.
                copy.on_disk = None;
                store.push(StoreAction::ForgetBoard(fonso.clone()));
            } else if copy.unwritten.is_some() {
                if copy.pace.write(now.steady, leaving)
                    && let Some(body) = copy.unwritten.take()
                {
                    copy.on_disk = Some(seen);
                    store.push(StoreAction::Board(KeptBoard {
                        computer: copy.computer.clone(),
                        fonso: fonso.clone(),
                        version: copy.version.as_deref().map(str::to_owned),
                        body,
                        seen,
                    }));
                }
            } else if leaving && copy.on_disk.is_some_and(|on_disk| on_disk != seen) {
                copy.on_disk = Some(seen);
                store.push(StoreAction::BoardSeen {
                    computer: copy.computer.clone(),
                    fonso: fonso.clone(),
                    seen,
                });
            }
        }
    }

    /// When the next board has to be written, on the clock that only runs forward.
    pub(crate) fn writes_at(&self) -> impl Iterator<Item = Millis> {
        let copies = self.all.values().filter_map(|one| one.copy.as_ref());
        let copies = copies.filter(|copy| copy.unwritten.is_some());
        copies.filter_map(|copy| copy.pace.due_at())
    }
}

/// Lets go of the copy, on the disk as well.
fn forget(fonso: &FonsoId, one: &mut OneBoard, gone: &mut Vec<FonsoId>) {
    if let Some(copy) = one.copy.take()
        && copy.on_disk.is_some()
    {
        gone.push(fonso.clone());
    }
}
