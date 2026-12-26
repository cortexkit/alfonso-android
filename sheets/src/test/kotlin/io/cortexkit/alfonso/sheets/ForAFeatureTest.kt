package io.cortexkit.alfonso.sheets

import androidx.credentials.exceptions.CreateCredentialCancellationException
import androidx.credentials.exceptions.CreateCredentialCustomException
import androidx.credentials.exceptions.CreateCredentialException
import androidx.credentials.exceptions.CreateCredentialInterruptedException
import androidx.credentials.exceptions.CreateCredentialNoCreateOptionException
import androidx.credentials.exceptions.CreateCredentialProviderConfigurationException
import androidx.credentials.exceptions.CreateCredentialUnknownException
import androidx.credentials.exceptions.CreateCredentialUnsupportedException
import androidx.credentials.exceptions.domerrors.NotAllowedError
import androidx.credentials.exceptions.publickeycredential.CreatePublicKeyCredentialDomException
import io.cortexkit.alfonso.bridge.AndroidEnd
import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.PasskeyGave
import io.cortexkit.alfonso.bridge.recovery.AskPasskey
import io.cortexkit.alfonso.bridge.recovery.PasskeyId
import io.cortexkit.alfonso.bridge.recovery.Which
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The core wants to know how these pages have ended, also when it has taken the sheet back. Each rule by itself. */
class ForAFeatureTest {
    private val time = PlayedTime()
    private val record = ArrayList<String>()
    private val desk = Desk<String>(time, record::add)
    private val heard = ArrayList<String>()
    private val ends = ArrayList<AndroidEnd>()
    private var errands: List<Errand<String>> = emptyList()

    // ---- Android ----

    private class OpenPasskey(val ask: PasskeyAsk, val says: (PasskeySays) -> Unit, var isClosed: Boolean = false)

    private val passkeys = ArrayList<OpenPasskey>()
    private val passkeyPage = object : PasskeyPage<String> {
        override fun open(screen: String, ask: PasskeyAsk, says: (PasskeySays) -> Unit): () -> Unit {
            val page = OpenPasskey(ask, says).also(passkeys::add)
            return { page.isClosed = true }
        }
    }

    private class OpenDialog(val ask: FileAsk, val says: (DialogSays) -> Unit, var isClosed: Boolean = false)

    private val dialogs = ArrayList<OpenDialog>()
    private val fileDialogs = object : FileDialogs<String> {
        override fun open(screen: String, ask: FileAsk, says: (DialogSays) -> Unit): () -> Unit {
            val dialog = OpenDialog(ask, says).also(dialogs::add)
            return { dialog.isClosed = true }
        }
    }

    private class PlayedFile(var isSavedAlready: Boolean = false) : ChosenFile {
        var written: ByteArray? = null
        var isSaved: (Boolean) -> Unit = {}
        var isGivenUp = false
        var most: Long? = null
        var isRead: (ByteArray?) -> Unit = {}
        var isForgotten = false

        override fun save(bytes: ByteArray, then: (Boolean) -> Unit): () -> Boolean {
            written = bytes
            isSaved = then
            return {
                isGivenUp = !isSavedAlready
                isGivenUp
            }
        }

        override fun read(most: Long, then: (ByteArray?) -> Unit) {
            this.most = most
            isRead = then
        }

        override fun forget() {
            isForgotten = true
        }
    }

    // ---- The core ----

    private fun sheet(number: Long, make: ((AndroidEnd) -> Unit) -> Errand<String>): Errand<String> {
        lateinit var errand: Errand<String>
        errand = make { end ->
            ends += end
            heard += "$number ${word(end)}"
            errands = errands.filterNot { it === errand }
            desk.wanted(errands)
        }
        return errand
    }

    private var randoms = 0
    private val input = Bytes(ByteArray(32) { 9 })
    private fun passkey(number: Long, which: Which) = sheet(number) { answer ->
        PasskeyErrand(number, AskPasskey(PasskeyId(number), which, input), passkeyPage, { it.fill((++randoms).toByte()) }, answer)
    }

