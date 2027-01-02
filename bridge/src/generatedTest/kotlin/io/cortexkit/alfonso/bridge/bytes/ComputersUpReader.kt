// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.computers.At as AtOfComputers
import io.cortexkit.alfonso.bridge.computers.OnUpdate as OnUpdateOfComputers
import io.cortexkit.alfonso.bridge.flat.InComputersAt as FlatInComputersAt
import io.cortexkit.alfonso.bridge.flat.InComputersAtVariant as FlatInComputersAtVariant
import io.cortexkit.alfonso.bridge.flat.InComputersOnUpdate as FlatInComputersOnUpdate
import io.cortexkit.alfonso.bridge.flat.InComputersOnUpdateVariant as FlatInComputersOnUpdateVariant

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ComputersUpReader(private val all: UpReader) {

    fun inComputersAt(from: FlatInComputersAt): AtOfComputers = when (val variant = from.variant()) {
        FlatInComputersAtVariant.List -> AtOfComputers.List
        FlatInComputersAtVariant.Computer -> AtOfComputers.Computer(computer = ComputerKey(from.computer()))
        FlatInComputersAtVariant.Parts -> AtOfComputers.Parts(computer = ComputerKey(from.computer()))
        FlatInComputersAtVariant.Updates -> AtOfComputers.Updates
        else -> throw BadBytes("AtOfComputers $variant")
    }

    fun inComputersOnUpdate(from: FlatInComputersOnUpdate): OnUpdateOfComputers = when (val variant = from.variant()) {
        FlatInComputersOnUpdateVariant.Opens -> OnUpdateOfComputers.Opens
        FlatInComputersOnUpdateVariant.Ticks -> OnUpdateOfComputers.Ticks(
            sheet = from.sheet(),
            computer = ComputerKey(from.computer()),
            isTicked = from.isTicked(),
        )
        FlatInComputersOnUpdateVariant.Presses -> OnUpdateOfComputers.Presses(sheet = from.sheet(), stamp = from.stamp())
        FlatInComputersOnUpdateVariant.Cancels -> OnUpdateOfComputers.Cancels(number = from.number())
        FlatInComputersOnUpdateVariant.GoesOn -> OnUpdateOfComputers.GoesOn(
            about = ComputerKey(from.about()),
            then = ComputerKey(from.then()),
            stamp = from.stamp(),
        )
        else -> throw BadBytes("OnUpdateOfComputers $variant")
    }
}
