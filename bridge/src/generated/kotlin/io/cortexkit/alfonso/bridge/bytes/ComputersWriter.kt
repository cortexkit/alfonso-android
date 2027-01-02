// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.computers.At as AtOfComputers
import io.cortexkit.alfonso.bridge.computers.OnUpdate as OnUpdateOfComputers
import io.cortexkit.alfonso.bridge.flat.InComputersAt as FlatInComputersAt
import io.cortexkit.alfonso.bridge.flat.InComputersAtVariant as FlatInComputersAtVariant
import io.cortexkit.alfonso.bridge.flat.InComputersOnUpdate as FlatInComputersOnUpdate
import io.cortexkit.alfonso.bridge.flat.InComputersOnUpdateVariant as FlatInComputersOnUpdateVariant

/** Each function puts one value into the buffer and returns its place there. */
internal class ComputersWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inComputersAt(from: AtOfComputers): Int = when (from) {
        AtOfComputers.List -> {
            FlatInComputersAt.startInComputersAt(to)
            FlatInComputersAt.addVariant(to, FlatInComputersAtVariant.List)
            FlatInComputersAt.endInComputersAt(to)
        }
        is AtOfComputers.Computer -> {
            val computer = text(from.computer.text)
            FlatInComputersAt.startInComputersAt(to)
            FlatInComputersAt.addVariant(to, FlatInComputersAtVariant.Computer)
            FlatInComputersAt.addComputer(to, computer)
            FlatInComputersAt.endInComputersAt(to)
        }
        is AtOfComputers.Parts -> {
            val computer = text(from.computer.text)
            FlatInComputersAt.startInComputersAt(to)
            FlatInComputersAt.addVariant(to, FlatInComputersAtVariant.Parts)
            FlatInComputersAt.addComputer(to, computer)
            FlatInComputersAt.endInComputersAt(to)
        }
        AtOfComputers.Updates -> {
            FlatInComputersAt.startInComputersAt(to)
            FlatInComputersAt.addVariant(to, FlatInComputersAtVariant.Updates)
            FlatInComputersAt.endInComputersAt(to)
        }
    }

    fun inComputersOnUpdate(from: OnUpdateOfComputers): Int = when (from) {
        OnUpdateOfComputers.Opens -> {
            FlatInComputersOnUpdate.startInComputersOnUpdate(to)
            FlatInComputersOnUpdate.addVariant(to, FlatInComputersOnUpdateVariant.Opens)
            FlatInComputersOnUpdate.endInComputersOnUpdate(to)
        }
        is OnUpdateOfComputers.Ticks -> {
            val computer = text(from.computer.text)
            FlatInComputersOnUpdate.startInComputersOnUpdate(to)
            FlatInComputersOnUpdate.addVariant(to, FlatInComputersOnUpdateVariant.Ticks)
            FlatInComputersOnUpdate.addSheet(to, from.sheet)
            FlatInComputersOnUpdate.addComputer(to, computer)
            FlatInComputersOnUpdate.addIsTicked(to, from.isTicked)
            FlatInComputersOnUpdate.endInComputersOnUpdate(to)
        }
        is OnUpdateOfComputers.Presses -> {
            FlatInComputersOnUpdate.startInComputersOnUpdate(to)
            FlatInComputersOnUpdate.addVariant(to, FlatInComputersOnUpdateVariant.Presses)
            FlatInComputersOnUpdate.addSheet(to, from.sheet)
            FlatInComputersOnUpdate.addStamp(to, from.stamp)
            FlatInComputersOnUpdate.endInComputersOnUpdate(to)
        }
        is OnUpdateOfComputers.Cancels -> {
            FlatInComputersOnUpdate.startInComputersOnUpdate(to)
            FlatInComputersOnUpdate.addVariant(to, FlatInComputersOnUpdateVariant.Cancels)
            FlatInComputersOnUpdate.addNumber(to, from.number)
            FlatInComputersOnUpdate.endInComputersOnUpdate(to)
        }
        is OnUpdateOfComputers.GoesOn -> {
            val about = text(from.about.text)
            val then = text(from.then.text)
            FlatInComputersOnUpdate.startInComputersOnUpdate(to)
            FlatInComputersOnUpdate.addVariant(to, FlatInComputersOnUpdateVariant.GoesOn)
            FlatInComputersOnUpdate.addAbout(to, about)
            FlatInComputersOnUpdate.addThen(to, then)
            FlatInComputersOnUpdate.addStamp(to, from.stamp)
            FlatInComputersOnUpdate.endInComputersOnUpdate(to)
        }
    }
}
