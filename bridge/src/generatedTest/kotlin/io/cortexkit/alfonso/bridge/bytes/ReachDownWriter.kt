// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InReachBecause as FlatInReachBecause
import io.cortexkit.alfonso.bridge.flat.InReachBecauseVariant as FlatInReachBecauseVariant
import io.cortexkit.alfonso.bridge.flat.InReachGroupPage as FlatInReachGroupPage
import io.cortexkit.alfonso.bridge.flat.InReachGroupRow as FlatInReachGroupRow
import io.cortexkit.alfonso.bridge.flat.InReachIs as FlatInReachIs
import io.cortexkit.alfonso.bridge.flat.InReachIsVariant as FlatInReachIsVariant
import io.cortexkit.alfonso.bridge.flat.InReachPage as FlatInReachPage
import io.cortexkit.alfonso.bridge.flat.InReachReading as FlatInReachReading
import io.cortexkit.alfonso.bridge.flat.InReachServicePage as FlatInReachServicePage
import io.cortexkit.alfonso.bridge.flat.InReachServiceRow as FlatInReachServiceRow
import io.cortexkit.alfonso.bridge.flat.InReachThing as FlatInReachThing
import io.cortexkit.alfonso.bridge.flat.InReachTitle as FlatInReachTitle
import io.cortexkit.alfonso.bridge.flat.InReachTitleVariant as FlatInReachTitleVariant
import io.cortexkit.alfonso.bridge.reach.Because as BecauseOfReach
import io.cortexkit.alfonso.bridge.reach.GroupPage as GroupPageOfReach
import io.cortexkit.alfonso.bridge.reach.GroupRow as GroupRowOfReach
import io.cortexkit.alfonso.bridge.reach.Is as IsOfReach
import io.cortexkit.alfonso.bridge.reach.Page as PageOfReach
import io.cortexkit.alfonso.bridge.reach.Reading as ReadingOfReach
import io.cortexkit.alfonso.bridge.reach.ServicePage as ServicePageOfReach
import io.cortexkit.alfonso.bridge.reach.ServiceRow as ServiceRowOfReach
import io.cortexkit.alfonso.bridge.reach.Thing as ThingOfReach
import io.cortexkit.alfonso.bridge.reach.Title as TitleOfReach

