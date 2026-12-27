// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.connections.ConnectionKey as ConnectionKeyOfConnections
import io.cortexkit.alfonso.bridge.connections.Edit as EditOfConnections
import io.cortexkit.alfonso.bridge.connections.Effect as EffectOfConnections
import io.cortexkit.alfonso.bridge.connections.RuleEffect as RuleEffectOfConnections
import io.cortexkit.alfonso.bridge.connections.TargetKind as TargetKindOfConnections
import io.cortexkit.alfonso.bridge.connections.ToolKey as ToolKeyOfConnections
import io.cortexkit.alfonso.bridge.flat.InConnectionsConnectionKey as FlatInConnectionsConnectionKey
import io.cortexkit.alfonso.bridge.flat.InConnectionsEdit as FlatInConnectionsEdit
import io.cortexkit.alfonso.bridge.flat.InConnectionsEditVariant as FlatInConnectionsEditVariant
import io.cortexkit.alfonso.bridge.flat.InConnectionsToolKey as FlatInConnectionsToolKey

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ConnectionsUpReader(private val all: UpReader) {

    fun inConnectionsConnectionKey(from: FlatInConnectionsConnectionKey): ConnectionKeyOfConnections = ConnectionKeyOfConnections(
        computer = ComputerKey(from.computer()),
        id = from.id(),
    )

    fun inConnectionsEffect(number: Int): EffectOfConnections = EffectOfConnections.entries[number]

    fun inConnectionsRuleEffect(number: Int): RuleEffectOfConnections = RuleEffectOfConnections.entries[number]

    fun inConnectionsToolKey(from: FlatInConnectionsToolKey): ToolKeyOfConnections = ToolKeyOfConnections(
        name = from.name(),
        revision = from.revision(),
    )

    fun inConnectionsTargetKind(number: Int): TargetKindOfConnections = TargetKindOfConnections.entries[number]

    fun inConnectionsEdit(from: FlatInConnectionsEdit): EditOfConnections = when (val variant = from.variant()) {
        FlatInConnectionsEditVariant.Effect -> EditOfConnections.Effect(ruleEffect = inConnectionsRuleEffect(from.ruleEffect()))
        FlatInConnectionsEditVariant.AnyFonso -> EditOfConnections.AnyFonso
        FlatInConnectionsEditVariant.Fonso -> EditOfConnections.Fonso(id = from.id())
        FlatInConnectionsEditVariant.Action -> EditOfConnections.Action(id = from.id())
        FlatInConnectionsEditVariant.Kind -> EditOfConnections.Kind(targetKind = inConnectionsTargetKind(from.targetKind()))
        FlatInConnectionsEditVariant.Text -> EditOfConnections.Text(text = from.text())
        FlatInConnectionsEditVariant.WholeDomain -> EditOfConnections.WholeDomain(on = from.on())
        else -> throw BadBytes("EditOfConnections $variant")
    }
}
