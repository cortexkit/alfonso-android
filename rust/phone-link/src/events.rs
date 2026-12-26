//! What goes in and what comes out.

use crate::things::{Thing, Wanted};
use crate::words::{Refusal, WatchEnd};

/// A moment or a span in milliseconds.
///
/// Moments come from a clock that goes on while the phone sleeps; on Android that is `CLOCK_BOOTTIME`. With one that
/// stands still, a wait of 30 seconds could last a night. Where the clock starts doesn't matter.
pub type Millis = i64;

/// A paired computer. The caller gives out the numbers and never uses one again for another computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ComputerId(pub u32);

/// A link to a computer, from [`Action::Connect`] to [`Action::Disconnect`]. Sessions come and go in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LinkId(pub(crate) u64);

/// A watch, from [`Action::OpenWatch`] to its end. Each opening has a number of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WatchId(pub(crate) u64);

/// A reading with all its pages, from [`Action::Read`] to its end. Each attempt has a number of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReadingId(pub(crate) u64);

/// Something that has happened.
///
/// An event about a link, a watch or a reading that is over changes nothing, so the caller needn't sort them out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// The computers that are paired now, all of them. One that isn't named any more is dropped at once.
    Paired(Vec<ComputerId>),
    /// Whether the phone belongs to an account. Until this is said, it doesn't.
    ///
    /// It doesn't mean that the account's service accepts the phone at this moment: at home, a phone without internet
    /// whose token has expired still reaches its computer. Without an account there is no link either.
    SignedIn(bool),
    /// What the screens need now, the whole list. The things that are always wanted needn't be in it, unless a screen
    /// makes one of them more urgent.
    Wanted(Vec<Wanted>),
    /// The link to this computer has to be made anew, because it knows this phone better than when the session began: they were
    /// paired once more, or a proof is there now that an open session doesn't have.
    ///
    /// A computer that had [refused](Self::LinkRefused) the phone is tried again. One that isn't connected just now, because
    /// the app is in the back, stays so.
    ConnectAnew(ComputerId),
    /// Whether the phone may show notifications, so that an alert of a computer is of any use. Until this is said, it may
    /// not. A computer that never hears of its keys sends no alerts.
    Alerts(bool),
    /// The app has come to the front.
    Front,
    /// The app has gone to the back.
    Back {
        /// The computers that are still needed, for example for a file on its way. Their links stay, or are made,
        /// until the next `Front` or `Back`. After the first half minute nothing is watched over them, and nothing is read but
        /// what `find` allows.
        keep: Vec<ComputerId>,
        /// Those of them that have to say where the Fonsos are, because something waits for a Fonso whose chat nobody knows. After
        /// the first half minute, [`Thing::Fleet`] and [`Thing::Places`] are read from them, each once in a session, whatever
        /// comes of it. [`Action::WereFound`] says when that's over.
        find: Vec<ComputerId>,
    },
    /// The phone has another network than before, or has one again.
    NetworkChanged,
    /// The phone has no network at all. A home network without internet is a network.
    NetworkGone,

    /// There is a session, and it's a new one: nothing of an earlier session goes on in it.
    SessionUp(LinkId),
    /// The session is gone, with every watch and reading in it. They aren't reported one by one: after a
    /// [`Failed`](Self::Failed) for each, nothing would be open any more at this moment, and a computer that was silent
    /// already would be called so ten seconds later.
    SessionDown(LinkId),
    /// The computer has announced that it restarts.
    ///
    /// To be said once for each restart, before or after the [`SessionDown`](Self::SessionDown) that it leads to, but
    /// never after the [`SessionUp`](Self::SessionUp) that follows. It's no sign of life.
    Restarting(LinkId),
    /// The check of this link has found its session alive. So the computer is there, which says nothing about its
    /// services.
    LinkAlive(LinkId),
    /// The computer has refused this phone for good.
    LinkRefused(LinkId),
    /// A reason the library knows for an open link that has no session. `None` takes back the previous reason.
    LinkAway(LinkId, Option<Away>),
    /// The phone slept, so the computer couldn't have been retried in that time.
    PhoneSlept,
    /// The computer and this app have no version of their protocol in common. The link goes on trying, so it's over with the next
    /// session.
    NoCommonVersion(LinkId, Older),
    /// The computer offers other operations than before.
    OperationsChanged(LinkId),

    /// A notice has come.
    Notice(WatchId),
    /// A notice has come, and it names exactly what the caller holds already. To be said instead of
    /// [`Notice`](Self::Notice).
    ///
    /// So nothing has to be read, whatever was owed. A reading that is under way is given up: it was asked for before this
    /// notice, and something can change and change back again. Its answer could be the state in between.
    NothingNew(WatchId),
    /// A notice has come that can't be read. So something has changed, and nobody knows what.
    UnreadableNotice(WatchId),
    /// The watch has ended or wasn't opened.
    WatchEnded(WatchId, WatchEnd),
    /// The caller has opened no watch, because it can't say yet from where. Nothing was sent. [`WatchAnew`](Self::WatchAnew)
    /// follows when it can, unless the session ends before.
    NothingToWatch(WatchId),
    /// The caller knows from where to watch this thing, and the watch that is open, if there is one, goes on from another place.
    /// That one is closed, and the next one is opened. A watch that rests for another reason goes on resting.
    WatchAnew(ComputerId, Thing),

    /// The whole thing has to be read anew, because what the phone holds can't be brought up to date by notices.
    ///
    /// To be said after a notice that leads to it, and when a watch is opened with a cursor although the list still
    /// has to be read. Nothing happens for a thing that isn't wanted. For the [keys of the senders](Thing::SenderKeys) it
    /// counts once in each session.
    MustRead(ComputerId, Thing),
    /// The whole answer is there.
    Answered(ReadingId),
    /// An answer is there, and another page follows. It leads to [`Action::ReadNextPage`], or to
    /// [`Action::ForgetReading`] when there were too many.
    AnsweredInPart(ReadingId),
    /// The computer has answered with a refusal.
    Refused(ReadingId, Refusal),
    /// The reading has ended without an answer.
    Failed(ReadingId),
    /// The reading has ended without an answer because the patience of its page was used up.
    ///
    /// The caller measures that, and leaves out the time in which a long answer was arriving. So this says that the
    /// computer needs longer, and only this makes the keeper more patient with the thing.
    TooSlow(ReadingId),
    /// The caller has found that there is nothing to ask for yet, and has sent nothing. For example, nobody can ask
    /// where each Fonso is before the first answer about their names is there.
    ///
    /// The reading ends as if it had never held anything up: a [`MustRead`](Self::MustRead) may lead to the next one at
    /// once. It says nothing about the computer.
    NothingToRead(ReadingId),

    /// A service of this computer has said something to somebody else than the keeper, as to an open chat. The computer is
    /// there.
    Heard(ComputerId),
    /// Somebody else than the keeper has asked something and waited for ten seconds. It counts like a reading of the keeper
    /// that has no answer: the link is checked now, and again and again until something comes from the computer.
    Waits(ComputerId),

    /// Nothing but the time. To be sent when [`Keeper::wake_at`](crate::Keeper::wake_at) has come.
    Tick,
}

