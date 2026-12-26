//! What can be kept up to date, and with which calls.

use crate::events::ComputerId;

/// A Fonso, for the things that are about one. The caller gives out the numbers and never uses one again for another
/// Fonso. The keeper needs no more than to tell them apart, and an id doesn't belong in a record of what was watched.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FonsoNumber(pub u32);

/// The same for a room.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RoomNumber(pub u32);

/// Something of one computer that can be kept up to date.
///
/// What the keeper knows about a thing stands in one line of the table in `Thing::how`. A new thing is a new line
/// there. When none of the kinds of lines fits, think twice: a rule for one thing alone is what this crate avoids.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Thing {
    /// The questions that wait for the person.
    Questions,
    /// The approvals that wait for the person.
    Approvals,
    /// What each Fonso does. Its watch brings all rows by itself, so it's read only while the watch rests.
    Fleet,
    /// The Fonsos' names, pictures and labels.
    Names,
    /// Which computer each Fonso is on.
    Places,
    /// Whether the computer has accepted this phone's proof that it runs the real app.
    OwnProof,
    /// The keys that the computer signs its alerts with. They are read only while the phone may show notifications, see
    /// [`Event::Alerts`](crate::Event::Alerts), and while the app is in front.
    ///
    /// Once in each session, also when the computer refuses. When it has refused to hear that the phone has the keys,
    /// because it has others by now, the caller says [`Event::MustRead`](crate::Event::MustRead). That leads to one more
    /// reading in this session, and never to a second one.
    SenderKeys,
    /// The board of a Fonso whose page is shown. A notice names the version that the computer has now. When the caller
    /// holds that one, it says [`Event::NothingNew`](crate::Event::NothingNew), and nothing is read.
    Board(FonsoNumber),
    /// The board of a Fonso whose page is likely to be the next one. It has no watch and is read once. The caller asks for
    /// it only when it knows that the board has changed, and takes it from its list when the answer is there.
    NextBoard(FonsoNumber),
    /// The history of a Fonso whose page is shown. Nothing on it is urgent and it has no watch: it's read when the page opens
    /// and then once a minute. When the caller knows of something new, it says [`Event::MustRead`](crate::Event::MustRead).
    Details(FonsoNumber),
    /// A room that is shown.
    ///
    /// Only the caller knows from where it can be watched, and there may be no such place until something was read. It says
    /// so with [`Event::NothingToWatch`](crate::Event::NothingToWatch), and later with
    /// [`Event::WatchAnew`](crate::Event::WatchAnew). It also knows what is missing, and asks for that with
    /// [`Event::MustRead`](crate::Event::MustRead): what follows from an answer is the next page of the same reading.
    Room(RoomNumber),
    /// What the Fonsos, programs and automations may do without asking. It has no watch: it's read while its page is shown, and
    /// then every half minute. When the caller needs it at once, it says [`Event::MustRead`](crate::Event::MustRead).
    Permissions,
    /// The list of rooms. It comes last, because on the first page that a person sees it's no more than a dot: its watch is
    /// opened after all others.
    Rooms,
}

/// How urgent a thing is. The first is the most urgent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rank {
    /// The person looks at the place where it will appear.
    OnScreen,
    /// It waits for the person: questions and approvals.
    ForThePerson,
    /// What the Fonsos do.
    Fleet,
    /// Names and places.
    Names,
    /// Everything else that somebody may look at.
    Rest,
    /// What no page ever shows.
    Unseen,
}

/// One line of the caller's list: a thing that a screen needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wanted {
    /// The computer it's kept up to date from.
    pub computer: ComputerId,
    /// The thing.
    pub thing: Thing,
    /// How urgent the screen makes it. It can only raise the thing's own rank.
    pub rank: Rank,
}

/// One line of the table.
#[derive(Clone, Copy, Debug)]
pub(crate) struct How {
    /// The rank it has by itself.
    pub rank: Rank,
    pub stays: Stays,
    pub watch: Notices,
    pub reading: Readings,
    /// It's of use only while the phone may show notifications, and nobody waits for it. So no reading of it begins
    /// otherwise, or while the app isn't in front.
    pub for_alerts: bool,
}

/// How long a thing is kept up to date.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stays {
    /// From every paired computer, whether or not a screen needs it.
    Always,
    /// While a screen needs it, and a little longer, so that going back and forth between two pages costs nothing.
    WhileShown,
}