    private fun new(number: Long) = passkey(number, Which.New("CortexKit recovery 3f9ca1d2"))
    private fun old(number: Long, onlyHere: Boolean = true) = passkey(number, Which.This(Bytes(byteArrayOf(1)), onlyHere))
    private val key = ByteArray(100) { 7 }
    private fun save(number: Long) = sheet(number) { SaveErrand(number, "garden.ckrecovery", key, fileDialogs, it) }
    private fun open(number: Long) = sheet(number) { OpenErrand(number, most = 9, fileDialogs, it) }

    private fun word(end: AndroidEnd) = when (end) {
        is AndroidEnd.Passkey -> "passkey ${end.credential.array.toList()} " + when (val gave = end.gave) {
            is PasskeyGave.Value -> "value ${gave.bytes.bytes.array.toList()}"
            PasskeyGave.Nothing -> "nothing"
            PasskeyGave.CannotLock -> "can't"
        }
        is AndroidEnd.Opened -> "opened ${end.bytes.bytes.array.toList()}"
        AndroidEnd.NoneThere -> "none there"
        AndroidEnd.NotOnThisPhone -> "not on this phone"
        AndroidEnd.Saved -> "saved"
        AndroidEnd.Cancelled -> "cancelled"
        AndroidEnd.Failed -> "failed"
    }

    private fun asks(vararg errands: Errand<String>) {
        this.errands = errands.toList()
        desk.wanted(this.errands)
        time.live(50)
    }

    private fun awayFor(span: Long) {
        desk.paused("one")
        time.live(span)
        desk.resumed("one")
    }

    private val here = PasskeySays.Here("{\"rawId\":\"AQ\",\"clientExtensionResults\":{\"prf\":{\"results\":{\"first\":\"BQY\"}}}}")

    // ---- Passkeys ----

    @Test
    fun `every end of a passkey, and what each question asks for`() {
        val ends = mapOf(
            AccountEnd.Closed to ("cancelled" to "cancelled"), AccountEnd.NoneThere to ("none there" to "none there"),
            AccountEnd.NoProvider to ("not on this phone" to "not on this phone"),
            AccountEnd.NotSupported to ("not on this phone" to "not on this phone"),
            // Android has made one, and nobody can read which. The person has to hear that it's there.
            AccountEnd.AnotherKind to ("failed" to "passkey [] can't"),
            AccountEnd.Refused to ("failed" to "failed"), AccountEnd.Unknown to ("failed" to "failed"),
        )
        assertEquals(AccountEnd.entries.toSet() - AccountEnd.Interrupted, ends.keys)
        desk.resumed("one")
        for ((end, words) in ends) {
            for ((errand, word) in listOf(old(1) to words.first, new(1) to words.second)) {
                asks(errand)
                passkeys.last().says(PasskeySays.Ended(end))
                assertEquals("$end", "1 $word", heard.last())
            }
        }
        val before = passkeys.size
        for (errand in listOf(passkey(1, Which.AnyHere), old(1), old(1, onlyHere = false), new(1))) {
            asks(errand)
            passkeys.last().says(here)
            assertEquals("1 passkey [1] value [5, 6]", heard.last())
        }
        val asked = passkeys.drop(before).map { it.ask }
        assertEquals(listOf(true, true, false, false), asked.map { it.onlyHere })
        assertEquals(listOf(false, false, false, true), asked.map { it.isNew })
        assertEquals(listOf(false, true, true, false), asked.map { "\"allowCredentials\":[{\"type\":\"public-key\",\"id\":\"AQ\"}]" in it.json })
        assertTrue("CortexKit recovery 3f9ca1d2" in asked.last().json)
        // Of two new ones with the same user, the second would replace the first.
        asks(new(1))
        val users = passkeys.takeLast(2).map { Regex("\"user\":\\{\"id\":\"([^\"]+)\"").find(it.ask.json)!!.groupValues[1] }
        val challenges = passkeys.takeLast(2).map { Regex("\"challenge\":\"([^\"]+)\"").find(it.ask.json)!!.groupValues[1] }
        assertEquals("$users $challenges", 4, (users + challenges).toSet().size)
    }

