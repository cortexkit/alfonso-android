package io.cortexkit.alfonso.sheets

import io.cortexkit.alfonso.bridge.join.AndroidAnswer
import io.cortexkit.alfonso.bridge.join.Secret

/** What is asked of Android's list of passkeys and accounts. */
internal sealed interface AccountAsk {
    /** The options exactly as the account's service has written them. */
    class Passkey(val options: Secret) : AccountAsk

    /** The nonce has to come back in the token. */
    class Google(val nonce: Secret) : AccountAsk
}

/** Android's page with passkeys, or Google's with accounts. Tests play it. */
internal interface AccountPage<in S> {
    /**
     * Opens it, and takes a while for that. [says] hears how it has ended.
     *
     * @return asks to close it. Nobody promises that it closes, or that it says anything after that.
     */
    fun open(screen: S, ask: AccountAsk, says: (AccountSays) -> Unit): () -> Unit
}

internal sealed interface AccountSays {
    /** The answer of the passkey, as the JSON that Android gives. */
    class Passkey(val json: Secret) : AccountSays

    /** The ID token and nothing else: the name and the picture stay where they are. */
    class Google(val token: Secret) : AccountSays

    class Ended(val end: AccountEnd) : AccountSays
}

/** Why nothing came. Android has no numbers for it, so the record gets these names. */
internal enum class AccountEnd(val inRecord: String) {
    Closed("closed"),
    NoneThere("none there"),
    NoProvider("no provider"),
    NotSupported("not supported"),
    Interrupted("interrupted"),
    /** What came is neither a passkey nor a Google account, or it can't be read. */
    AnotherKind("another kind"),
    /** The rules for passkeys have refused it, for example because the service's web page doesn't name this app. */
    Refused("refused"),
    Unknown("unknown"),
}

/** The person signs in with a passkey or with Google. */
internal class AccountErrand<S>(
    override val number: Long,
    private val ask: AccountAsk,
    private val android: AccountPage<S>,
    private val answer: (AndroidAnswer) -> Unit,
) : Errand<S> {
    override val kind = when (ask) {
        is AccountAsk.Passkey -> "passkey"
        is AccountAsk.Google -> "google"
    }

    override fun open(screen: S, opening: Opening) =
        if (opening.mayShow()) {
            opening.shown(Shown.LivesOn, android.open(screen, ask) { opening.ended(end(it)) })
        } else {
            opening.ended(End.NotShown)
        }

    private fun end(says: AccountSays): End = when (says) {
        is AccountSays.Passkey ->
            if (ask is AccountAsk.Passkey) End.Decided("here") { answer(AndroidAnswer.Passkey(says.json)) } else gaveUp(AccountEnd.AnotherKind.inRecord)
        is AccountSays.Google ->
            if (ask is AccountAsk.Google) End.Decided("here") { answer(AndroidAnswer.Google(says.token)) } else gaveUp(AccountEnd.AnotherKind.inRecord)
        is AccountSays.Ended -> when (says.end) {
            AccountEnd.Closed -> End.Decided(says.end.inRecord) { answer(AndroidAnswer.Cancelled) }
            AccountEnd.Interrupted ->
                End.Undecided(says.end.inRecord, null, most = 1, waitsForReturn = false, gaveUp("${says.end.inRecord} again"))
            AccountEnd.NoneThere, AccountEnd.NoProvider, AccountEnd.NotSupported, AccountEnd.AnotherKind, AccountEnd.Refused, AccountEnd.Unknown ->
                gaveUp(says.end.inRecord)
        }
    }

    override fun gaveUp(name: String) = End.Decided(name) { answer(AndroidAnswer.NotAvailable) }
}
