// Made by rust/phone-mirror from alfonso-rules/crates/phone-worker/src/lib.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.worker

/** A control named by the computer. */
enum class Action {
    /** Pause without a question. */
    Pause,

    /** Resume without a question. */
    Resume,

    /** Stop, after confirming the loss. */
    Cancel,
}

/** The newer control state, where it adds to what the row says. */
enum class State {
    /** The execution is at work. */
    Running,

    /** The execution is paused, with no known owner. */
    Paused,

    /** A person paused it. */
    PausedByYou,

    /** Its Fonso paused it. */
    PausedByFonso,

    /** It will continue when an account becomes free. */
    WaitsForAccount,

    /** Resume was accepted and the runner hasn't started yet. */
    Resuming,

    /** The row, not the control, says how it ended. */
    Ended,

    /** This version doesn't know the state. */
    Unknown,
}

/** What a stop takes off the worker's branch. */
data class Loss(
    /** How many commits are unique to this branch. */
    val commits: Long,
    /** Whether there are also uncommitted files. */
    val uncommitted: Boolean,
)

/** The question over the work sheet. */
data class Question(
    /** What is lost, or `null` when the computer couldn't tell. */
    val loss: Loss?,
    /** True after the new reading or after three seconds, if the stop can still go ahead. */
    val ready: Boolean,
    /** What reading the question shows. A press names it so it can't confirm another execution. */
    val mark: Long,
)

/** The app chooses its own sentence for each of these. */
sealed interface Notice {
    /** The control stays busy after trying again. */
    data object Busy : Notice

    /** Only the Fonso can start the execution again. */
    data object OnlyFonso : Notice

    /** The execution's runner cannot pause. */
    data object PauseUnsupported : Notice

    /** This worker is no longer on the computer. */
    data object NotFound : Notice

    /** The device can read state but not change it. */
    data object OnlyLooks : Notice

    /** An execution in a larger plan cannot be controlled on its own. */
    data object Campaign : Notice

    /** A paused execution will continue when its plan is resumed. */
    data object CampaignPaused : Notice

    /** The computer refused a press. Only the code may be copied, never its message. */
    data class Refused(val code: String) : Notice

    /** Nothing was heard in time; read before pressing again. */
    data object NoAnswer : Notice
}

/** Everything the control adds to the work sheet. */
data class View(
    /** Changes when the row names a different execution, so an old button cannot act on a new one. */
    val mark: Long,
    /** Make room for a row of controls even while they are being read. */
    val reserves: Boolean,
    /** A newer state than that of the work's row. */
    val state: State?,
    /** Only supported actions explicitly named by the computer. */
    val actions: List<Action>,
    /** The action on its way, during which none can be pressed. */
    val sending: Action?,
    /** A request to confirm a stop, if one is open. */
    val question: Question?,
    /** What happened, or why there is no control. */
    val notice: Notice?,
)