/// What the notices of a thing's watch are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Notices {
    /// It has no watch.
    None,
    /// They only say that something has changed. What it is has to be read.
    Hints,
    /// They bring what has changed. The caller says when that isn't enough.
    Content,
}

/// When a thing is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Readings {
    /// From time to time while its watch rests, and never otherwise. The watch brings everything, so while there is one,
    /// "read it anew" means "open the watch from nothing".
    WhileTheWatchRests,
    /// When a hint or the caller asks for it, and from time to time while its watch rests.
    WhenAsked,
    /// When the caller asks for it, and from time to time while its watch rests, like [`WhenAsked`](Self::WhenAsked). But one
    /// needn't keep its distance from the last: each asks for something that the last one hasn't brought, and the person
    /// scrolls towards it.
    OneByOne,
    /// At once when a screen needs it, then once a minute, and when the caller asks. None begins any more as soon as no
    /// screen needs it.
    NowAndThen,
    /// Once in each session, and again when it has failed or was refused for the moment.
    EachSession,
    /// Once in each session, and that's enough when the computer has refused it. Once more when the caller asks for it.
    OnceAndOnceMore,
    /// At once when a screen needs it and in each new session, then every half minute, and at once when the caller asks. None
    /// begins any more as soon as no screen needs it.
    ///
    /// The person looks at it, so no refusal ends the readings for good, and the caller needn't wait for the pause after a
    /// failure: it asks because the person has tapped something.
    WhileShown,
}

/// The things that are wanted from every paired computer.
pub(crate) const ALWAYS: [Thing; 8] = [
    Thing::Questions,
    Thing::Approvals,
    Thing::Fleet,
    Thing::Names,
    Thing::Places,
    Thing::OwnProof,
    Thing::SenderKeys,
    Thing::Rooms,
];

/// What says in which chat a Fonso is.
pub(crate) const WHERE_FONSOS_ARE: [Thing; 2] = [Thing::Fleet, Thing::Places];

impl Thing {
    /// The table.
    pub(crate) fn how(self) -> How {
        use {Notices as N, Readings as R, Stays as S};
        let (rank, stays, watch, reading) = match self {
            Thing::Questions => (Rank::ForThePerson, S::Always, N::Content, R::WhenAsked),
            Thing::Approvals => (Rank::ForThePerson, S::Always, N::Content, R::WhenAsked),
            Thing::Fleet => (Rank::Fleet, S::Always, N::Content, R::WhileTheWatchRests),
            Thing::Names => (Rank::Names, S::Always, N::Hints, R::WhenAsked),
            Thing::Places => (Rank::Names, S::Always, N::Hints, R::WhenAsked),
            Thing::OwnProof => (Rank::Rest, S::Always, N::None, R::EachSession),
            Thing::SenderKeys => (Rank::Unseen, S::Always, N::None, R::OnceAndOnceMore),
            Thing::Board(_) => (Rank::Rest, S::WhileShown, N::Hints, R::WhenAsked),
            Thing::NextBoard(_) => (Rank::Rest, S::WhileShown, N::None, R::EachSession),
            Thing::Details(_) => (Rank::Rest, S::WhileShown, N::None, R::NowAndThen),
            Thing::Room(_) => (Rank::Rest, S::WhileShown, N::Content, R::OneByOne),
            Thing::Permissions => (Rank::Rest, S::WhileShown, N::None, R::WhileShown),
            Thing::Rooms => (Rank::Rest, S::Always, N::Content, R::WhenAsked),
        };
        How {
            rank,
            stays,
            watch,
            reading,
            for_alerts: self == Thing::SenderKeys,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_things_that_stay_always_are_all_named() {
        for thing in ALWAYS {
            assert_eq!(thing.how().stays, Stays::Always, "{thing:?}");
        }
        let one = FonsoNumber(0);
        let others = [
            Thing::Board(one),
            Thing::NextBoard(one),
            Thing::Details(one),
            Thing::Room(RoomNumber(0)),
            Thing::Permissions,
        ];
        for thing in others {
            assert_ne!(thing.how().stays, Stays::Always, "{thing:?}");
        }
    }

    /// The watches are opened in the order of the things.
    #[test]
    fn the_list_of_rooms_comes_after_everything_else() {
        assert_eq!(ALWAYS.iter().max(), Some(&Thing::Rooms));
    }
}
