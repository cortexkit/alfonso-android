// Made by rust/phone-mirror from rust/phone-board/src/rows.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.words.StyledText

/**
 * Something the Fonso wrote itself.
 *
 * It's shown as it stands and never becomes a part of the app's own sentences unmarked. Everything else that comes out
 * of this crate is a code, a number or a moment, and the screen has the sentences for it. The text is shared, so a copy
 * costs nothing worth counting.
 */
@JvmInline
value class OwnWords(val text: String)

/** One thread that the Fonso works on, with everything that a screen shows of it, open or folded. */
data class BoardLane(
    /** Its id. No other lane of the board has the same. */
    val id: String,
    /** Its title. */
    val title: OwnWords,
    /** What the Fonso says about where it stands, with the links in it. */
    val status: StyledText?,
    /** When it last changed. `null` if the computer didn't say it readably. */
    val changedAt: Long?,
    /** Whether it's open until the person folds it. */
    val startsOpen: Boolean,
    /**
     * Whether one of its items waits for the person. An item that waits for a question which they have [put
     * off][Parked] doesn't count.
     */
    val waitsForYou: Boolean,
    /**
     * How many of its items are overdue. An item that is late and waits for the person counts as well, although its
     * bead says only the latter.
     */
    val overdue: Long,
    /** How many of its items are finished. They are the first ones in [BoardLane.items]. */
    val finished: Long,
    /**
     * How many of its items can't be read by this version of the app. They aren't in [BoardLane.items], and nobody
     * knows whether they are finished.
     */
    val unreadableItems: Long,
    /** The work that runs for it now, in the order of `Page::running`. */
    val running: List<Running>,
    /** The finished items first, then the others, both in the order of the board. */
    val items: List<Item>,
)

/** One step of a thread. */
data class Item(
    /** Its id. No other item of the lane has the same. */
    val id: String,
    /** What it's about, with the links in it. They are the Fonso's own words, as [OwnWords] are. */
    val text: StyledText,
    /** How it stands. */
    val bead: Bead,
    /** The one line below it. */
    val meta: Meta,
    /** What the wait in [Item.meta] waits for in the end, if that is something else than it says itself. */
    val chainEnd: ChainEnd?,
    /** What the Fonso wants to do afterwards. A finished item has none here. */
    val followUp: StyledText?,
)

/**
 * How an item stands. Of all that apply, it's the one that comes first here, except [Bead.Unknown]: what this version
 * of the app doesn't know can still wait for the person or be overdue.
 */
enum class Bead {
    /** Finished. */
    Done,

    /** Only the person can bring it on. */
    WaitsForYou,

    /** Its time is over. */
    Overdue,

    /** In work. */
    Active,

    /** It waits for something or somebody else than the person, or for a question that the person has put off. */
    WaitsForOther,

    /** Not begun. */
    Pending,

    /**
     * Not finished, and this version of the app can't say more: it doesn't know the item's state, or can't read what
     * the item waits for, which could be the person.
     */
    Unknown,
}

/** The line below an item. It says one thing, the most important one. */
sealed interface Meta {
    /** It waits. */
    data class Waits(
        /** For whom or what. */
        val target: Target,
        /** Since when. */
        val since: Long?,
    ) : Meta

    /**
     * The item still names a wait, but there is nothing left to wait for. It stays like that until the Fonso clears it.
     */
    data class WaitEnded(
        /** For whom or what it waited. */
        val target: Target,
        /** Since when that is over. */
        val since: Long?,
        /** What it waited for was taken away and not finished. */
        val removed: Boolean,
    ) : Meta

    /** It should be finished at a certain moment. */
    data class Due(
        /** The moment. */
        val at: Long,
        /** The moment is over. */
        val overdue: Boolean,
    ) : Meta

    /** When it last changed. */
    data class ChangedAt(val at: Long) : Meta

    /** Nothing. Always so for a finished item. */
    data object Nothing : Meta
}

/** For whom or what an item waits. */
sealed interface Target {
    /** For the person's answer. */
    data class YourAnswer(
        /** The question, if the wait names one. A tap can open it. */
        val question: QuestionId?,
        /** The person has put the question off, so nothing is needed from them now. Never for a wait that has ended. */
        val parked: Parked?,
    ) : Target

    /** For something outside, in the Fonso's own words. */
    data class Described(val words: OwnWords) : Target

    /** For something outside, and the Fonso hasn't said what. */
    data object Outside : Target

    /** For another Fonso, or one of its items. */
    data class Fonso(val fonso: WhichFonso) : Target

    /** For work that was given to a worker. */
    data object Worker : Target

    /** For a consult. */
    data object Consult : Target

    /** For an automatic check of code. */
    data object Ci : Target

    /** For a certain time. */
    data object Timer : Target

    /** For something on GitHub. */
    data object GitHub : Target

    /** For something in a Git repository. */
    data object Git : Target

    /** For something with a file. */
    data object File : Target

    /** For an automatic watcher of another kind. */
    data object Watcher : Target
}

/** A question that the person has put off: "answer later". It's still open, and the Fonso still waits for it. */
data class Parked(
    /** Since when. `null` if the computer didn't say it readably, and it's put off all the same. */
    val since: Long?,
)

/** Another Fonso, as far as it's known. */
data class WhichFonso(
    /** Its id, for its picture. Never to be shown itself. */
    val id: FonsoId?,
    /** Its name. `null` if neither the board nor the phone knows one. It's never an id. */
    val name: String?,
)

/** What stands at the end of a chain: the item waits for something that waits itself. */
data class ChainEnd(
    /** For what the last one of the chain waits. */
    val target: ChainTarget,
    /** Since when it does. */
    val since: Long?,
)

/** What a chain can end at. */
sealed interface ChainTarget {
    /** An open question to the person. */
    data class Question(
        /** The question. */
        val question: QuestionId,
        /** As in [Target.YourAnswer]. */
        val parked: Parked?,
    ) : ChainTarget

    /** A Fonso. */
    data class Fonso(val fonso: WhichFonso) : ChainTarget
}

/** Work of one kind that runs now. */
data class Running(
    /** The kind. */
    val kind: WorkKind,
    /** How many. */
    val count: Long,
)

/** What kind of work was given away. */
sealed interface WorkKind {
    /** Work for a worker. */
    data object Worker : WorkKind

    /** A consult. */
    data object Consult : WorkKind

    /** Something that this version of the app has no name for, in the computer's word. */
    data class Other(val word: String) : WorkKind
}
