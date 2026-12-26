package io.cortexkit.alfonso.sheets

import io.cortexkit.alfonso.bridge.AndroidEnd
import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.join.AndroidAnswer
import io.cortexkit.alfonso.bridge.join.Secret
import io.cortexkit.alfonso.bridge.recovery.AskPasskey
import io.cortexkit.alfonso.bridge.recovery.PasskeyId
import io.cortexkit.alfonso.bridge.recovery.Which
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.random.Random

/**
 * The same as [RandomWalkTest] for the pages that the recovery key needs, beside others. Whatever happens: nobody ends up with a passkey
 * of which Android has said something and the core doesn't know, "saved" is said exactly of the files that are there, and nothing that
 * was read stays in memory unless the core got it.
 */
class ForAFeatureWalkTest {
    @Test
    fun `whatever Android does, the core knows of every passkey and every file`() {
        val seen = HashMap<String, Int>()
        for (seed in 0 until 3_000) {
            val world = Features(seed, seen)
            try {
                world.lives()
            } catch (e: Throwable) {
                throw AssertionError("seed $seed: ${e.message}\n${world.story.takeLast(40).joinToString("\n")}", e)
            }
        }
        // A walk that never gets there would show nothing.
        for (what in listOf(
            "Passkey", "Saved", "Opened", "Cancelled", "Failed", "NoneThere", "NotOnThisPhone", "made after it was taken back",
            "saved after it was taken back", "gone at once", "deleted late", "forgotten", "never",
        )) {
            assertTrue("$what: ${seen[what]} of $seen", (seen[what] ?: 0) > 100)
        }
    }
}

private class Page

private class Features(seed: Int, private val seen: MutableMap<String, Int>) {
    private val random = Random(seed)
    private val time = PlayedTime()
    val story = ArrayList<String>()
    private val desk = Desk<Page>(time) { tells("record: $it") }

    private fun tells(what: String) {
        story += "${time.now} $what"
    }

    private fun counts(what: String) {
        seen.merge(what, 1, Int::plus)
    }

    private fun oneIn(times: Int) = random.nextInt(times) == 0
    private fun soon(most: Long, action: () -> Unit) = time.after(random.nextLong(most + 1), action)

    // ---- Our screen, and what lies over it ----

    private var screen = Page()
    private var isResumed = false
    private val covers = HashSet<Any>()
    private val visible = ArrayList<Cover>()

    private inner class Cover(val name: String) {
        fun appears() {
            assertEquals("two of Android's pages at a time", emptyList<String>(), visible.map { it.name })
            tells("$name appears")
            visible += this
            covers += this
            follows()
        }

        fun goes() {
            if (!visible.remove(this)) return
            tells("$name goes")
            covers -= this
            soon(200, ::follows)
        }
    }

    private fun follows() {
        if (covers.isEmpty() == isResumed) return
        isResumed = covers.isEmpty()
        if (isResumed) desk.resumed(screen) else desk.paused(screen)
    }

    private fun turns() {
        if (isResumed) desk.paused(screen)
        isResumed = false
        desk.destroyed(screen)
        screen = Page()
        soon(300, ::follows)
    }

    // ---- Android ----

    private inner class Sheet(val number: Long, val kind: String) {
        val answers = ArrayList<AndroidEnd?>()
        var isWanted = true
        lateinit var errand: Errand<Page>

        /** Android has made a passkey for it, and has said so. */
        var wasToldMade = false
        var isOutForEver = false

        /** The file at its place: 0 bytes, or all of them. */
        var file: Int? = null

        /** What was read for it. */
        val read = ArrayList<ByteArray>()

        fun hears(end: AndroidEnd?) {
            val what = end?.javaClass?.simpleName ?: "google"
            tells("sheet $number, $kind: $what")
            counts(what)
            if (!isWanted && end is AndroidEnd.Passkey && kind == "new") counts("made after it was taken back")
            if (!isWanted && end == AndroidEnd.Saved) counts("saved after it was taken back")
            answers += end
            if (isWanted) {
                isWanted = false
                changes()
            }
        }
    }

    private lateinit var opens: Sheet

