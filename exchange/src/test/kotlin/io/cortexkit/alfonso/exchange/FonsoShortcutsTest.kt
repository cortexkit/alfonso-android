package io.cortexkit.alfonso.exchange

import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Shortcut
import org.junit.Assert.assertEquals
import org.junit.Test

private fun list(vararg names: String) = names.map { Shortcut(FonsoId(it), it, Face(null, null)) }

class FonsoShortcutsTest : PhoneShortcuts {
    private val calls = ArrayList<List<String>>()
    private var takesIt = true
    private val worker = Turns()
    private val shortcuts = FonsoShortcuts(this, isOffered = true, worker)

    override fun show(shortcuts: List<Shortcut>): Boolean {
        calls += shortcuts.map { it.name }
        return takesIt
    }

    override fun clear() {
        calls += listOf("cleared")
    }

    @Test
    fun `only the newest list is shown, whole, and once`() {
        shortcuts.show(list("Ada"))
        shortcuts.show(list("Ada", "Mira"))
        worker.run()
        shortcuts.again()
        worker.run()
        assertEquals(listOf(listOf("Ada", "Mira")), calls)
    }

    /** The phone leaves its account while a list is still on its way. */
    @Test
    fun `nothing comes after the end`() {
        shortcuts.show(list("Ada"))
        shortcuts.clear()
        worker.run()
        assertEquals(listOf(listOf("cleared")), calls)
        shortcuts.show(emptyList())
        worker.run()
        assertEquals("an empty list of the core means the same", listOf(listOf("cleared"), listOf("cleared")), calls)
    }

    @Test
    fun `what Android hasn't taken is tried again in front, and all of it with another icon`() {
        takesIt = false
        shortcuts.show(list("Ada"))
        worker.run()
        takesIt = true
        shortcuts.again()
        worker.run()
        shortcuts.again()
        worker.run()
        assertEquals(2, calls.size)
        shortcuts.iconHasChanged()
        worker.run()
        assertEquals(listOf(listOf("Ada"), listOf("Ada"), listOf("Ada")), calls)
    }

    @Test
    fun `an app that can't be shared into shows none`() {
        val none = FonsoShortcuts(this, isOffered = false, worker)
        none.again()
        none.show(list("Ada"))
        worker.run()
        assertEquals(listOf(listOf("cleared")), calls)
    }
}
