// Made by rust/phone-mirror from rust/phone-feature/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/** A place in the app, outside of the feature. */
sealed interface GoTo {
    /** The page of a Fonso. */
    data class Fonso(val fonso: FonsoId) : GoTo

    /** The chat with a Fonso. */
    data class Chat(val fonso: FonsoId) : GoTo

    /** A question that waits for the person. */
    data class Question(val question: QuestionId) : GoTo

    /** An approval that waits for them. See `Facts::waiting`. */
    data class Approval(
        /** The computer that asks. */
        val computer: ComputerKey,
        /** The card there. */
        val card: String,
    ) : GoTo

    /**
     * The question before a rule of Service Connections is removed. The page of the permissions asks it, on a sheet
     * over the page that has led there, and does everything after it. `Facts::service_rules` says what became of it.
     */
    data class Removal(
        /** The computer that has the rule. */
        val computer: ComputerKey,
        /** The module that keeps it, as the permissions name it. */
        val module: String,
        /** The id of the rule there. */
        val id: String,
    ) : GoTo

    /** The sign-in or key whose payment basis the person wants to see. */
    data class SignIn(
        /** The computer whose spending status named it, preferred if its vault lists the id. */
        val computer: ComputerKey,
        /** The credential's id in a vault. */
        val id: String,
    ) : GoTo

    /** A connection reached from the sign-in that uses it. */
    data class Connection(
        /** The computer that keeps the connection. */
        val computer: ComputerKey,
        /** The connection's id there. */
        val id: String,
        /** The identity check from the row, so a replacement at the same id doesn't open. */
        val seen: Bytes,
    ) : GoTo

    /** An address of the web, in the browser. **Only one that the person has seen.** */
    data class Web(val address: String) : GoTo
}

/** What Android's prompt for a signature is about. The screens have a fixed sentence for each. */
enum class Sentence {
    /** A computer wants to know that it's really the person. */
    ItsYou,

    /**
     * A permission is given for several computers. The words are those of "Confirm…" on the page of the permissions,
     * and the page behind the prompt says which one it is.
     */
    ConfirmsPermission,

    /**
     * A package is installed, and what the person has ticked for it gives permissions for several computers. Which ones
     * stand on the page behind the prompt.
     */
    InstallsWithPermissions,

    /** "Delete this saved key". Which one stands on the page behind the prompt. */
    DeletesSavedKey,

    /** "Make the recovery file". For which computer stands on the page behind the prompt. */
    MakesRecoveryFile,
}

/**
 * What Android's check of the person is for. The screens have a fixed sentence for each, with the names that stand
 * here.
 */
sealed interface CheckFor {
    /** The history of answers on this computer is deleted. */
    data class DeleteHistory(val computerName: ComputerName) : CheckFor
}
