// Made by rust/phone-mirror from rust/phone-all/src/automations.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Fonso
import io.cortexkit.alfonso.bridge.automations.Action
import io.cortexkit.alfonso.bridge.automations.AutomationKey
import io.cortexkit.alfonso.bridge.automations.Facts
import io.cortexkit.alfonso.bridge.automations.Line
import io.cortexkit.alfonso.bridge.automations.QuestionId
import io.cortexkit.alfonso.bridge.automations.Sheet
import io.cortexkit.alfonso.bridge.automations.View

/** What the person does on the page. */
sealed interface OnAutomations {
    /**
     * They look at something else: a group, a template, what was removed, or the same list with another letter in the
     * search.
     */
    data class Look(val view: View) : OnAutomations

    /** They want the next ones that were removed on this computer, or another try to read them. */
    data class MoreRemoved(val computer: ComputerKey) : OnAutomations

    /** They open the sheet of one automation. It lies over what they look at. */
    data class OpenSheet(val automation: AutomationKey) : OnAutomations

    /** They close it. */
    data object CloseSheet : OnAutomations

    /** They want its details to be read once more. */
    data object ReadAgain : OnAutomations

    /**
     * They tap a button, in a list or on the sheet.
     * [Action.Uninstall][io.cortexkit.alfonso.bridge.automations.Action.Uninstall] asks first, and only the sheet has
     * the question.
     */
    data class Press(val automation: AutomationKey, val action: Action) : OnAutomations

    /** They say yes to this question. */
    data class Confirm(val question: QuestionId) : OnAutomations

    /** They don't want to. */
    data object Dismiss : OnAutomations
}

/** The page as it is now. */
data class AutomationsPage(
    /** What the lines are about. The screen may be further by now, because it skips pages. */
    val view: View,
    /** The lines. */
    val lines: List<Line>,
    /** What stands beside them. */
    val facts: Facts,
    /** The open sheet. */
    val sheet: Sheet?,
    /** So many characters a text field for a search takes, as Unicode counts them. */
    val longestSearch: Long,
    /**
     * All Fonsos, with their names and faces. The lines and the sheet have only ids, and the filter has a choice of
     * them.
     */
    val fonsos: List<Fonso>,
)
