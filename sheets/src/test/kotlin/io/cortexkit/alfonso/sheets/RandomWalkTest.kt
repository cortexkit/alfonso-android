package io.cortexkit.alfonso.sheets

import io.cortexkit.alfonso.bridge.join.AndroidAnswer
import io.cortexkit.alfonso.bridge.join.Secret
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.security.Signature
import kotlin.random.Random

/**
 * Sheets come, go and are replaced, screens are made anew at any moment, and Android's ends come late, twice or never. Whatever happens:
 * at most one of Android's pages at a time, at most one answer for each sheet, none for one that was taken back, and none hangs.
 */
class RandomWalkTest {
    @Test
    fun `whatever Android does, each sheet gets one answer or none that it shouldn't have`() {
        val seen = HashMap<String, Int>()
        for (seed in 0 until 3_000) {
            val world = World(seed, seen)
            try {
                world.lives()
            } catch (e: Throwable) {
                throw AssertionError("seed $seed: ${e.message}\n${world.story.takeLast(40).joinToString("\n")}", e)
            }
        }
        // A walk that never gets there would show nothing.
        for (what in listOf("passed", "cancelled", "failed", "no screen lock", "available", "not available", "taken back", "turned", "never", "twice", "address")) {
            assertTrue("$what: ${seen[what]}", (seen[what] ?: 0) > 100)
        }
        assertTrue("hardware that was busy twice in a row is rare: ${seen["not now"]}", (seen["not now"] ?: 0) > 5)
    }
}

private class Screen(val number: Int)

private class World(seed: Int, private val seen: MutableMap<String, Int>) {
    private val random = Random(seed)
    private val time = PlayedTime()
    val story = ArrayList<String>()
    private val desk = Desk<Screen>(time) { tells("record: $it") }

    private fun tells(what: String) {
        story += "${time.now} $what"
    }

    private fun counts(what: String) {
        seen.merge(what, 1, Int::plus)
    }

    private fun oneIn(times: Int) = random.nextInt(times) == 0
    private fun soon(most: Long, action: () -> Unit) = time.after(random.nextLong(most + 1), action)

    // ---- Android ----

    private var screen = Screen(0)
    private var isResumed = false

    /** What lies over our screen: another app, Google's page, a browser. */
    private val covers = HashSet<Any>()

    /** The pages that were opened for the core and that a person can see. */
    private val visible = ArrayList<PlayedPage>()

    private inner class PlayedPage(val name: String, val covering: Boolean) {
        val isVisible get() = this in visible

        fun appears() {
            assertEquals("two of Android's pages at a time", emptyList<String>(), visible.map { it.name })
            tells("$name appears")
            visible += this
            if (covering) covers += this
            follows()
        }

        fun goes() {
            if (!visible.remove(this)) return
            tells("$name goes")
            covers -= this
            // The word about it can come before or after our screen is in front again.
            soon(200, ::follows)
        }
    }

    /** Our screen is in front exactly when nothing lies over it. */
    private fun follows() {
        if (covers.isEmpty() == isResumed) return
        isResumed = covers.isEmpty()
        tells(if (isResumed) "screen ${screen.number} is in front" else "screen ${screen.number} isn't in front")
        if (isResumed) return desk.resumed(screen)
        desk.paused(screen)
        if (oneIn(4)) return
        closesFingers()
    }

    private fun closesFingers() {
        for (page in fingers.filter { it.page.isVisible }) {
            page.page.goes()
            page.says(FingerSays.Ended(FingerNumber.CANCELED))
        }
    }

    /** The phone is turned. Android makes the screen anew, also while something lies over it. */
    private fun turns() {
        counts("turned")
        if (isResumed) desk.paused(screen)
        isResumed = false
        // Before or after the old screen is gone.
        if (oneIn(2)) closesFingers()
        desk.destroyed(screen)
        closesFingers()
        screen = Screen(screen.number + 1)
        tells("the phone is turned")
        soon(300, ::follows)
    }

