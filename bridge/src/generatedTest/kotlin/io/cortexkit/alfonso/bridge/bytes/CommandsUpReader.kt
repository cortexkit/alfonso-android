// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.commands.CommandKey as CommandKeyOfCommands
import io.cortexkit.alfonso.bridge.commands.Given as GivenOfCommands
import io.cortexkit.alfonso.bridge.flat.InCommandsCommandKey as FlatInCommandsCommandKey
import io.cortexkit.alfonso.bridge.flat.InCommandsGiven as FlatInCommandsGiven
import io.cortexkit.alfonso.bridge.flat.InCommandsGivenVariant as FlatInCommandsGivenVariant

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class CommandsUpReader(private val all: UpReader) {

    fun inCommandsCommandKey(from: FlatInCommandsCommandKey): CommandKeyOfCommands = CommandKeyOfCommands(
        service = from.service(),
        id = from.id(),
    )

    fun inCommandsGiven(from: FlatInCommandsGiven): GivenOfCommands = when (val variant = from.variant()) {
        FlatInCommandsGivenVariant.Text -> GivenOfCommands.Text(text = from.text())
        FlatInCommandsGivenVariant.Choice -> GivenOfCommands.Choice(value = from.value())
        FlatInCommandsGivenVariant.Switch -> GivenOfCommands.Switch(isOn = from.isOn())
        else -> throw BadBytes("GivenOfCommands $variant")
    }
}
