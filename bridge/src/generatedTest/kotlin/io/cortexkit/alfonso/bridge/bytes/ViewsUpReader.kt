// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.BellOrder
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.DockCommand
import io.cortexkit.alfonso.bridge.FilterValue
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.OnDetails
import io.cortexkit.alfonso.bridge.OnRoom
import io.cortexkit.alfonso.bridge.WaitsKey
import io.cortexkit.alfonso.bridge.flat.DockCommand as FlatDockCommand
import io.cortexkit.alfonso.bridge.flat.DockCommandVariant as FlatDockCommandVariant
import io.cortexkit.alfonso.bridge.flat.FilterValue as FlatFilterValue
import io.cortexkit.alfonso.bridge.flat.FilterValueVariant as FlatFilterValueVariant
import io.cortexkit.alfonso.bridge.flat.InDetailsWorkKey as FlatInDetailsWorkKey
import io.cortexkit.alfonso.bridge.flat.InDetailsWorkKind as FlatInDetailsWorkKind
import io.cortexkit.alfonso.bridge.flat.InRoomsRowKey as FlatInRoomsRowKey
import io.cortexkit.alfonso.bridge.flat.OnDetails as FlatOnDetails
import io.cortexkit.alfonso.bridge.flat.OnDetailsVariant as FlatOnDetailsVariant
import io.cortexkit.alfonso.bridge.flat.OnRoom as FlatOnRoom
import io.cortexkit.alfonso.bridge.flat.OnRoomVariant as FlatOnRoomVariant
import io.cortexkit.alfonso.bridge.flat.WaitsKey as FlatWaitsKey

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ViewsUpReader(private val all: UpReader) {
    private val dockCommandFilterValue = FlatFilterValue()
    private val onDetailsCardWork = FlatInDetailsWorkKey()
    private val onDetailsChooseKind = FlatInDetailsWorkKind()
    private val onRoomNearBeside = FlatInRoomsRowKey()
    private val onRoomNearOnScreen = FlatInRoomsRowKey()

    fun waitsKey(from: FlatWaitsKey): WaitsKey = WaitsKey(
        feature = from.feature(),
        code = from.code(),
        computer = ComputerKey(from.computer()),
        since = from.since(),
    )

    fun bellOrder(number: Int): BellOrder = BellOrder.entries[number]

    fun filterValue(from: FlatFilterValue): FilterValue = when (val variant = from.variant()) {
        FlatFilterValueVariant.Workspace -> FilterValue.Workspace(id = from.id())
        FlatFilterValueVariant.Program -> FilterValue.Program(word = from.word())
        FlatFilterValueVariant.Label -> FilterValue.Label(label = from.label())
        FlatFilterValueVariant.Computer -> FilterValue.Computer(computer = ComputerKey(from.computer()))
        FlatFilterValueVariant.Project -> FilterValue.Project(id = from.id())
        else -> throw BadBytes("FilterValue $variant")
    }

    fun onDetails(from: FlatOnDetails): OnDetails = when (val variant = from.variant()) {
        FlatOnDetailsVariant.ReadAnew -> OnDetails.ReadAnew
        FlatOnDetailsVariant.Older -> OnDetails.Older(tab = all.details.inDetailsTab(from.tab()))
        FlatOnDetailsVariant.Choose -> OnDetails.Choose(
            kind = from.kind(onDetailsChooseKind)?.let { all.details.inDetailsWorkKind(it) },
        )
        FlatOnDetailsVariant.Card -> OnDetails.Card(
            work = from.work(onDetailsCardWork)?.let { all.details.inDetailsWorkKey(it) },
        )
        FlatOnDetailsVariant.Work -> OnDetails.Work(id = from.id())
        else -> throw BadBytes("OnDetails $variant")
    }

    fun onRoom(from: FlatOnRoom): OnRoom = when (val variant = from.variant()) {
        FlatOnRoomVariant.Older -> OnRoom.Older(gap = from.gap())
        FlatOnRoomVariant.GoTo -> OnRoom.GoTo(post = from.post())
        FlatOnRoomVariant.Moved -> OnRoom.Moved
        FlatOnRoomVariant.Read -> OnRoom.Read(seq = from.seq())
        FlatOnRoomVariant.Near -> OnRoom.Near(
            onScreen = list(from.onScreenLength()) { all.rooms.inRoomsRowKey(from.onScreen(onRoomNearOnScreen, it)) },
            beside = list(from.besideLength()) { all.rooms.inRoomsRowKey(from.beside(onRoomNearBeside, it)) },
        )
        else -> throw BadBytes("OnRoom $variant")
    }

    fun dockCommand(from: FlatDockCommand): DockCommand = when (val variant = from.variant()) {
        FlatDockCommandVariant.Touched -> DockCommand.Touched(on = from.on())
        FlatDockCommandVariant.Passes -> DockCommand.Passes(fonso = FonsoId(from.fonso()))
        FlatDockCommandVariant.Chosen -> DockCommand.Chosen(fonso = FonsoId(from.fonso()))
        FlatDockCommandVariant.Filter -> DockCommand.Filter(
            value = filterValue(from.value(dockCommandFilterValue)),
            isChosen = from.isChosen(),
        )
        FlatDockCommandVariant.ClearFilter -> DockCommand.ClearFilter
        else -> throw BadBytes("DockCommand $variant")
    }
}