/// Something to be done, in the order given. None of it needs an answer except by the events that it leads to.
///
/// **Every reading has to end with an event:** [`Answered`](Event::Answered), [`Refused`](Event::Refused),
/// [`Failed`](Event::Failed), [`TooSlow`](Event::TooSlow), [`NothingToRead`](Event::NothingToRead) or the end of the
/// session. The keeper has no clock of its own for it, and would wait for ever.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Open the connection to the account's service, or close it. It brings the list of devices and the way over the
    /// relay, so it's opened before the first link and closed after the last one. It's open without any computer, too,
    /// because the first one can only be paired with the list.
    ///
    /// It says nothing about whether a computer answers, so nothing about it is reported to the keeper.
    Account(bool),
    /// Find out whether the connection to the account's service is still alive, and try at once if it isn't.
    CheckAccount,
    /// Make a link to this computer, and make a session in it again and again whenever there is none.
    Connect(ComputerId, LinkId),
    /// End the link, with its session and everything in it.
    Disconnect(LinkId),
    /// Find out whether the link's session is still alive, and try at once if there is none. The new addresses of the
    /// computer come first, if there are any. Answered with [`Event::LinkAlive`], [`Event::SessionDown`] or nothing.
    Check(LinkId),
    /// Open a watch.
    OpenWatch {
        /// Its number.
        watch: WatchId,
        /// The computer.
        computer: ComputerId,
        /// The thing to be watched.
        thing: Thing,
        /// The watch has to bring everything, so it's opened without the cursor of an earlier one. Otherwise the
        /// caller gives the cursor it has.
        from_nothing: bool,
    },
    /// Close a watch. Its notices don't count any more.
    CloseWatch(WatchId),
    /// Begin to read a thing, with the first page.
    Read {
        /// The reading's number.
        reading: ReadingId,
        /// The computer.
        computer: ComputerId,
        /// The thing to be read.
        thing: Thing,
        /// How long the computer may take for the first page. Then the reading is [too slow](Event::TooSlow).
        patience: Millis,
    },
    /// Go on with the next page of this reading.
    ReadNextPage {
        /// The reading's number.
        reading: ReadingId,
        /// How long the computer may take for this page, counted anew.
        patience: Millis,
    },
    /// Throw away what this reading has brought so far, and its answer when it comes. It may run to its end, or be given
    /// up.
    ForgetReading(ReadingId),
    /// How this computer stands has changed.
    Stands(ComputerId, Standing),
    /// Whether the phone itself is without any network has changed. The page then has other words for a silent
    /// computer, because it isn't the computer's fault.
    Offline(bool),
    /// The two readings that [`Event::Back`] has allowed with `find` are over in the present session of this computer: answered,
    /// refused, failed or too slow. There won't be others in this session as long as the app is in the back.
    WereFound {
        /// The computer.
        computer: ComputerId,
        /// Both were answered. Otherwise what it has said may be only half of it, and nobody should rely on that.
        is_known: bool,
    },
    /// Save now what isn't saved yet. Android may stop the app at any moment after this.
    Save,
}