    private val passkeys = object : PasskeyPage<Page> {
        override fun open(screen: Page, ask: PasskeyAsk, says: (PasskeySays) -> Unit): () -> Unit {
            assertTrue("it opens only on the screen in front", isResumed && screen === this@Features.screen)
            val sheet = opens
            val page = Cover("passkey for ${sheet.number}")
            var isCalled = false
            var isClosed = false
            fun says(made: Boolean, what: PasskeySays) = when (random.nextInt(6)) {
                0 -> {
                    counts("never")
                    sheet.isOutForEver = true
                }
                1 -> repeat(2) { soon(100_000) { said(sheet, made); says(what) } }
                2 -> soon(100_000) { said(sheet, made); says(what) }
                else -> soon(200) { said(sheet, made); says(what) }
            }
            soon(200) {
                if (isClosed) return@soon says(PasskeySays.Ended(AccountEnd.Closed))
                isCalled = true
                soon(500) {
                    if (isClosed && !ask.isNew) return@soon
                    if (oneIn(4)) return@soon says(false, PasskeySays.Ended(AccountEnd.entries.filter { it != AccountEnd.AnotherKind }.random(random)))
                    page.appears()
                    soon(60_000) {
                        if (page in visible) {
                            page.goes()
                            if (oneIn(3)) says(false, PasskeySays.Ended(AccountEnd.Closed)) else says(ask.isNew, PasskeySays.Here(ANSWER))
                        }
                    }
                }
            }
            return {
                isClosed = true
                if (isCalled && !ask.isNew && oneIn(2)) page.goes()
            }
        }
    }

    private fun said(sheet: Sheet, made: Boolean) {
        if (made) sheet.wasToldMade = true
    }

    private val dialogs = object : FileDialogs<Page> {
        override fun open(screen: Page, ask: FileAsk, says: (DialogSays) -> Unit): () -> Unit {
            assertTrue("it opens only on the screen in front", isResumed && screen === this@Features.screen)
            val sheet = opens
            val page = Cover("dialog for ${sheet.number}")
            var hasSaid = false
            fun ends(how: () -> DialogSays) {
                if (hasSaid) return
                hasSaid = true
                says(how())
                page.goes()
            }
            page.appears()
            soon(60_000) {
                ends {
                    if (oneIn(4)) return@ends DialogSays.Closed
                    if (ask is FileAsk.New) sheet.file = 0
                    DialogSays.Chosen(Chosen(sheet))
                }
            }
            // The person may have chosen in the same moment.
            return { soon(100) { ends { if (oneIn(3)) DialogSays.Chosen(Chosen(sheet).also { if (ask is FileAsk.New) sheet.file = 0 }) else DialogSays.Closed } } }
        }
    }

    private inner class Chosen(private val sheet: Sheet) : ChosenFile {
        private fun takes() = if (oneIn(5)) 90_000L else 500L

        override fun save(bytes: ByteArray, then: (Boolean) -> Unit): () -> Boolean {
            assertEquals("nothing begins for a sheet that has its answer", 0, sheet.answers.size)
            var isDone = false
            var isGivenUp = false
            if (oneIn(20)) sheet.isOutForEver = true else soon(takes()) {
                isDone = !isGivenUp && !oneIn(5)
                if (isGivenUp) counts("deleted late")
                sheet.file = if (isDone) bytes.size else null
                soon(50) { then(isDone) }
            }
            return {
                isGivenUp = !isDone
                isGivenUp
            }
        }

        override fun read(most: Long, then: (ByteArray?) -> Unit) = soon(takes()) {
            then(if (oneIn(5)) null else ByteArray(9) { 3 }.also { sheet.read += it })
        }

        override fun forget() = soon(500) {
            assertEquals("only an empty one", 0, sheet.file)
            counts("forgotten")
            sheet.file = null
        }
    }

    private val google = object : AccountPage<Page> {
        override fun open(screen: Page, ask: AccountAsk, says: (AccountSays) -> Unit): () -> Unit {
            val page = Cover("google")
            page.appears()
            soon(20_000) {
                page.goes()
                says(AccountSays.Google(Secret("t")))
            }
            return {}
        }
    }

