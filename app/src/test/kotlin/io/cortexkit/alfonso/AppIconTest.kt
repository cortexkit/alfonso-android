package io.cortexkit.alfonso

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** Android ends the app. */
private class Ended : RuntimeException()

/** What stays on the phone when the app ends: which aliases are on, and the saved color. */
private class MadeUpPhone(var saved: String? = null) : IconAliases, IconMemory {
    private val switched = mutableMapOf<String, Boolean>()
    val switches = mutableListOf<String>()
    var questions = 0

    /** After so many more calls the app ends. */
    var callsLeft = Int.MAX_VALUE
    var refusesToSwitch = false
    var storageIsFull = false

    /** What a home screen shows. */
    val icons get() = IconColor.entries.filter { switched[it.alias] ?: (it == IconColor.Butter) }

    override fun isOn(alias: String): Boolean? {
        questions++
        return switched[alias].also { afterACall() }
    }

    override fun switch(alias: String, on: Boolean) {
        switches += "$alias $on"
        if (!refusesToSwitch) switched[alias] = on
        assertTrue("no icon after switching $alias to $on", icons.isNotEmpty())
        afterACall()
    }

    override fun read() = saved.also { afterACall() }

    override fun write(id: String): Boolean {
        if (!storageIsFull) saved = id
        afterACall()
        return !storageIsFull
    }

    private fun afterACall() {
        if (--callsLeft == 0) throw Ended()
    }

    /** Runs [what] in an app that is ended after [calls] calls. Says whether it came to its end before. */
    fun endingAfter(calls: Int, what: AppIcon.() -> Unit): Boolean {
        val icon = AppIcon(this, this)
        callsLeft = calls
        return try {
            icon.what()
            true
        } catch (_: Ended) {
            false
        } finally {
            callsLeft = Int.MAX_VALUE
        }
    }
}

private fun phoneWith(color: IconColor) = MadeUpPhone().also { phone ->
    AppIcon(phone, phone).apply {
        choose(color)
        applyWhenLeaving()
    }
    assertEquals(listOf(color), phone.icons)
    phone.switches.clear()
}

class AppIconTest {
    @Test
    fun everybodyBeginsWithButterAndNothingIsSwitched() {
        val phone = MadeUpPhone()
        val icon = AppIcon(phone, phone)
        icon.putRight()
        icon.applyWhenLeaving()
        assertEquals(IconColor.Butter, icon.present)
        assertEquals(listOf(IconColor.Butter), phone.icons)
        assertEquals(emptyList<String>(), phone.switches)
    }

    @Test
    fun aChoiceIsSavedAtOnceAndTheIconChangesOnlyWhenThePersonLeaves() {
        val phone = MadeUpPhone()
        val icon = AppIcon(phone, phone)
        icon.putRight()
        assertTrue(icon.choose(IconColor.Plum))
        assertEquals("plum", phone.saved)
        assertEquals(IconColor.Plum, icon.present)
        assertEquals(listOf(IconColor.Butter), phone.icons)
        assertEquals(IconColor.Butter.alias, icon.aliasThatIsOn())

        icon.applyWhenLeaving()
        assertEquals(listOf("io.cortexkit.alfonso.icon.plum true", "io.cortexkit.alfonso.icon.butter false"), phone.switches)
        assertEquals(listOf(IconColor.Plum), phone.icons)
        assertEquals(IconColor.Plum.alias, icon.aliasThatIsOn())
    }

    @Test
    fun whereverTheAppEndsThereIsAnIconAndTheNextStartPutsItRight() {
        for (old in IconColor.entries) for (new in IconColor.entries - old) {
            var calls = 0
            do {
                calls++
                val phone = phoneWith(old)
                val done = phone.endingAfter(calls) {
                    choose(new)
                    applyWhenLeaving()
                }
                val at = "$old to $new, ended after $calls calls"
                assertTrue(at, phone.icons.isNotEmpty())
                // Before it was saved, the choice was never made.
                val counts = if (phone.saved == new.id) new else old
                if (counts == old) assertEquals("$at: nothing changes before the choice is saved", emptyList<String>(), phone.switches)

                AppIcon(phone, phone).putRight()
                assertEquals(at, listOf(counts), phone.icons)
            } while (!done)
            // One call for reading, one for writing, two for switching, and the questions between them.
            assertTrue("$calls calls: the app was never ended in between", calls > 4)
        }
    }

    @Test
    fun aStartThatIsCutOffTooStillEndsWithTheChosenIcon() {
        var calls = 0
        do {
            calls++
            // Both icons are on, as after a change that ended in the middle.
            val phone = phoneWith(IconColor.Night)
            phone.switch(IconColor.Lagoon.alias, on = true)
            phone.saved = IconColor.Lagoon.id
            val done = phone.endingAfter(calls) { putRight() }
            assertTrue("ended after $calls calls", phone.icons.isNotEmpty())
            AppIcon(phone, phone).putRight()
            assertEquals("ended after $calls calls", listOf(IconColor.Lagoon), phone.icons)
        } while (!done)
    }

    @Test
    fun anUnknownColorBecomesButter() {
        val phone = phoneWith(IconColor.Grey)
        phone.saved = "ultraviolet"
        val icon = AppIcon(phone, phone)
        assertEquals(IconColor.Butter, icon.present)
        icon.putRight()
        assertEquals(listOf(IconColor.Butter), phone.icons)
    }

    @Test
    fun aColorThatIsNotOfferedAnyMoreBecomesButter() {
        val phone = phoneWith(IconColor.Grey)
        val icon = AppIcon(phone, phone, IconColor.entries - IconColor.Grey)
        assertEquals(IconColor.Butter, icon.present)
        icon.putRight()
        assertEquals(listOf(IconColor.Butter), phone.icons)
    }

    @Test
    fun whenAndroidDoesNotSwitchTheNewIconOnTheOldOneStays() {
        val phone = phoneWith(IconColor.Mint)
        phone.refusesToSwitch = true
        val icon = AppIcon(phone, phone)
        icon.choose(IconColor.Coral)
        icon.applyWhenLeaving()
        assertEquals(listOf("${IconColor.Coral.alias} true"), phone.switches)
        assertEquals(IconColor.Mint.alias, icon.aliasThatIsOn())

        phone.refusesToSwitch = false
        icon.applyWhenLeaving()
        assertEquals(listOf(IconColor.Coral), phone.icons)
    }

    @Test
    fun aChoiceThatCannotBeSavedChangesNothing() {
        val phone = phoneWith(IconColor.Sky)
        phone.storageIsFull = true
        val icon = AppIcon(phone, phone)
        assertFalse(icon.choose(IconColor.Lime))
        icon.applyWhenLeaving()
        assertEquals(IconColor.Sky, icon.present)
        assertEquals(listOf(IconColor.Sky), phone.icons)
    }

    @Test
    fun leavingWithoutANewChoiceAsksAndroidNothing() {
        val phone = phoneWith(IconColor.Pink)
        val icon = AppIcon(phone, phone)
        icon.putRight()
        phone.questions = 0
        repeat(3) {
            icon.choose(IconColor.Pink)
            icon.applyWhenLeaving()
        }
        assertEquals(0, phone.questions)
        assertEquals(emptyList<String>(), phone.switches)
    }
}
