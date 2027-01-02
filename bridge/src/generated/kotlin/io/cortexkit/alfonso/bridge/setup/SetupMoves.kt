// Made by rust/phone-mirror from rust/phone-setup/src/moves.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.setup

import io.cortexkit.alfonso.bridge.programs.Program

/** A program that runs Fonsos. */
data class Harness(
    /** What its computer calls it. That's what goes back to the computer. */
    val id: String,
    /** Its name. `null` for one that this version of the app doesn't know and whose computer hasn't said it. */
    val name: String?,
    /** Which program that is. Two words can mean the same one, so whoever compares or names a harness takes this. */
    val program: Program,
)

/** A harness on the first page of the sheet "Move to another harness…". */
data class Target(
    /** The harness. */
    val harness: Harness,
    /** The service that runs it, for the list of its models. */
    val module: String,
    /** Whether it can be chosen, and what the move would do. */
    val offer: Offered,
)

/** Whether a harness can be chosen. */
sealed interface Offered {
    /** It can. */
    data class Yes(
        /** What becomes of the chat's older messages. */
        val history: History,
        /**
         * The computer's own words about this move, exactly as they came. The person has to have them before their eyes
         * when they say yes.
         */
        val notice: String?,
    ) : Offered

    /** It can't. */
    data class No(val why: WhyNot) : Offered
}

/** What becomes of a chat's older messages in a move. */
sealed interface History {
    /** The whole history goes along. */
    data class Copied(val wayBack: WayBack) : History

    /** Only the messages in use go along. The older ones stay readable in this chat. */
    data object StaysBehind : History
}

/** Whether a Fonso whose history was copied can come back by a second move. */
enum class WayBack {
    /** It can. */
    ComesBack,

    /** It can't yet. */
    OneWay,

    /** This version doesn't know the harness, so it claims nothing. */
    Unknown,
}

/** Why a harness can't be chosen. */
sealed interface WhyNot {
    /** The Fonso runs on it already. */
    data object RunsOnIt : WhyNot

    /** "Moving there isn't supported yet." */
    data object NotSupported : WhyNot

    /** "Not available on studio right now.", with the services that aren't ready, as the computer calls them. */
    data class NotReady(
        /** What the computer calls them. */
        val services: List<String>,
    ) : WhyNot

    /** The Fonso is moving to another computer. */
    data object FonsoMoves : WhyNot

    /** Its harness can't pass on the older messages. */
    data object HistoryCannotLeave : WhyNot

    /** The other harness can't take them over. */
    data object HistoryCannotArrive : WhyNot

    /** The other harness can't open them. */
    data object HistoryUnreadable : WhyNot

    /** Some of the older messages can only leave after the chat's history was summarized the next time. */
    data object HistoryNeedsSummary : WhyNot

    /** Some of the older messages are missing or damaged, so the chat stays in its program. */
    data object HistoryDamaged : WhyNot

    /** Its memory can't follow them. */
    data object MemoryCannotFollow : WhyNot

    /**
     * "Not available right now.": for a reason that this version doesn't know, or because what the computer says about
     * the move can't be read, and nobody may agree to something they weren't told.
     */
    data object Other : WhyNot
}

/** A step of a move. */
data class Step(
    /** Which one it is. */
    val name: StepName,
    /** How it stands. */
    val state: StepState,
    /** How far it is: so many of so many messages. Only while it runs or waits. */
    val count: Pair<Long, Long>?,
)

/** What a step does. */
enum class StepName {
    /** "Preparing older messages". */
    PrepareOlder,

    /** "Pausing Juniper". While it waits, [StepState.Waiting] says for what. */
    Pause,

    /** "Summarizing its history". */
    Summarize,

    /** "Preparing the new chat". */
    Translate,

    /** "Collecting the current messages". */
    Collect,

    /** "Bringing its history into Claude Code". */
    Import,

    /** "Checking its memory can move". */
    Check,

    /** "Copying its undo history". */
    CopyUndo,

    /** "Moving its memory". */
    MoveMemory,

    /** "Setting up the new chat". */
    SetUp,

    /** "Starting on Claude Code". */
    Start,

    /** "Closing the old chat". */
    Leave,

    /** "One more step": one that this version doesn't know. */
    Other,
}

/** How a step stands. */
sealed interface StepState {
    /** "Done". */
    data object Done : StepState

    /** "Running". */
    data object Running : StepState

    /** "Waiting". */
    data class Waiting(
        /** Until this moment, if the computer knows it. */
        val until: Long?,
        /** What it waits for. */
        val waitsFor: WaitsFor?,
    ) : StepState

    /** "Failed". */
    data object Failed : StepState

    /** "Not started yet". */
    data object NotYet : StepState
}

/** What a Fonso waits for before it can be paused. */
enum class WaitsFor {
    /** "Waiting for message delivery". */
    Delivery,

    /** "Waiting for a tool call". */
    ToolCall,

    /** "Waiting for the transfer to another computer". */
    Transfer,

    /** "Waiting for the history summary". */
    Summary,

    /** "Waiting for a change to the chat". */
    ChatChange,

    /** "Waiting for a run to finish". */
    Run,

    /** "Waiting for a command". */
    Command,

    /** "Waiting to pause the chat". */
    Pause,
}