    @Test
    fun `a new passkey whose answer can't be read is there all the same`() {
        desk.resumed("one")
        asks(new(1))
        passkeys.last().says(PasskeySays.Here("{}"))
        asks(old(2))
        passkeys.last().says(PasskeySays.Here("{}"))
        assertEquals(listOf("1 passkey [] can't", "2 failed"), heard)
    }

    @Test
    fun `every exception for a new passkey has its meaning`() {
        val expected = listOf<Pair<CreateCredentialException, AccountEnd>>(
            CreateCredentialCancellationException("words") to AccountEnd.Closed,
            CreateCredentialNoCreateOptionException("words") to AccountEnd.NoProvider,
            CreateCredentialProviderConfigurationException("words") to AccountEnd.NoProvider,
            CreateCredentialUnsupportedException("words") to AccountEnd.NotSupported,
            CreateCredentialInterruptedException("words") to AccountEnd.Interrupted,
            CreatePublicKeyCredentialDomException(NotAllowedError(), "words") to AccountEnd.Refused,
            CreateCredentialUnknownException("words") to AccountEnd.Unknown,
            CreateCredentialCustomException("a.type.of.its.own", "words") to AccountEnd.Unknown,
        )
        for ((exception, end) in expected) assertEquals(exception.javaClass.simpleName, end, whyNotMade(exception))
    }

    @Test
    fun `an interrupted question for an old passkey is asked again, and one for a new passkey never is`() {
        desk.resumed("one")
        asks(old(1))
        passkeys.last().says(PasskeySays.Ended(AccountEnd.Interrupted))
        time.live(SETTLES + 50)
        assertEquals(2, passkeys.size)
        passkeys.last().says(PasskeySays.Ended(AccountEnd.Interrupted))
        assertEquals(listOf("1 failed"), heard)
        asks(new(2))
        passkeys.last().says(PasskeySays.Ended(AccountEnd.Interrupted))
        time.live(60_000)
        assertEquals(listOf("1 failed", "2 failed"), heard)
        assertEquals(3, passkeys.size)
    }

    @Test
    fun `a new passkey that is made after its sheet was taken back is told all the same, once`() {
        desk.resumed("one")
        asks(new(1))
        desk.paused("one")
        asks(old(2))
        time.live(60_000)
        assertEquals("google's page is still there", 1, passkeys.size)
        desk.resumed("one")
        time.live(SETTLES + 50)
        assertEquals("the next one doesn't wait for a word that may never come", 2, passkeys.size)
        assertEquals(emptyList<String>(), heard)
        passkeys[0].says(here)
        assertEquals(listOf("1 passkey [1] value [5, 6]"), heard)
        passkeys[0].says(here)
        passkeys[1].says(PasskeySays.Ended(AccountEnd.Closed))
        assertEquals(listOf("1 passkey [1] value [5, 6]", "2 cancelled"), heard)
    }

    @Test
    fun `a new passkey without a word isn't answered, and its word counts at any time`() {
        for (isTakenBack in listOf(false, true)) {
            desk.resumed("one")
            asks(new(1), old(2))
            time.live(GIVES_UP)
            assertEquals(emptyList<String>(), heard)
            assertFalse("${passkeys.last().ask.json}: the next one opens", passkeys.last().ask.isNew)
            passkeys.last().says(PasskeySays.Ended(AccountEnd.NoneThere))
            time.live(600_000)
            assertEquals("it isn't asked a second time", 1, passkeys.count { it.ask.isNew })
            if (isTakenBack) asks()
            passkeys.first().says(here)
            assertEquals(listOf("2 none there", "1 passkey [1] value [5, 6]"), heard)
            heard.clear()
            passkeys.clear()
        }
    }