/// How a computer stands, as far as the person is concerned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// It hasn't answered yet since the app was started or was away for long, or it's there and none of its services has
    /// said anything in this session. What the phone shows of it is old, so no Fonso may look busy.
    Connecting,
    /// It answers: a service of it has said something in this session, or the session has only just begun.
    Answering,
    /// It doesn't answer.
    Silent,
    /// The phone couldn't set up a session.
    LinkFailed,
    /// Its address has been closing connections without saying why.
    MayBeUnpaired,
    /// The account couldn't be reached to ask for a way to the computer.
    AccountUnreachable,
    /// One of its services, or the whole computer, is being updated and will be back within two minutes.
    Updating,
    /// It has refused this phone for good.
    Refused,
    /// The computer isn't paired in this account any more.
    NotPaired,
    /// It and this app can't talk to each other until this one of the two is updated. Nothing is taken away for it, and it's over
    /// by itself after the update.
    TooOld(Older),
}

/// What the driver knows about an open link that has no session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Away {
    /// An address closed the handshake without a reply.
    ClosedWithoutAnswer,
    /// The computer said that it removed the phone from this pairing.
    RemovedByComputer,
    /// This phone has no pairing for the computer in its account.
    NotPaired,
    /// Direct addresses didn't answer, and the account couldn't be asked for a relay.
    AccountUnreachable,
    /// The phone couldn't set up a session.
    Failed,
}

/// Which of two sides without a common version is the older one, and so the one that needs an update.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Older {
    /// This app.
    ThisApp,
    /// The other side: a computer, or the account's service.
    TheOther,
}
