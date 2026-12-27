// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.DockCommand
import io.cortexkit.alfonso.bridge.FilterValue
import io.cortexkit.alfonso.bridge.OnDetails
import io.cortexkit.alfonso.bridge.OnRoom
import io.cortexkit.alfonso.bridge.WaitsKey
import io.cortexkit.alfonso.bridge.flat.DockCommand as FlatDockCommand
import io.cortexkit.alfonso.bridge.flat.DockCommandVariant as FlatDockCommandVariant
import io.cortexkit.alfonso.bridge.flat.FilterValue as FlatFilterValue
import io.cortexkit.alfonso.bridge.flat.FilterValueVariant as FlatFilterValueVariant
import io.cortexkit.alfonso.bridge.flat.OnDetails as FlatOnDetails
import io.cortexkit.alfonso.bridge.flat.OnDetailsVariant as FlatOnDetailsVariant
import io.cortexkit.alfonso.bridge.flat.OnRoom as FlatOnRoom
import io.cortexkit.alfonso.bridge.flat.OnRoomVariant as FlatOnRoomVariant
import io.cortexkit.alfonso.bridge.flat.WaitsKey as FlatWaitsKey

/** Each function puts one value into the buffer and returns its place there. */
internal class ViewsWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun waitsKey(from: WaitsKey): Int {
        val feature = text(from.feature)
        val code = text(from.code)
        val computer = text(from.computer.text)
        FlatWaitsKey.startWaitsKey(to)
        FlatWaitsKey.addFeature(to, feature)
        FlatWaitsKey.addCode(to, code)
        FlatWaitsKey.addComputer(to, computer)
        FlatWaitsKey.addSince(to, from.since)
        return FlatWaitsKey.endWaitsKey(to)
    }

    fun filterValue(from: FilterValue): Int = when (from) {
        is FilterValue.Workspace -> {
            val id = text(from.id)
            FlatFilterValue.startFilterValue(to)
            FlatFilterValue.addVariant(to, FlatFilterValueVariant.Workspace)
            FlatFilterValue.addId(to, id)
            FlatFilterValue.endFilterValue(to)
        }
        is FilterValue.Program -> {
            val word = text(from.word)
            FlatFilterValue.startFilterValue(to)
            FlatFilterValue.addVariant(to, FlatFilterValueVariant.Program)
            FlatFilterValue.addWord(to, word)
            FlatFilterValue.endFilterValue(to)
        }
        is FilterValue.Label -> {
            val label = text(from.label)
            FlatFilterValue.startFilterValue(to)
            FlatFilterValue.addVariant(to, FlatFilterValueVariant.Label)
            FlatFilterValue.addLabel(to, label)
            FlatFilterValue.endFilterValue(to)
        }
        is FilterValue.Computer -> {
            val computer = text(from.computer.text)
            FlatFilterValue.startFilterValue(to)
            FlatFilterValue.addVariant(to, FlatFilterValueVariant.Computer)
            FlatFilterValue.addComputer(to, computer)
            FlatFilterValue.endFilterValue(to)
        }
        is FilterValue.Project -> {
            val id = text(from.id)
            FlatFilterValue.startFilterValue(to)
            FlatFilterValue.addVariant(to, FlatFilterValueVariant.Project)
            FlatFilterValue.addId(to, id)
            FlatFilterValue.endFilterValue(to)
        }
    }

    fun onDetails(from: OnDetails): Int = when (from) {
        OnDetails.ReadAnew -> {
            FlatOnDetails.startOnDetails(to)
            FlatOnDetails.addVariant(to, FlatOnDetailsVariant.ReadAnew)
            FlatOnDetails.endOnDetails(to)
        }
        is OnDetails.Older -> {
            FlatOnDetails.startOnDetails(to)
            FlatOnDetails.addVariant(to, FlatOnDetailsVariant.Older)
            FlatOnDetails.addTab(to, from.tab.ordinal)
            FlatOnDetails.endOnDetails(to)
        }
        is OnDetails.Choose -> {
            val kind = from.kind?.let { all.details.inDetailsWorkKind(it) } ?: 0
            FlatOnDetails.startOnDetails(to)
            FlatOnDetails.addVariant(to, FlatOnDetailsVariant.Choose)
            FlatOnDetails.addKind(to, kind)
            FlatOnDetails.endOnDetails(to)
        }
        is OnDetails.Card -> {
            val work = from.work?.let { all.details.inDetailsWorkKey(it) } ?: 0
            FlatOnDetails.startOnDetails(to)
            FlatOnDetails.addVariant(to, FlatOnDetailsVariant.Card)
            FlatOnDetails.addWork(to, work)
            FlatOnDetails.endOnDetails(to)
        }
        is OnDetails.Work -> {
            val id = text(from.id)
            FlatOnDetails.startOnDetails(to)
            FlatOnDetails.addVariant(to, FlatOnDetailsVariant.Work)
            FlatOnDetails.addId(to, id)
            FlatOnDetails.endOnDetails(to)
        }
    }

    fun onRoom(from: OnRoom): Int = when (from) {
        is OnRoom.Older -> {
            FlatOnRoom.startOnRoom(to)
            FlatOnRoom.addVariant(to, FlatOnRoomVariant.Older)
            FlatOnRoom.addGap(to, from.gap)
            FlatOnRoom.endOnRoom(to)
        }
        is OnRoom.GoTo -> {
            FlatOnRoom.startOnRoom(to)
            FlatOnRoom.addVariant(to, FlatOnRoomVariant.GoTo)
            FlatOnRoom.addPost(to, from.post)
            FlatOnRoom.endOnRoom(to)
        }
        OnRoom.Moved -> {
            FlatOnRoom.startOnRoom(to)
            FlatOnRoom.addVariant(to, FlatOnRoomVariant.Moved)
            FlatOnRoom.endOnRoom(to)
        }
        is OnRoom.Read -> {
            FlatOnRoom.startOnRoom(to)
            FlatOnRoom.addVariant(to, FlatOnRoomVariant.Read)
            FlatOnRoom.addSeq(to, from.seq)
            FlatOnRoom.endOnRoom(to)
        }
        is OnRoom.Near -> {
            val onScreen = places(from.onScreen) { all.rooms.inRoomsRowKey(it) }
            val beside = places(from.beside) { all.rooms.inRoomsRowKey(it) }
            FlatOnRoom.startOnRoom(to)
            FlatOnRoom.addVariant(to, FlatOnRoomVariant.Near)
            FlatOnRoom.addOnScreen(to, onScreen)
            FlatOnRoom.addBeside(to, beside)
            FlatOnRoom.endOnRoom(to)
        }
    }

    fun dockCommand(from: DockCommand): Int = when (from) {
        is DockCommand.Touched -> {
            FlatDockCommand.startDockCommand(to)
            FlatDockCommand.addVariant(to, FlatDockCommandVariant.Touched)
            FlatDockCommand.addOn(to, from.on)
            FlatDockCommand.endDockCommand(to)
        }
        is DockCommand.Passes -> {
            val fonso = text(from.fonso.text)
            FlatDockCommand.startDockCommand(to)
            FlatDockCommand.addVariant(to, FlatDockCommandVariant.Passes)
            FlatDockCommand.addFonso(to, fonso)
            FlatDockCommand.endDockCommand(to)
        }
        is DockCommand.Chosen -> {
            val fonso = text(from.fonso.text)
            FlatDockCommand.startDockCommand(to)
            FlatDockCommand.addVariant(to, FlatDockCommandVariant.Chosen)
            FlatDockCommand.addFonso(to, fonso)
            FlatDockCommand.endDockCommand(to)
        }
        is DockCommand.Filter -> {
            val value = filterValue(from.value)
            FlatDockCommand.startDockCommand(to)
            FlatDockCommand.addVariant(to, FlatDockCommandVariant.Filter)
            FlatDockCommand.addValue(to, value)
            FlatDockCommand.addIsChosen(to, from.isChosen)
            FlatDockCommand.endDockCommand(to)
        }
        DockCommand.ClearFilter -> {
            FlatDockCommand.startDockCommand(to)
            FlatDockCommand.addVariant(to, FlatDockCommandVariant.ClearFilter)
            FlatDockCommand.endDockCommand(to)
        }
    }
}