    @Test
    fun `an old passkey that is taken back is closed, and the core hears that nothing has happened`() {
        desk.resumed("one")
        asks(old(1))
        asks()
        assertTrue(passkeys[0].isClosed)
        time.live(MAY_STILL_COME)
        assertEquals(listOf("1 cancelled"), heard)
        passkeys[0].says(here)
        assertEquals(1, heard.size)

        asks(old(2))
        asks()
        passkeys[1].says(here)
        assertEquals("it was said before the page was gone", "2 passkey [1] value [5, 6]", heard.last())
    }

    @Test
    fun `half a minute without a word is a failure for everything but a new passkey`() {
        desk.resumed("one")
        for (errand in listOf(old(1), save(1), open(1))) {
            asks(errand)
            awayFor(3_600_000)
            time.live(GIVES_UP)
            assertEquals("1 failed", heard.last())
        }
        assertEquals(3, heard.size)
        assertTrue(passkeys[0].isClosed && dialogs.all { it.isClosed })
    }

    // ---- Never opened ----

    @Test
    fun `whatever is taken back before it opens is answered at once`() {
        asks(new(1), old(2), save(3), open(4))
        asks()
        assertEquals(listOf("1 cancelled", "2 cancelled", "3 cancelled", "4 cancelled"), heard)
        time.live(600_000)
        assertEquals(4, heard.size)
        assertEquals(0, passkeys.size + dialogs.size)
    }

    /** The core's list only shows how it is now. */
    @Test
    fun `a sheet that was taken back before anybody saw it is answered once, and one that was seen isn't answered here`() {
        val makes = HashMap<Any, Errand<String>>()
        val follower = Follower<Any, String>(desk) { makes.getValue(it) }
        val (unseen, seen, open) = List(3) { Any() }
        makes[unseen] = sheet(1) { SaveErrand(1, "a name", key, fileDialogs, it) }
        makes[seen] = new(2)
        makes[open] = open(3)
        desk.resumed("one")
        follower.wasAsked(unseen, now = emptyList())
        assertEquals(listOf("1 cancelled"), heard)

        follower.sheetsAre(listOf(seen))
        time.live(50)
        follower.sheetsAre(emptyList())
        follower.wasAsked(seen, now = emptyList())
        assertEquals("a passkey may still come of it", 1, heard.size)
        passkeys.last().says(here)
        assertEquals("2 passkey [1] value [5, 6]", heard.last())

        follower.wasAsked(open, now = listOf(open))
        follower.sheetsAre(listOf(open))
        assertEquals("the list can come later than the question", 1, dialogs.size)
        dialogs.last().says(DialogSays.Closed)
        assertEquals(listOf("1 cancelled", "2 passkey [1] value [5, 6]", "3 cancelled"), heard)
    }

    // ---- Files ----

    @Test
    fun `it's saved when the place has said so, and only then`() {
        desk.resumed("one")
        val file = PlayedFile()
        asks(save(1))
        assertEquals("garden.ckrecovery", (dialogs.last().ask as FileAsk.New).name)
        dialogs.last().says(DialogSays.Chosen(file))
        assertTrue(file.written === key)
        assertEquals(emptyList<String>(), heard)
        file.isSaved(true)
        assertEquals(listOf("1 saved"), heard)

        val full = PlayedFile()
        asks(save(2))
        dialogs.last().says(DialogSays.Chosen(full))
        full.isSaved(false)
        asks(save(3))
        dialogs.last().says(DialogSays.Closed)
        asks(save(4))
        dialogs.last().says(DialogSays.NoDialog)
        assertEquals(listOf("2 failed", "3 cancelled", "4 failed"), heard.drop(1))
    }

    @Test
    fun `a place that is chosen after the sheet was taken back gets nothing, and its empty file goes`() {
        desk.resumed("one")
        asks(save(1))
        desk.paused("one")
        asks()
        assertTrue(dialogs.last().isClosed)
        val new = PlayedFile()
        dialogs.last().says(DialogSays.Chosen(new))
        assertTrue(new.written == null && new.isForgotten)

        desk.resumed("one")
        asks(open(2))
        desk.paused("one")
        asks()
        val old = PlayedFile()
        dialogs.last().says(DialogSays.Chosen(old))
        assertTrue("a file of the person is never deleted", old.most == null && !old.isForgotten)
        assertEquals(listOf("1 cancelled", "2 cancelled"), heard)
    }

