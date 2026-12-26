package io.cortexkit.alfonso.navigation

import io.cortexkit.alfonso.bridge.FonsoId
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class DeskNavigationTest {
    private val juniper = FonsoId("juniper")

    @Test fun `a fresh desk shows all but a live change of room does not navigate`() {
        val navigator = Navigator {}
        navigator.laysOut(false)
        navigator.laysOut(true)
        assertEquals(Where(), navigator.where.value)

        val fresh = Navigator {}
        fresh.laysOut(true)
        assertTrue(fresh.where.value.isAll)
        repeat(2) {
            fresh.laysOut(false)
            fresh.laysOut(true)
            assertTrue(fresh.where.value.isAll)
        }
    }

    @Test fun `desk back closes the sheet, the page, details, then the selected Fonso`() {
        val navigator = Navigator {}
        navigator.laysOut(true)
        navigator.showDetails(juniper)
        navigator.open(Destination.Computers)
        navigator.open(Sheet.Filter)

        assertEquals(
            listOf(Where(Pane.Details, listOf(Destination.Computers)), Where(Pane.Details), Where(Pane.Chat), Where(Pane.Chat, isAll = true)),
            generateSequence { if (navigator.back()) navigator.where.value else null }.toList(),
        )
    }

    @Test fun `switching preserves an open sheet and the same page`() {
        val navigator = Navigator {}
        navigator.laysOut(true)
        navigator.showChat(juniper)
        navigator.open(Destination.Settings(SettingsPage.All))
        navigator.open(Sheet.Bell)
        val page = navigator.where.value

        repeat(2) {
            navigator.laysOut(false)
            assertEquals(page, navigator.where.value)
            navigator.laysOut(true)
            assertEquals(page, navigator.where.value)
        }
    }

    @Test fun `all Fonsos and the selected Fonso round trip through process state`() {
        val navigator = Navigator {}
        navigator.laysOut(true)
        navigator.showChat(juniper)
        fun restore(isDesk: Boolean): Navigator = Navigator {}.apply {
            goesOn(navigator.note(10L), 20L, endedItself = false)
            laysOut(isDesk)
        }
        assertEquals(Where(Pane.Chat), restore(true).where.value)

        navigator.showAll()
        val restored = restore(false)
        assertEquals(Where(Pane.Chat, isAll = true), restored.where.value)
        assertTrue(restored.back())
        assertEquals(Where(Pane.Board, isAll = true), restored.where.value)
        assertFalse(restored.back())
    }
}
