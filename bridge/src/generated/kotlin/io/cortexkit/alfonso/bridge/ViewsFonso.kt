// Made by rust/phone-mirror from rust/phone-views/src/fonso.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/** What is new on the page of a Fonso. */
data class FonsoNews(
    /** What waits for the person at this Fonso, in the order of the bell. */
    val needs: ListChange<NeedsRow>,
    /** The lanes of its board: first those in which something goes on, then those that have time. */
    val lanes: ListChange<LaneRow>,
    /** What stands beside them. */
    val facts: FonsoFacts,
)

/** One lane of the board, whole. */
data class LaneRow(
    /** The lane. */
    val lane: BoardLane,
    /**
     * For a lane that has time, the earliest moment for which something in it is announced. All of these stand at the
     * end of the list. `null` for the others.
     */
    val later: Long?,
) : Keyed {
    override val key: String get() = lane.id
}

/** What stands beside the rows of the page. */
data class FonsoFacts(
    /** The row of the home page. `null` when no computer names this Fonso, or no names were read yet. */
    val row: HomeRow?,
    /** What is known of its board. */
    val board: BoardFacts,
)

/** What the page says of the board beside its lanes. */
data class BoardFacts(
    /** Whether there is one. */
    val state: BoardState,
    /**
     * The time of day until which [BoardFacts.state] and the lanes were surely so. `null` when they are so now, and
     * when nobody has read them yet.
     *
     * They count as so now only while the computer that has the Fonso answers and a watch there has said that nothing
     * is different. A moment here can be older than the truth, and is never newer.
     */
    val asOf: Long?,
    /** Why nothing newer comes. */
    val trouble: BoardTrouble?,
    /** How many lanes the computer sent that this version of the app can't read. */
    val unreadableLanes: Long,
    /** The work that runs for the lanes in which something goes on. */
    val running: List<Running>,
)

/**
 * Whether a Fonso has a board. A board without lanes says that nothing is going on, and the other two say no such
 * thing.
 */
enum class BoardState {
    /** This phone has never read it. */
    NotReadYet,

    /** Its computer knows no board of this Fonso. */
    NoBoard,

    /** There is one. It can be without lanes. */
    Board,
}

/** Why a board isn't brought up to date. */
enum class BoardTrouble {
    /** For ten seconds or longer each reading has failed. It's tried again. */
    Fails,

    /** The same, because this version of the app can't read what comes, or because it's too large. It's tried again. */
    CantBeRead,

    /**
     * The Fonso's computer doesn't give boards to this phone, or is too old for it. Nothing is asked until it offers
     * something else.
     */
    NotOffered,
}
