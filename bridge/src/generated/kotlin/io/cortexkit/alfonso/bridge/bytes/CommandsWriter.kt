// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.commands.CommandKey as CommandKeyOfCommands
import io.cortexkit.alfonso.bridge.commands.Given as GivenOfCommands
import io.cortexkit.alfonso.bridge.flat.InCommandsCommandKey as FlatInCommandsCommandKey
import io.cortexkit.alfonso.bridge.flat.InCommandsGiven as FlatInCommandsGiven
import io.cortexkit.alfonso.bridge.flat.InCommandsGivenVariant as FlatInCommandsGivenVariant

/** Each function puts one value into the buffer and returns its place there. */
internal class CommandsWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inCommandsCommandKey(from: CommandKeyOfCommands): Int {
        val service = text(from.service)
        val id = text(from.id)
        FlatInCommandsCommandKey.startInCommandsCommandKey(to)
        FlatInCommandsCommandKey.addService(to, service)
        FlatInCommandsCommandKey.addId(to, id)
        return FlatInCommandsCommandKey.endInCommandsCommandKey(to)
    }

    fun inCommandsGiven(from: GivenOfCommands): Int = when (from) {
        is GivenOfCommands.Text -> {
            val text = text(from.text)
            FlatInCommandsGiven.startInCommandsGiven(to)
            FlatInCommandsGiven.addVariant(to, FlatInCommandsGivenVariant.Text)
            FlatInCommandsGiven.addText(to, text)
            FlatInCommandsGiven.endInCommandsGiven(to)
        }
        is GivenOfCommands.Choice -> {
            val value = text(from.value)
            FlatInCommandsGiven.startInCommandsGiven(to)
            FlatInCommandsGiven.addVariant(to, FlatInCommandsGivenVariant.Choice)
            FlatInCommandsGiven.addValue(to, value)
            FlatInCommandsGiven.endInCommandsGiven(to)
        }
        is GivenOfCommands.Switch -> {
            FlatInCommandsGiven.startInCommandsGiven(to)
            FlatInCommandsGiven.addVariant(to, FlatInCommandsGivenVariant.Switch)
            FlatInCommandsGiven.addIsOn(to, from.isOn)
            FlatInCommandsGiven.endInCommandsGiven(to)
        }
    }
}
