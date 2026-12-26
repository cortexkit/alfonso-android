package io.cortexkit.alfonso

import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.OnFeature
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.features.Open
import io.cortexkit.alfonso.bridge.makeup.Tab
import io.cortexkit.alfonso.bridge.setup.Place
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Where
import org.junit.Assert.assertEquals
import org.junit.Test

/** What the core hears while somebody is behind the chat with a Fonso. */
class OfFonsoTest {
    private val juniper = FonsoId("juniper")
    private val heard = ArrayList<OnFeature>()
    private val pages = OpenPages({ kind ->
        (kind as? Kind.Feature)?.let { heard += it.what }
        heard.size.toLong()
    }, { error("no chat is opened here") }, { _, _, _ -> emptyList() }, ::needs)

    private fun goes(vararg above: Destination) {
        heard.clear()
        pages.follows(Where(above = above.toList()), juniper)
    }

    @Test
    fun `another tab behind the chat opens and closes nothing, and only says what is on top`() {
        goes(Destination.Behind(juniper, Place.Team))
        assertEquals(4, heard.count { it is OnFeature.Open })
        goes(Destination.Behind(juniper, Place.Context))
        assertEquals(listOf(true), heard.map { it is OnFeature.OnTop })
        goes(Destination.Behind(juniper, Place.Setup))
        assertEquals(listOf(true), heard.map { it is OnFeature.OnTop })
    }

    /** At any other place the core wouldn't read whether a plan waits, because the page of the model lies over it. */
    @Test
    fun `the panel of the creature is a place of its own for the core`() {
        assertEquals(listOf(Place.Panel), panelOf(juniper).mapNotNull { ((it as? Needs.OfFeature)?.open as? Open.Setup)?.openSetup?.place })
    }

    @Test
    fun `what it's made of is opened anew when the Fonso has moved to another computer`() {
        goes(Destination.MadeOf(juniper, Tab.Tools))
        goes(Destination.MadeOf(juniper, Tab.Tools, visit = 1))
        assertEquals(listOf(true, false), heard.filter { it !is OnFeature.OnTop }.map { it is OnFeature.Close })
        assertEquals(1, heard.count { it is OnFeature.Open && it.page is Open.Makeup })
    }
}
