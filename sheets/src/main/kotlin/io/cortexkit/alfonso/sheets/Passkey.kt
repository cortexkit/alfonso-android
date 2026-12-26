package io.cortexkit.alfonso.sheets

import io.cortexkit.alfonso.bridge.AndroidEnd
import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.PasskeyGave
import io.cortexkit.alfonso.bridge.recovery.AskPasskey
import io.cortexkit.alfonso.bridge.recovery.Which
import io.cortexkit.alfonso.bridge.wipe

/**
 * What is asked of Android.
 *
 * @property json in the words of WebAuthn.
 * @property isNew the passkey is to be made.
 * @property onlyHere without a passkey on this phone, no page opens. Otherwise Android offers another device, too.
 */
internal class PasskeyAsk(val json: String, val isNew: Boolean, val onlyHere: Boolean)

/** Android's page for a passkey that gives a value. Tests play it. */
internal interface PasskeyPage<in S> {
    /**
     * Opens it, and takes a while for that. [says] hears how it has ended.
     *
     * @return asks to close it. When Android hasn't been called yet, it isn't, and [says] hears [AccountEnd.Closed]. **The page of a new
     *   passkey stays,** because Android would then say nothing more, also not that a passkey was made.
     */
    fun open(screen: S, ask: PasskeyAsk, says: (PasskeySays) -> Unit): () -> Unit
}

internal sealed interface PasskeySays {
    /**
     * There's one. The value stands in this text, which nobody can overwrite: Android has made it, and holds it, too. So nothing may keep it.
     */
    class Here(val json: String) : PasskeySays
    class Ended(val end: AccountEnd) : PasskeySays
}

/** A passkey that gives a value for an input: the one that locks the file of the recovery key, or that opens it. */
internal class PasskeyErrand<S>(
    override val number: Long,
    private val ask: AskPasskey,
    private val android: PasskeyPage<S>,
    private val random: (ByteArray) -> Unit,
    private val answer: (AndroidEnd) -> Unit,
) : Errand<S> {
    private val isNew = ask.which is Which.New
    override val kind = if (isNew) "new passkey" else "passkey with a value"

    /** From now on, a new passkey can be there without a word. */
    private var hasOpened = false

    override fun open(screen: S, opening: Opening) {
        if (!opening.mayShow()) return opening.ended(End.NotShown)
        hasOpened = true
        opening.shown(Shown.LivesOn, android.open(screen, forAndroid()) { opening.ended(end(it)) })
    }

    private fun forAndroid(): PasskeyAsk {
        fun new() = ByteArray(32).also(random)
        val input = ask.input.array
        return when (val which = ask.which) {
            Which.AnyHere -> PasskeyAsk(existingPasskey(null, input, new()), isNew = false, onlyHere = true)
            is Which.This -> PasskeyAsk(existingPasskey(which.credential.array, input, new()), isNew = false, which.onlyHere)
            is Which.New -> PasskeyAsk(newPasskey(which.shownAs, input, new(), user = new()), isNew = true, onlyHere = false)
        }
    }

    private fun end(says: PasskeySays): End = when (says) {
        is PasskeySays.Here -> readAnswer(says.json)?.let(::isThere) ?: another()
        is PasskeySays.Ended -> when (says.end) {
            AccountEnd.Closed -> decided(says.end, AndroidEnd.Cancelled)
            AccountEnd.NoneThere -> decided(says.end, AndroidEnd.NoneThere)
            AccountEnd.NoProvider, AccountEnd.NotSupported -> decided(says.end, AndroidEnd.NotOnThisPhone)
            // A second try could make a second passkey, and the first one may be there. So the person decides.
            AccountEnd.Interrupted if isNew -> gaveUp(says.end.inRecord)
            AccountEnd.Interrupted ->
                End.Undecided(says.end.inRecord, null, most = 1, waitsForReturn = false, gaveUp("${says.end.inRecord} again"))
            AccountEnd.AnotherKind -> another()
            AccountEnd.Refused, AccountEnd.Unknown -> gaveUp(says.end.inRecord)
        }
    }

    private fun isThere(it: PasskeyAnswer): End.Decided {
        val name = when (it.gave) {
            is PasskeyGave.Value -> "here, with a value"
            PasskeyGave.Nothing -> "here, without a value"
            PasskeyGave.CannotLock -> "here, and can't give a value"
        }
        // The sheet overwrites the value once the core has it.
        return End.Decided(name, unheard = { (it.gave as? PasskeyGave.Value)?.bytes?.wipe() }) {
            answer(AndroidEnd.Passkey(Bytes(it.credential), it.gave))
        }
    }

    /**
     * Android says that there's one, and nobody can read which. A new one was made all the same, and the person has to hear of it. Without an
     * id the core can't use it, and so it's one that can't lock anything.
     */
    private fun another(): End.Decided {
        val name = AccountEnd.AnotherKind.inRecord
        return if (isNew) End.Decided(name) { answer(AndroidEnd.Passkey(Bytes(ByteArray(0)), PasskeyGave.CannotLock)) } else gaveUp(name)
    }

    private fun decided(end: AccountEnd, says: AndroidEnd) = End.Decided(end.inRecord) { answer(says) }
    override fun gaveUp(name: String) = End.Decided(name) { answer(AndroidEnd.Failed) }

    /** The request for a file has a time limit, and the core takes the sheet back then. Until then a passkey can come that somebody has to hear of. */
    override fun silent() = if (isNew) End.Late else gaveUp("no answer")

    override fun takenBack() = if (isNew && hasOpened) End.Late else End.Decided("taken back") { answer(AndroidEnd.Cancelled) }
}