/** Each function puts one value into the buffer and returns its place there. */
internal class ReachDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inReachPage(from: PageOfReach): Int {
        val computer = text(from.computer.text)
        val services = from.services?.let { places(it, evenIfEmpty = true) { inReachServiceRow(it) } } ?: 0
        val reading = inReachReading(from.reading)
        FlatInReachPage.startInReachPage(to)
        FlatInReachPage.addComputer(to, computer)
        FlatInReachPage.addServices(to, services)
        FlatInReachPage.addReading(to, reading)
        return FlatInReachPage.endInReachPage(to)
    }

    fun inReachServiceRow(from: ServiceRowOfReach): Int {
        val id = text(from.id)
        val title = inReachTitle(from.title)
        FlatInReachServiceRow.startInReachServiceRow(to)
        FlatInReachServiceRow.addId(to, id)
        FlatInReachServiceRow.addTitle(to, title)
        from.stands?.let { present { FlatInReachServiceRow.addStands(to, it.ordinal) } }
        return FlatInReachServiceRow.endInReachServiceRow(to)
    }

    fun inReachTitle(from: TitleOfReach): Int = when (from) {
        is TitleOfReach.Words -> {
            val text = text(from.text)
            FlatInReachTitle.startInReachTitle(to)
            FlatInReachTitle.addVariant(to, FlatInReachTitleVariant.Words)
            FlatInReachTitle.addText(to, text)
            FlatInReachTitle.endInReachTitle(to)
        }
        is TitleOfReach.Code -> {
            val text = text(from.text)
            FlatInReachTitle.startInReachTitle(to)
            FlatInReachTitle.addVariant(to, FlatInReachTitleVariant.Code)
            FlatInReachTitle.addText(to, text)
            FlatInReachTitle.endInReachTitle(to)
        }
    }

    fun inReachReading(from: ReadingOfReach): Int {
        FlatInReachReading.startInReachReading(to)
        FlatInReachReading.addIsUnderWay(to, from.isUnderWay)
        from.checkedAt?.let { present { FlatInReachReading.addCheckedAt(to, it) } }
        from.trouble?.let { present { FlatInReachReading.addTrouble(to, it.ordinal) } }
        FlatInReachReading.addUnreadable(to, from.unreadable)
        return FlatInReachReading.endInReachReading(to)
    }

    fun inReachServicePage(from: ServicePageOfReach): Int {
        val title = from.title?.let { inReachTitle(it) } ?: 0
        val groups = places(from.groups) { inReachGroupRow(it) }
        val things = places(from.things) { inReachThing(it) }
        val reading = inReachReading(from.reading)
        FlatInReachServicePage.startInReachServicePage(to)
        FlatInReachServicePage.addTitle(to, title)
        FlatInReachServicePage.addIsGone(to, from.isGone)
        FlatInReachServicePage.addGroups(to, groups)
        FlatInReachServicePage.addThings(to, things)
        FlatInReachServicePage.addReading(to, reading)
        return FlatInReachServicePage.endInReachServicePage(to)
    }

    fun inReachGroupRow(from: GroupRowOfReach): Int {
        val id = text(from.id)
        val title = inReachTitle(from.title)
        val detail = from.detail?.let { text(it) } ?: 0
        FlatInReachGroupRow.startInReachGroupRow(to)
        FlatInReachGroupRow.addId(to, id)
        FlatInReachGroupRow.addTitle(to, title)
        FlatInReachGroupRow.addDetail(to, detail)
        from.stands?.let { present { FlatInReachGroupRow.addStands(to, it.ordinal) } }
        return FlatInReachGroupRow.endInReachGroupRow(to)
    }

    fun inReachThing(from: ThingOfReach): Int {
        val id = text(from.id)
        val title = inReachTitle(from.title)
        val detail = from.detail?.let { text(it) } ?: 0
        val isIt = inReachIs(from.`is`)
        FlatInReachThing.startInReachThing(to)
        FlatInReachThing.addId(to, id)
        FlatInReachThing.addTitle(to, title)
        FlatInReachThing.addDetail(to, detail)
        FlatInReachThing.addIsIt(to, isIt)
        return FlatInReachThing.endInReachThing(to)
    }

    fun inReachIs(from: IsOfReach): Int = when (from) {
        IsOfReach.On -> {
            FlatInReachIs.startInReachIs(to)
            FlatInReachIs.addVariant(to, FlatInReachIsVariant.On)
            FlatInReachIs.endInReachIs(to)
        }
        IsOfReach.Off -> {
            FlatInReachIs.startInReachIs(to)
            FlatInReachIs.addVariant(to, FlatInReachIsVariant.Off)
            FlatInReachIs.endInReachIs(to)
        }
        is IsOfReach.NotThere -> {
            val because = inReachBecause(from.because)
            FlatInReachIs.startInReachIs(to)
            FlatInReachIs.addVariant(to, FlatInReachIsVariant.NotThere)
            FlatInReachIs.addBecause(to, because)
            FlatInReachIs.endInReachIs(to)
        }
        IsOfReach.NotKnown -> {
            FlatInReachIs.startInReachIs(to)
            FlatInReachIs.addVariant(to, FlatInReachIsVariant.NotKnown)
            FlatInReachIs.endInReachIs(to)
        }
    }

    fun inReachBecause(from: BecauseOfReach): Int = when (from) {
        is BecauseOfReach.Needs -> {
            val first = inReachTitle(from.first)
            FlatInReachBecause.startInReachBecause(to)
            FlatInReachBecause.addVariant(to, FlatInReachBecauseVariant.Needs)
            FlatInReachBecause.addFirst(to, first)
            FlatInReachBecause.addMore(to, from.more)
            FlatInReachBecause.endInReachBecause(to)
        }
        is BecauseOfReach.NotRunning -> {
            val title = inReachTitle(from.title)
            FlatInReachBecause.startInReachBecause(to)
            FlatInReachBecause.addVariant(to, FlatInReachBecauseVariant.NotRunning)
            FlatInReachBecause.addTitle(to, title)
            FlatInReachBecause.endInReachBecause(to)
        }
        BecauseOfReach.OnlyInRelease -> {
            FlatInReachBecause.startInReachBecause(to)
            FlatInReachBecause.addVariant(to, FlatInReachBecauseVariant.OnlyInRelease)
            FlatInReachBecause.endInReachBecause(to)
        }
        BecauseOfReach.NotSaid -> {
            FlatInReachBecause.startInReachBecause(to)
            FlatInReachBecause.addVariant(to, FlatInReachBecauseVariant.NotSaid)
            FlatInReachBecause.endInReachBecause(to)
        }
    }

    fun inReachGroupPage(from: GroupPageOfReach): Int {
        val title = from.title?.let { inReachTitle(it) } ?: 0
        val things = places(from.things) { inReachThing(it) }
        val reading = inReachReading(from.reading)
        FlatInReachGroupPage.startInReachGroupPage(to)
        FlatInReachGroupPage.addTitle(to, title)
        FlatInReachGroupPage.addIsGone(to, from.isGone)
        FlatInReachGroupPage.addThings(to, things)
        FlatInReachGroupPage.addReading(to, reading)
        return FlatInReachGroupPage.endInReachGroupPage(to)
    }
}