    /** What Android has to say comes late, twice or never. */
    private fun <T> unreliable(never: Boolean = true, says: (T) -> Unit): (T) -> Unit = { what ->
        when (random.nextInt(8)) {
            0 -> if (never) counts("never") else says(what)
            1 -> {
                counts("twice")
                soon(3_000) { says(what) }
                soon(3_000) { says(what) }
            }
            2 -> soon(5_000) { says(what) }
            3 -> says(what)
            else -> soon(300) { says(what) }
        }
    }

    private inner class Finger(val page: PlayedPage, val says: (FingerSays) -> Unit)

    private val fingers = ArrayList<Finger>()

    private val finger = object : FingerPage<Screen> {
        override fun open(screen: Screen, words: FingerWords, signature: Signature, says: (FingerSays) -> Unit): () -> Unit {
            assertTrue("it opens only on the screen in front", isResumed && screen === this@World.screen)
            val page = PlayedPage("finger on ${screen.number}", covering = false)
            val finger = Finger(page, unreliable(says = says))
            fingers += finger
            page.appears()
            lateinit var decides: () -> Unit
            decides = {
                when {
                    !page.isVisible -> {}
                    !isResumed -> soon(20_000, decides)
                    else -> {
                        page.goes()
                        // As long as our screen stays in front, Android always says what came of it.
                        unreliable(never = false, says)(if (oneIn(3)) FingerSays.Passed(signature) else FingerSays.Ended(NUMBERS.random(random)))
                    }
                }
            }
            soon(40_000, decides)
            return {
                if (page.isVisible) {
                    page.goes()
                    finger.says(FingerSays.Ended(FingerNumber.CANCELED))
                }
            }
        }
    }

    private val accounts = object : AccountPage<Screen> {
        override fun open(screen: Screen, ask: AccountAsk, says: (AccountSays) -> Unit): () -> Unit {
            assertTrue("it opens only on the screen in front", isResumed && screen === this@World.screen)
            val page = PlayedPage("account on ${screen.number}", covering = true)
            val end = unreliable(says = says)
            fun result() = when {
                !oneIn(3) -> AccountSays.Ended(AccountEnd.entries.random(random))
                oneIn(6) -> if (ask is AccountAsk.Google) AccountSays.Passkey(Secret("{}")) else AccountSays.Google(Secret("t"))
                else -> if (ask is AccountAsk.Google) AccountSays.Google(Secret("t")) else AccountSays.Passkey(Secret("{}"))
            }
            var isCancelled = false
            soon(if (oneIn(10)) 40_000 else 5_000) {
                if (isCancelled) return@soon
                if (oneIn(5)) return@soon end(AccountSays.Ended(AccountEnd.entries.random(random)))
                page.appears()
                soon(60_000) {
                    if (page.isVisible) {
                        page.goes()
                        end(result())
                    }
                }
            }
            return {
                isCancelled = true
                // Some of Google's pages can be closed, others stay until the person does it.
                if (page.isVisible && oneIn(2)) page.goes()
            }
        }
    }

    private val browsers = object : Browsers<Screen> {
        override fun find(then: (Browser) -> Unit) = soon(2_000) { then(Browser("some.browser", isTab = oneIn(2))) }

        override fun open(screen: Screen, address: Secret, browser: Browser): Boolean {
            assertTrue("it opens only on the screen in front", isResumed && screen === this@World.screen)
            if (oneIn(10)) return false
            val sheet = sheets.first { it.address == address }
            sheet.isElsewhere = !browser.isTab
            val page = PlayedPage("browser on ${screen.number}", covering = true)
            // Android takes our screen out of front at once, and the browser may start behind that for as long as it likes.
            soon(500) {
                page.appears()
                soon(60_000) {
                    if (oneIn(3)) {
                        counts("address")
                        sheet.hasAddress = true
                        desk.addressCame()
                        // The core may find out that the address is worth nothing, and then the sheet stays.
                        if (!oneIn(4)) soon(5_000) { takesBack(sheet) }
                    }
                    page.goes()
                }
            }
            return true
        }
    }

    // ---- The core ----

