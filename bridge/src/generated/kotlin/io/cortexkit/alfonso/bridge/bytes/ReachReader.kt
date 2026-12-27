// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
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
import io.cortexkit.alfonso.bridge.reach.Stands as StandsOfReach
import io.cortexkit.alfonso.bridge.reach.Thing as ThingOfReach
import io.cortexkit.alfonso.bridge.reach.Title as TitleOfReach
import io.cortexkit.alfonso.bridge.reach.Trouble as TroubleOfReach

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ReachReader(private val all: DownReader) {
    private val inReachBecauseNeedsFirst = FlatInReachTitle()
    private val inReachBecauseNotRunningTitle = FlatInReachTitle()
    private val inReachGroupPageReading = FlatInReachReading()
    private val inReachGroupPageThings = FlatInReachThing()
    private val inReachGroupPageTitle = FlatInReachTitle()
    private val inReachGroupRowTitle = FlatInReachTitle()
    private val inReachIsNotThereBecause = FlatInReachBecause()
    private val inReachPageReading = FlatInReachReading()
    private val inReachPageServices = FlatInReachServiceRow()
    private val inReachServicePageGroups = FlatInReachGroupRow()
    private val inReachServicePageReading = FlatInReachReading()
    private val inReachServicePageThings = FlatInReachThing()
    private val inReachServicePageTitle = FlatInReachTitle()
    private val inReachServiceRowTitle = FlatInReachTitle()
    private val inReachThingIsIt = FlatInReachIs()
    private val inReachThingTitle = FlatInReachTitle()

    fun inReachPage(from: FlatInReachPage, last: PageOfReach? = null): PageOfReach = PageOfReach(
        computer = ComputerKey(from.computer()),
        services = if (from.servicesSame()) before(last).services else if (from.servicesVector() == null) null else list(from.servicesLength()) { inReachServiceRow(from.services(inReachPageServices, it)) },
        reading = inReachReading(from.reading(inReachPageReading)),
    )

    fun inReachServiceRow(from: FlatInReachServiceRow): ServiceRowOfReach = ServiceRowOfReach(
        id = from.id(),
        title = inReachTitle(from.title(inReachServiceRowTitle)),
        stands = if (from.hasStands()) inReachStands(from.stands()) else null,
    )

    fun inReachTitle(from: FlatInReachTitle): TitleOfReach = when (val variant = from.variant()) {
        FlatInReachTitleVariant.Words -> TitleOfReach.Words(text = from.text())
        FlatInReachTitleVariant.Code -> TitleOfReach.Code(text = from.text())
        else -> throw BadBytes("TitleOfReach $variant")
    }

    fun inReachStands(number: Int): StandsOfReach = StandsOfReach.entries[number]

    fun inReachReading(from: FlatInReachReading): ReadingOfReach = ReadingOfReach(
        isUnderWay = from.isUnderWay(),
        checkedAt = if (from.hasCheckedAt()) from.checkedAt() else null,
        trouble = if (from.hasTrouble()) inReachTrouble(from.trouble()) else null,
        unreadable = from.unreadable(),
    )

    fun inReachTrouble(number: Int): TroubleOfReach = TroubleOfReach.entries[number]

    fun inReachServicePage(from: FlatInReachServicePage, last: ServicePageOfReach? = null): ServicePageOfReach = ServicePageOfReach(
        title = from.title(inReachServicePageTitle)?.let { inReachTitle(it) },
        isGone = from.isGone(),
        groups = if (from.groupsSame()) before(last).groups else list(from.groupsLength()) { inReachGroupRow(from.groups(inReachServicePageGroups, it)) },
        things = if (from.thingsSame()) before(last).things else list(from.thingsLength()) { inReachThing(from.things(inReachServicePageThings, it)) },
        reading = inReachReading(from.reading(inReachServicePageReading)),
    )

    fun inReachGroupRow(from: FlatInReachGroupRow): GroupRowOfReach = GroupRowOfReach(
        id = from.id(),
        title = inReachTitle(from.title(inReachGroupRowTitle)),
        detail = from.detail(),
        stands = if (from.hasStands()) inReachStands(from.stands()) else null,
    )

    fun inReachThing(from: FlatInReachThing): ThingOfReach = ThingOfReach(
        id = from.id(),
        title = inReachTitle(from.title(inReachThingTitle)),
        detail = from.detail(),
        `is` = inReachIs(from.isIt(inReachThingIsIt)),
    )

    fun inReachIs(from: FlatInReachIs): IsOfReach = when (val variant = from.variant()) {
        FlatInReachIsVariant.On -> IsOfReach.On
        FlatInReachIsVariant.Off -> IsOfReach.Off
        FlatInReachIsVariant.NotThere -> IsOfReach.NotThere(because = inReachBecause(from.because(inReachIsNotThereBecause)))
        FlatInReachIsVariant.NotKnown -> IsOfReach.NotKnown
        else -> throw BadBytes("IsOfReach $variant")
    }

    fun inReachBecause(from: FlatInReachBecause): BecauseOfReach = when (val variant = from.variant()) {
        FlatInReachBecauseVariant.Needs -> BecauseOfReach.Needs(
            first = inReachTitle(from.first(inReachBecauseNeedsFirst)),
            more = from.more(),
        )
        FlatInReachBecauseVariant.NotRunning -> BecauseOfReach.NotRunning(title = inReachTitle(from.title(inReachBecauseNotRunningTitle)))
        FlatInReachBecauseVariant.OnlyInRelease -> BecauseOfReach.OnlyInRelease
        FlatInReachBecauseVariant.NotSaid -> BecauseOfReach.NotSaid
        else -> throw BadBytes("BecauseOfReach $variant")
    }

    fun inReachGroupPage(from: FlatInReachGroupPage, last: GroupPageOfReach? = null): GroupPageOfReach = GroupPageOfReach(
        title = from.title(inReachGroupPageTitle)?.let { inReachTitle(it) },
        isGone = from.isGone(),
        things = if (from.thingsSame()) before(last).things else list(from.thingsLength()) { inReachThing(from.things(inReachGroupPageThings, it)) },
        reading = inReachReading(from.reading(inReachGroupPageReading)),
    )
}
