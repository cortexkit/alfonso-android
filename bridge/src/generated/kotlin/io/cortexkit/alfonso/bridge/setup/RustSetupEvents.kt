// Made by rust/phone-mirror from rust/phone-setup/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.setup

import io.cortexkit.alfonso.bridge.programs.ModelsWhy

/**
 * The question "Move Juniper to Claude Code?" as it stood on the screen. When its words change, or when it was
 * answered, it becomes another one. **A screen only gives it back:** the number means nothing outside of this crate.
 */
@JvmInline
value class QuestionId(val number: Long)

/** A model, as the computers name it. */
data class Model(
    /** Who offers it. */
    val provider: String,
    /** Its id there. */
    val model: String,
    /** A variant of it. */
    val variant: String?,
    /** How it's paid for. It can change without the model. */
    val serviceTier: String?,
)

/** A page of a Fonso. */
enum class Place {
    /** The page behind the chat, with the tab "Team". */
    Team,

    /** The same with the tab "Setup". */
    Setup,

    /**
     * The same with the tab "Context". That one reads for itself. Only the page's head, with the model, comes from
     * here.
     */
    Context,

    /** The chat. It only wants to know how a move goes on. */
    Chat,

    /**
     * The small panel beside the message field, with the row "New plan". It wants to know which plan waits and what the
     * Fonso runs on, and nothing that only a tab shows.
     */
    Panel,
}

/** A list of models from outside. */
sealed interface ModelList {
    /**
     * These can be chosen. Also an empty list when there's nothing to choose and the computer gives no reason this
     * version knows (or the program has no name for people): the page then says what it says for any empty list.
     */
    data class Models(
        /** In the computer's order. */
        val models: List<Model>,
    ) : ModelList

    /**
     * The computer has no models for the chosen program and says why. The sentence stands on the screen, which also has
     * the program's name (on the sheet) and the computer's name (on the page).
     */
    data class NothingToChoose(val why: ModelsWhy) : ModelList

    /** "The models could not be read yet." */
    data object Failed : ModelList
}

/** Why something wasn't done. */
sealed interface Refusal {
    /** The Fonso is moving to another computer, or has moved away. */
    data object FonsoMoves : Refusal

    /** The phone's storage has refused. */
    data object Storage : Refusal

    /** The computer's code. For one that the screen has no words for, it has a general sentence. */
    data class Code(
        /** The code. */
        val code: String,
    ) : Refusal
}