    // ---- The core ----

    private val sheets = ArrayList<Sheet>()
    private var last = 0L

    private val follower = Follower<Sheet, Page>(desk) { it.errand }

    /** The desk hears of it a little later. What has come and gone in between is never in the list for it. */
    private fun changes() = soon(30) { follower.sheetsAre(wanted()) }
    private fun wanted() = sheets.filter { it.isWanted }

    private fun takesBack(sheet: Sheet) {
        tells("sheet ${sheet.number} is taken back")
        sheet.isWanted = false
        changes()
    }

    private fun asks() {
        val sheet = Sheet(++last, listOf("new", "new", "old", "save", "save", "open", "google").random(random))
        fun passkey(which: Which) = PasskeyErrand(sheet.number, AskPasskey(PasskeyId(last), which, Bytes(ByteArray(32))), passkeys, random::nextBytes, sheet::hears)
        val errand = when (sheet.kind) {
            "new" -> passkey(Which.New("a name"))
            "old" -> passkey(Which.AnyHere)
            "save" -> SaveErrand(sheet.number, "a name", ByteArray(5) { 1 }, dialogs, sheet::hears)
            "open" -> OpenErrand(sheet.number, 9, dialogs, sheet::hears)
            else -> AccountErrand(sheet.number, AccountAsk.Google(Secret("n")), google) { _: AndroidAnswer -> sheet.hears(null) }
        }
        // The played pages have to know for which sheet they open.
        sheet.errand = object : Errand<Page> by errand {
            override fun open(screen: Page, opening: Opening) {
                opens = sheet
                errand.open(screen, opening)
            }
        }
        tells("sheet ${sheet.number} is a ${sheet.kind}")
        sheets += sheet
        changes()
        // The core gives only the sheets of features one by one.
        if (sheet.kind != "google") soon(30) {
            if (!sheet.isWanted && sheet.answers.isEmpty()) counts("gone at once")
            follower.wasAsked(sheet, wanted())
        }
    }

    private fun something() {
        when (random.nextInt(8)) {
            0, 1, 2 -> {
                asks()
                if (oneIn(10)) takesBack(sheets.last())
            }
            3, 4 -> sheets.filter { it.isWanted }.randomOrNull(random)?.let(::takesBack)
            5 -> turns()
            6 -> {
                val otherApp = Any()
                covers += otherApp
                follows()
                soon(20_000) {
                    covers -= otherApp
                    follows()
                }
            }
            else -> if (oneIn(4)) {
                sheets.filter { it.isWanted }.forEach(::takesBack)
                last = 0
            }
        }
    }

    fun lives() {
        follows()
        repeat(40) {
            something()
            time.live(random.nextLong(if (oneIn(3)) 40_000 else 2_000))
        }
        time.live(3_600_000)
        assertTrue(isResumed)
        for (sheet in sheets) {
            val what = "sheet ${sheet.number}, ${sheet.kind}"
            if (sheet.kind == "google") {
                assertTrue("$what has too many answers", sheet.answers.size <= 1)
                continue
            }
            // A new passkey, and a file that was taken back while it was written, wait for a word that never came.
            if (!sheet.isOutForEver || sheet.answers.isNotEmpty()) assertEquals("$what: answers", 1, sheet.answers.size)
            if (sheet.wasToldMade) assertTrue("$what: a passkey of which nobody knows", sheet.answers.single() is AndroidEnd.Passkey)
            if (sheet.kind == "save" && !sheet.isOutForEver) {
                assertEquals("$what: ${sheet.answers}", if (sheet.answers.single() == AndroidEnd.Saved) 5 else null, sheet.file)
            }
            val given = sheet.answers.filterIsInstance<AndroidEnd.Opened>().map { it.bytes.bytes.array }
            for (bytes in sheet.read) assertTrue("$what: bytes that stay", given.any { it === bytes } || bytes.all { it == 0.toByte() })
        }
    }

    private companion object {
        const val ANSWER = "{\"id\":\"AQ\",\"clientExtensionResults\":{\"prf\":{\"enabled\":true}}}"
    }
}
