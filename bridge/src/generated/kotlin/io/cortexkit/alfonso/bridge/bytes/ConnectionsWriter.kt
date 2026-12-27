// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.connections.ConnectionKey as ConnectionKeyOfConnections
import io.cortexkit.alfonso.bridge.connections.Edit as EditOfConnections
import io.cortexkit.alfonso.bridge.connections.ToolKey as ToolKeyOfConnections
import io.cortexkit.alfonso.bridge.flat.InConnectionsConnectionKey as FlatInConnectionsConnectionKey
import io.cortexkit.alfonso.bridge.flat.InConnectionsEdit as FlatInConnectionsEdit
import io.cortexkit.alfonso.bridge.flat.InConnectionsEditVariant as FlatInConnectionsEditVariant
import io.cortexkit.alfonso.bridge.flat.InConnectionsToolKey as FlatInConnectionsToolKey

/** Each function puts one value into the buffer and returns its place there. */
internal class ConnectionsWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inConnectionsConnectionKey(from: ConnectionKeyOfConnections): Int {
        val computer = text(from.computer.text)
        val id = text(from.id)
        FlatInConnectionsConnectionKey.startInConnectionsConnectionKey(to)
        FlatInConnectionsConnectionKey.addComputer(to, computer)
        FlatInConnectionsConnectionKey.addId(to, id)
        return FlatInConnectionsConnectionKey.endInConnectionsConnectionKey(to)
    }

    fun inConnectionsToolKey(from: ToolKeyOfConnections): Int {
        val name = text(from.name)
        val revision = text(from.revision)
        FlatInConnectionsToolKey.startInConnectionsToolKey(to)
        FlatInConnectionsToolKey.addName(to, name)
        FlatInConnectionsToolKey.addRevision(to, revision)
        return FlatInConnectionsToolKey.endInConnectionsToolKey(to)
    }

    fun inConnectionsEdit(from: EditOfConnections): Int = when (from) {
        is EditOfConnections.Effect -> {
            FlatInConnectionsEdit.startInConnectionsEdit(to)
            FlatInConnectionsEdit.addVariant(to, FlatInConnectionsEditVariant.Effect)
            FlatInConnectionsEdit.addRuleEffect(to, from.ruleEffect.ordinal)
            FlatInConnectionsEdit.endInConnectionsEdit(to)
        }
        EditOfConnections.AnyFonso -> {
            FlatInConnectionsEdit.startInConnectionsEdit(to)
            FlatInConnectionsEdit.addVariant(to, FlatInConnectionsEditVariant.AnyFonso)
            FlatInConnectionsEdit.endInConnectionsEdit(to)
        }
        is EditOfConnections.Fonso -> {
            val id = text(from.id)
            FlatInConnectionsEdit.startInConnectionsEdit(to)
            FlatInConnectionsEdit.addVariant(to, FlatInConnectionsEditVariant.Fonso)
            FlatInConnectionsEdit.addId(to, id)
            FlatInConnectionsEdit.endInConnectionsEdit(to)
        }
        is EditOfConnections.Action -> {
            val id = text(from.id)
            FlatInConnectionsEdit.startInConnectionsEdit(to)
            FlatInConnectionsEdit.addVariant(to, FlatInConnectionsEditVariant.Action)
            FlatInConnectionsEdit.addId(to, id)
            FlatInConnectionsEdit.endInConnectionsEdit(to)
        }
        is EditOfConnections.Kind -> {
            FlatInConnectionsEdit.startInConnectionsEdit(to)
            FlatInConnectionsEdit.addVariant(to, FlatInConnectionsEditVariant.Kind)
            FlatInConnectionsEdit.addTargetKind(to, from.targetKind.ordinal)
            FlatInConnectionsEdit.endInConnectionsEdit(to)
        }
        is EditOfConnections.Text -> {
            val text = text(from.text)
            FlatInConnectionsEdit.startInConnectionsEdit(to)
            FlatInConnectionsEdit.addVariant(to, FlatInConnectionsEditVariant.Text)
            FlatInConnectionsEdit.addText(to, text)
            FlatInConnectionsEdit.endInConnectionsEdit(to)
        }
        is EditOfConnections.WholeDomain -> {
            FlatInConnectionsEdit.startInConnectionsEdit(to)
            FlatInConnectionsEdit.addVariant(to, FlatInConnectionsEditVariant.WholeDomain)
            FlatInConnectionsEdit.addOn(to, from.on)
            FlatInConnectionsEdit.endInConnectionsEdit(to)
        }
    }
}
