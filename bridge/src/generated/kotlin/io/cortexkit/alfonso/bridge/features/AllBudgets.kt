// Made by rust/phone-mirror from rust/phone-all/src/budgets.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.budgets.CheckPage
import io.cortexkit.alfonso.bridge.budgets.ShortList

/** What the person does on the page, or on the check over it. */
sealed interface OnBudgets {
    /** They pull the page down to read everything anew. */
    data object Read : OnBudgets

    /** They open or close the rows of those who haven't spent this month. */
    data class Unfold(val shortList: ShortList, val on: Boolean) : OnBudgets

    /** They choose the Fonso whose rules are checked, or none. */
    data class CheckFonso(val fonso: FonsoId?) : OnBudgets

    /** They choose the project in which it's checked, or none. */
    data class CheckProject(val project: String?) : OnBudgets

    /**
     * They open the approval that still waits after a limit was reached: its computer and its id, as the row has them.
     */
    data class OpenApproval(val computer: ComputerKey, val approval: String) : OnBudgets

    /** They open the page of a key that no limit counts. */
    data class OpenSignIn(
        /** The computer whose spending status was shown. */
        val computer: ComputerKey,
        /** The credential id from the row. */
        val id: String,
    ) : OnBudgets
}

/** All that the page shows. */
data class BudgetsPage(
    /** What was spent, and the limits. */
    val page: io.cortexkit.alfonso.bridge.budgets.Page,
    /** The check of one Fonso. It's there also while the person hasn't opened it. */
    val check: CheckPage,
    /** The faces of the Fonsos. One that isn't in here is known to nobody but the Spending Tracker. */
    val faces: Map<FonsoId, Face>,
    /**
     * What the paired computers are called everywhere in the app. The rows name a computer without its mark, and two
     * can have the same name.
     */
    val computers: Map<ComputerKey, ComputerName>,
)