    @Test
    fun `a place that is chosen after the core has heard a failure gets nothing either`() {
        desk.resumed("one")
        asks(save(1))
        time.live(GIVES_UP)
        val file = PlayedFile()
        dialogs.last().says(DialogSays.Chosen(file))
        assertTrue(file.written == null && file.isForgotten)
        assertEquals(listOf("1 failed"), heard)
    }

    @Test
    fun `what is being written when the sheet is taken back is told, however long it takes`() {
        desk.resumed("one")
        for ((isSaved, word) in listOf(true to "1 saved", false to "1 failed")) {
            val file = PlayedFile()
            asks(save(1))
            dialogs.last().says(DialogSays.Chosen(file))
            asks()
            time.live(600_000)
            assertEquals(null, heard.lastOrNull().takeIf { it == word })
            assertFalse(file.isGivenUp)
            file.isSaved(isSaved)
            assertEquals(word, heard.last())
        }
    }

    @Test
    fun `a place that hangs is given up, unless the file is there in this moment`() {
        desk.resumed("one")
        for ((isThere, word) in listOf(false to "1 failed", true to "1 saved")) {
            val file = PlayedFile(isSavedAlready = isThere)
            asks(save(1))
            dialogs.last().says(DialogSays.Chosen(file))
            time.live(GIVES_UP - 51)
            assertFalse(heard.lastOrNull() == word)
            time.live(51)
            assertEquals(word, heard.last())
            assertEquals(!isThere, file.isGivenUp)
            file.isSaved(isThere)
        }
        assertEquals(2, heard.size)
    }

    @Test
    fun `a file is opened, and bytes that nobody hears of are overwritten`() {
        desk.resumed("one")
        val file = PlayedFile()
        asks(open(1))
        dialogs.last().says(DialogSays.Chosen(file))
        assertEquals(9L, file.most)
        file.isRead(byteArrayOf(1, 2))
        assertEquals(listOf("1 opened [1, 2]"), heard)

        asks(open(2))
        dialogs.last().says(DialogSays.Chosen(file))
        file.isRead(null)
        assertEquals("2 failed", heard.last())

        for (isTakenBack in listOf(false, true)) {
            asks(open(3))
            dialogs.last().says(DialogSays.Chosen(file))
            if (isTakenBack) asks()
            time.live(GIVES_UP)
            assertEquals(if (isTakenBack) "3 cancelled" else "3 failed", heard.last())
            val late = byteArrayOf(1, 2)
            file.isRead(late)
            assertEquals(listOf<Byte>(0, 0), late.toList())
        }
        assertEquals(4, heard.size)
    }

    @Test
    fun `a value that nobody hears of is overwritten`() {
        lateinit var said: End
        val errand = PasskeyErrand(1, AskPasskey(PasskeyId(1), Which.AnyHere, input), passkeyPage, {}, ends::add)
        errand.open(
            "one",
            object : Opening {
                override fun mayShow() = true
                override fun isWaitedFor() = true
                override fun shown(how: Shown, close: () -> Unit) = Unit
                override fun ended(end: End) {
                    said = end
                }
            },
        )
        passkeys.last().says(here)
        val decided = said as End.Decided
        decided.tell()
        val value = ((ends.single() as AndroidEnd.Passkey).gave as PasskeyGave.Value).bytes.bytes.array
        assertEquals(listOf<Byte>(5, 6), value.toList())
        decided.unheard()
        assertEquals(listOf<Byte>(0, 0), value.toList())
    }

    @Test
    fun `nothing of a passkey or a file is in the record`() {
        desk.resumed("one")
        asks(new(1))
        passkeys.last().says(here)
        asks(save(2))
        val file = PlayedFile()
        dialogs.last().says(DialogSays.Chosen(file))
        file.isSaved(true)
        assertEquals(listOf("new passkey: here, with a value", "file to save: saved"), record)
    }
}
