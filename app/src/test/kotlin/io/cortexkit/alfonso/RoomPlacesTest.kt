package io.cortexkit.alfonso

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Goal
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnFeature
import io.cortexkit.alfonso.bridge.OpenDocument
import io.cortexkit.alfonso.bridge.OpenPage
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.View
import io.cortexkit.alfonso.bridge.features.Open
import io.cortexkit.alfonso.bridge.features.OpenThread
import io.cortexkit.alfonso.bridge.members.Open as OpenMembers
import io.cortexkit.alfonso.bridge.rooms.RowKey
import io.cortexkit.alfonso.bridge.rooms.Way
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Where
import org.junit.Assert.assertEquals
import org.junit.Test

class RoomPlacesTest {
    private val sent = ArrayList<Kind>()
    private val pages = OpenPages({ sent += it; sent.size.toLong() }, { error("no chat is opened here") }, ::needsAtHome, ::needs)

    private fun goes(vararg above: Destination): List<Kind> {
        sent.clear()
        pages.follows(Where(above = above.toList()), null)
        return sent.toList()
    }

    private fun opened(all: List<Kind>) = all.mapNotNull { ((it as? Kind.Feature)?.what as? OnFeature.Open)?.page }

    /** After the jump to the post of an alert the page turns into the same one without the post. */
    @Test
    fun `the core hears nothing when a room has gone to its post`() {
        val room = RoomId("rm_1")
        val first = goes(Destination.Room(room, 4))
        assertEquals(listOf<Open>(Open.Members(OpenMembers.Room(room))), opened(first))
        assertEquals(Kind.Show(View.Room(room)), first.last { it is Kind.Show })
        assertEquals(emptyList<Kind>(), goes(Destination.Room(room)))
        assertEquals("nothing moves", Destination.Room(room).name, Destination.Room(room, 4).name)
    }

    /** Only then can something be said about the room: before that the core shows another page, and what it hears of this one is lost. */
    @Test
    fun `a room is told to the core before anything on it`() {
        val place = Destination.Room(RoomId("rm_1"), 4)
        assertEquals(false, pages.isTold(place))
        goes(place)
        assertEquals(true, pages.isTold(place))
        goes(place, Destination.Computers)
        assertEquals(false, pages.isTold(place))
    }

    @Test
    fun `the post of an alert is asked for once, and again when the core has forgotten it`() {
        fun coming(number: Long = 1) = Goal(number, 9, Way.Coming)
        val before = Goal(1, 9, Way.Here(RowKey.Event(9)))
        val way = WayToPost(9)
        assertEquals(WayToPost.Next.Ask, way.next(core = 1, revision = 5, before))
        assertEquals("this page is older than the question", WayToPost.Next.Wait, way.next(1, 5, before))
        assertEquals("the room has begun anew, and the question is still on its way", WayToPost.Next.Wait, way.next(1, 6, null))
        assertEquals(WayToPost.Next.Wait, way.next(1, 7, coming()))
        assertEquals("another page was shown meanwhile", WayToPost.Next.Ask, way.next(1, 8, null))
        assertEquals(WayToPost.Next.Wait, way.next(1, 9, coming()))
        assertEquals("another core knows nothing of it", WayToPost.Next.Ask, way.next(2, 1, null))
        assertEquals(WayToPost.Next.Wait, way.next(2, 2, coming()))
        assertEquals(WayToPost.Next.IsThere, way.next(2, 3, before))
    }

    @Test
    fun `the form of a new room lies over the list, and closing it leaves the list`() {
        goes(Destination.Rooms)
        val opened = goes(Destination.NewRoom)
        assertEquals("the list stays as it is", emptyList<Kind>(), opened.filterIsInstance<Kind.Show>())
        assertEquals(1, opened(opened).size)
        assertEquals("nothing moves", Destination.Rooms.name, Destination.NewRoom.name)
        assertEquals(emptyList<Open>(), opened(goes(Destination.Rooms)))
    }

    /** The post can have changed, or its computer isn't paired any more. */
    @Test
    fun `a page that the core can't open says that it's gone, until another one is opened`() {
        val whole = Destination.Document(OpenDocument.RoomWhole(RoomId("rm_1"), 4, 0, emptyList()))
        val asked = goes(Destination.Rooms, whole).filterIsInstance<Kind.Open>().last()
        assertEquals(false, pages.isGone(whole))
        pages.refused(Kind.Open(OpenPage.Document(OpenDocument.RoomWhole(RoomId("rm_1"), 3, 0, emptyList()))))
        assertEquals("that was the one before", false, pages.isGone(whole))
        pages.refused(asked)
        assertEquals(true, pages.isGone(whole))
        val next = Destination.Document(OpenDocument.RoomWhole(RoomId("rm_1"), 5, 0, emptyList()))
        goes(Destination.Rooms, next)
        assertEquals(false, pages.isGone(next))
        assertEquals(false, pages.isGone(whole))
    }

    @Test
    fun `a conversation needs nothing but its own page`() {
        val open = OpenThread(FonsoId("f_1"), FonsoId("f_2"), ComputerKey("k_studio"), "pm_4")
        assertEquals(listOf<Open>(Open.Threads(open)), opened(goes(Destination.Thread(open))))
        assertEquals(Destination.Thread(open), pageOf(Open.Threads(open)))
    }
}
