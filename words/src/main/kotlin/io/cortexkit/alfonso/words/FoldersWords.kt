package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.features.FoldersPage
import io.cortexkit.alfonso.bridge.folders.Kind
import io.cortexkit.alfonso.bridge.folders.NotNow
import io.cortexkit.alfonso.bridge.folders.Row
import io.cortexkit.alfonso.bridge.folders.Sheet
import io.cortexkit.alfonso.bridge.folders.SheetState
import io.cortexkit.alfonso.bridge.folders.State
import io.cortexkit.alfonso.bridge.folders.Tapped
import io.cortexkit.alfonso.bridge.folders.TappedState
import io.cortexkit.alfonso.bridge.folders.Trouble
import io.cortexkit.alfonso.bridge.folders.Why

/** The words for the folders of a computer in which Fonsos may work. Names and paths stand on the page as they are. */
class FoldersWords(private val page: FoldersPage) {
    private val computer = page.on

    /** What has to be said about the list as a whole, one line for each thing. Below the trouble stands "Try again". */
    fun notes(): List<Sentence> {
        val its = page.its
        val hasRows = its.workspaces.isNotEmpty() || its.projects.isNotEmpty()
        return listOfNotNull(
            its.trouble?.let(::trouble),
            if (its.wasChanged) say(R.string.folders_changed) else null,
            if (its.isReading && !hasRows && its.trouble == null) say(R.string.project_reading_folders) else null,
            if (its.nothing && its.unreadable <= 0) say(R.string.folders_none) else null,
            if (its.unreadable > 0) count(R.plurals.folders_unreadable, its.unreadable, computer.calledComputer()) else null,
        )
    }

    /** Null while the services of the computer are still starting, because it may well offer it in a moment. */
    private fun trouble(trouble: Trouble): Sentence? = when (trouble) {
        Trouble.Away -> say(R.string.version_no_answer, computer.calledComputer())
        Trouble.NotOffered -> if (page.isStarting) null else say(R.string.folders_too_old, computer.calledComputer())
        Trouble.NoAnswer, Trouble.Unreadable -> say(R.string.project_folders_not_read)
        Trouble.Refused -> say(R.string.folders_not_shown, computer.calledComputer())
    }

    /** At the end of a row: "Approved", or the button "Approve…". */
    fun state(row: Row): Sentence? = when (val state = row.state) {
        State.Approved -> say(R.string.folders_approved)
        State.ToApprove -> say(R.string.folders_approve)
        State.Waiting -> say(R.string.folders_waiting)
        State.Reading -> say(R.string.folders_checking)
        State.CannotVerify -> say(R.string.folders_cant_verify)
        is State.NotNow -> when (state.notNow) {
            // Above the list it's said already.
            NotNow.Away -> say(R.string.version_no_answer, computer.calledComputer())
            NotNow.NotOffered -> if (page.isStarting) null else say(R.string.folders_on_computer, computer.calledComputer())
            NotNow.NotRead -> say(R.string.project_folders_not_read)
        }
    }

    /** What became of the last tap on a row that isn't approved. */
    fun why(why: Why): Sentence = when (why) {
        Why.Changed -> say(R.string.folders_changed)
        Why.Declined -> say(R.string.folders_declined)
        Why.NoCheck -> say(R.string.folders_no_check)
        Why.Refused -> say(R.string.folders_refused, computer.calledComputer())
        Why.NotSent -> say(R.string.folders_not_sent, computer.calledComputer())
        Why.NotConfirmed -> say(R.string.folders_not_confirmed, computer.calledComputer())
    }

    /** How far an approval is whose folder has no row anymore. */
    fun tapped(tapped: Tapped): Sentence = when (val state = tapped.state) {
        TappedState.Waiting -> say(R.string.folders_waiting)
        TappedState.Reading -> say(R.string.folders_checking)
        is TappedState.Ended -> why(state.why)
    }

    /** "Project folder · On studio", at the top of the sheet. A yes is for a folder on this computer. */
    fun title(sheet: Sheet): Sentence = kind(sheet.kind).then(say(R.string.approval_on, computer.calledComputer()))

    fun kind(kind: Kind): Sentence = when (kind) {
        Kind.Workspace -> say(R.string.folders_workspace)
        Kind.Project -> say(R.string.folders_project)
    }

    /** What stands in the place of the button "Approve". Null when it's there. */
    fun noYes(sheet: Sheet): Sentence? = when (sheet.state) {
        SheetState.Reading -> say(R.string.folders_checking_one)
        SheetState.Ready -> null
        SheetState.NotRead -> say(R.string.project_folders_not_read)
        SheetState.Away -> say(R.string.version_no_answer, computer.calledComputer())
        SheetState.NotOffered -> say(R.string.folders_on_computer, computer.calledComputer())
        SheetState.Changed -> say(R.string.folders_changed)
        SheetState.CannotVerify -> say(R.string.folders_cant_verify)
    }
}
