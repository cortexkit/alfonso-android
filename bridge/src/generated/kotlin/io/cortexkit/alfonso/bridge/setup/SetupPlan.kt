// Made by rust/phone-mirror from rust/phone-setup/src/plan.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.setup

/** What changes with a plan. */
data class PlanChanges(
    /** The model before and after. */
    val model: Pair<Model, Model>?,
    /** The tools: first the changed ones, then the added and the removed ones. */
    val tools: List<ToolChange>,
    /** The instructions. */
    val instructions: List<TextChange>,
    /** How notices are written for it. */
    val notices: Boolean,
)

/** What has become of a tool or a text. */
enum class Change {
    /** It's new. */
    Added,

    /** It's another one now. */
    Changed,

    /** It's gone. */
    Removed,
}

/** A tool that changes. */
data class ToolChange(
    /** Its name. */
    val name: String,
    /** The service that it belongs to, as the computer calls it. */
    val module: String?,
    /** What becomes of it. */
    val change: Change,
    /** Its description before and after, as JSON in lines. Only if the computer has sent both. */
    val words: Pair<String, String>?,
)

/** A part of the instructions that changes. */
data class TextChange(
    /** Which part it is. */
    val part: TextPart,
    /** The service that it belongs to, as the computer calls it. */
    val module: String?,
    /** What becomes of it. */
    val change: Change,
    /** The lines that are different. `null` if the computer didn't send the earlier version. */
    val lines: List<Line>?,
    /** "Only part of this change is shown." The computer has cut it. */
    val isCut: Boolean,
)

/** Which part of the instructions a text is. */
sealed interface TextPart {
    /** "Instructions for this Fonso". */
    data object OfThisFonso : TextPart

    /** One with a title of its own. */
    data class Titled(
        /** The title. */
        val title: String,
    ) : TextPart

    /** "Instructions". */
    data object Other : TextPart
}

/** When a waiting plan begins if nobody does anything. */
sealed interface Begins {
    /** "… at the next cache rebuild.", and perhaps "After 14:20, it can also start …". */
    data class AtRebuild(val also: Also?) : Begins

    /** "… at the next context reduction." */
    data object AtReduction : Begins

    /** "This runner can't wait for a context reduction. … with the next message." */
    data object CannotWait : Begins

    /**
     * "Applies with Juniper's next message." With `after_this_turn` it works just now: "Juniper will finish this turn
     * and use the new plan with the next message."
     */
    data class WithNextMessage(
        /** It works just now. */
        val afterThisTurn: Boolean,
    ) : Begins
}

/** What else can begin a plan that waits for a rebuild of the cache. */
data class Also(
    /** From this moment on, in Unix milliseconds. The computer looks only every few minutes, so it's no countdown. */
    val after: Long,
    /** A context reduction. If not, the next message. */
    val atReduction: Boolean,
)

/** A button for a waiting plan. */
enum class ApplyButton {
    /** "Apply on next context reduction", the first one. */
    AtReduction,

    /** "Apply now". */
    Now,

    /** "Apply with next message", when this Fonso can't wait for a reduction. It's the only one then. */
    WithNextMessage,
}

/** The value of the row "New plan". */
enum class PlanRow {
    /** "Waiting". */
    Waits,

    /** "Internal changes". */
    Internal,
}
