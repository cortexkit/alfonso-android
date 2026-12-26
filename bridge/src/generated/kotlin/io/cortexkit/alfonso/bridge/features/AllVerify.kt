// Made by rust/phone-mirror from rust/phone-all/src/verify.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.verify.Said
import io.cortexkit.alfonso.bridge.verify.Sheet
import io.cortexkit.alfonso.bridge.verify.SheetId

/** Why the page opens. */
sealed interface OpenVerify {
    /** A computer asks. */
    data object ByItself : OpenVerify

    /** The person has tapped "A confirmation is waiting". */
    data class Alert(
        /** The computer that asks. */
        val computer: ComputerKey,
        /** What it calls the request. */
        val reference: String,
        /** Until when, by its clock. */
        val expiresAtMs: Long,
    ) : OpenVerify
}

/** What the person does on the page. */
sealed interface OnVerify {
    /** A touch on the sheet with this number. */
    data class Touch(val sheet: SheetId, val touch: io.cortexkit.alfonso.bridge.verify.Touch) : OnVerify

    /** The end of the review on this sheet was on the screen. */
    data class WasRead(val sheet: SheetId) : OnVerify
}

/** The page. It lies over every other one, and nobody can take a picture of it. */
data class VerifyPage(
    /** What a computer asks. `null` while the phone looks for the request of a tapped alert, and on the last page. */
    val sheet: Sheet?,
    /** The computer that asks. */
    val computer: ComputerName?,
    /** What there is to say about the last sheet, or about the alert. */
    val said: LastWord?,
)

/** A sentence that stays for a moment. */
data class LastWord(
    /** Rises with each one, so that the screen says each once. */
    val nth: Long,
    /** The computer that it's about. `null` when it isn't paired any more. */
    val computer: ComputerName?,
    /** What. */
    val what: Said,
)
