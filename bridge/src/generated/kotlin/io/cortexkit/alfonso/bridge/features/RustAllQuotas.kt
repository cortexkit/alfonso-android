// Made by rust/phone-mirror from rust/phone-all/src/quotas.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.quotas.AccountKey
import io.cortexkit.alfonso.bridge.quotas.AccountPage
import io.cortexkit.alfonso.bridge.quotas.ResetKind

/** Opens the list of all subscriptions. */
data class OpenQuotas(
    /**
     * With the page of this account over it. The screen names it here, too, when it opens its page once more after a
     * new start.
     */
    val account: AccountKey?,
)

/** What the person does on the list or on the page of an account. */
sealed interface OnQuotas {
    /** A tap on the row of this account opens its page over the list. */
    data class Open(val account: AccountKey) : OnQuotas

    /** They leave that page. **They have read what stood on it then,** also that nobody knows what became of a use. */
    data object Close : OnQuotas

    /** They want everything read now. */
    data object Refresh : OnQuotas

    /** Whether a finger is on the page. Nothing jumps under it. */
    data class Touched(val on: Boolean) : OnQuotas

    /** They have held the button of a saved reset for as long as it takes. */
    data class Held(
        /** The account of the button. */
        val account: AccountKey,
        /** The kind of its row. `null` for a row without one. */
        val kind: ResetKind?,
    ) : OnQuotas
}

/** The page. */
data class QuotasPage(
    /** The list. */
    val list: io.cortexkit.alfonso.bridge.quotas.Page,
    /** The account whose page lies over it. */
    val open: OpenAccount?,
    /**
     * What the paired computers are called, in the order of pairing. **Both pages name a computer by its key,** because
     * two can have the same name. Then each [name][ComputerName] has a mark, a few characters that tell the two apart.
     * One that isn't in here isn't paired any more.
     */
    val computers: List<QuotasComputer>,
)

/** A computer that the pages name. */
data class QuotasComputer(
    /** By what they name it. */
    val key: ComputerKey,
    /** What it's called. */
    val name: ComputerName,
)

/** An account whose page is open. */
data class OpenAccount(
    /** Which one. */
    val key: AccountKey,
    /** Its page. `null` until a computer has said something of the account. */
    val page: AccountPage?,
)