    private inner class Sheet(val number: Long) {
        val address = Secret("https://github.com/login?${sheets.size}")
        var answers = 0
        var isWanted = true
        /** From now on the desk knows it: nobody needs the sheet any more. */
        var isTakenBack = false
        var isElsewhere = false
        var hasAddress = false
        lateinit var errand: Errand<Screen>

        fun hears(what: String) {
            tells("sheet $number: $what")
            counts(what)
            assertEquals("a second answer", 0, answers)
            assertTrue("an answer for a sheet that was taken back", !isTakenBack)
            // Taken back in this very moment. The bridge drops it.
            if (!isWanted) return
            answers++
            isWanted = false
            changes()
        }
    }

    private val sheets = ArrayList<Sheet>()
    private var last = 0L

    /** The desk hears of it a little later, because the list comes through the main thread's queue. */
    private fun changes() = soon(30) {
        for (sheet in sheets) if (!sheet.isWanted && sheet.answers == 0) sheet.isTakenBack = true
        desk.wanted(sheets.filter { it.isWanted }.map { it.errand })
    }

    private fun takesBack(sheet: Sheet) {
        if (!sheet.isWanted) return
        tells("sheet ${sheet.number} is taken back")
        counts("taken back")
        sheet.isWanted = false
        changes()
    }

    private fun asks() {
        val sheet = Sheet(++last)
        val signs = object : FingerSheet {
            override fun begin(then: (Signature?) -> Unit) = soon(500) {
                if (oneIn(20)) {
                    // The core has answered itself.
                    takesBack(sheet)
                    then(null)
                } else {
                    then(Signature.getInstance("SHA256withECDSA"))
                }
            }
            override fun confirmed(signature: Signature) = sheet.hears("passed")
            override fun cancelled() = sheet.hears("cancelled")
            override fun failed() = sheet.hears("failed")
            override fun noScreenLock() = sheet.hears("no screen lock")
            override fun notNow() = sheet.hears("not now")
        }
        val answer = { answer: AndroidAnswer ->
            when (answer) {
                is AndroidAnswer.Passkey, is AndroidAnswer.Google -> sheet.hears("available")
                AndroidAnswer.Cancelled -> sheet.hears("cancelled")
                AndroidAnswer.NotAvailable -> sheet.hears("not available")
            }
        }
        sheet.errand = when (random.nextInt(5)) {
            0, 1 -> FingerErrand(sheet.number, "check", signs, finger) { FingerWords("Verify it’s you", null, null, "Cancel") }
            2 -> AccountErrand(sheet.number, AccountAsk.Google(Secret("n")), accounts, answer)
            3 -> AccountErrand(sheet.number, AccountAsk.Passkey(Secret("{}")), accounts, answer)
            else -> BrowserErrand(sheet.number, sheet.address, browsers, answer)
        }
        tells("sheet ${sheet.number} is a ${sheet.errand.kind}")
        sheets += sheet
        changes()
    }

    private fun something() {
        when (random.nextInt(9)) {
            0, 1, 2 -> asks()
            3 -> sheets.filter { it.isWanted }.randomOrNull(random)?.let(::takesBack)
            4 -> if (oneIn(4)) {
                tells("another core")
                sheets.filter { it.isWanted }.forEach(::takesBack)
                last = 0
            }
            5, 6 -> turns()
            7 -> {
                val otherApp = Any()
                covers += otherApp
                follows()
                time.after(random.nextLong(20_000)) {
                    covers -= otherApp
                    follows()
                }
            }
            else -> {}
        }
    }

    fun lives() {
        follows()
        repeat(40) {
            something()
            time.live(random.nextLong(if (oneIn(3)) 40_000 else 2_000))
        }
        // From here on nothing new happens, and the person closes what lies on the display.
        time.live(3_600_000)
        assertTrue(isResumed)
        val open = sheets.filter { it.isWanted && !it.isElsewhere && !it.hasAddress }
        assertEquals("these hang", emptyList<Long>(), open.map { it.number })
    }

    private companion object {
        val NUMBERS = listOf(1, 3, 5, 7, 9, 10, 11, 12, 13, 14, 99)
    }
}
