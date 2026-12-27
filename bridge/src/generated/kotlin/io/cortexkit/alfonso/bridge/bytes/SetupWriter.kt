// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InSetupModel as FlatInSetupModel
import io.cortexkit.alfonso.bridge.flat.InSetupZone as FlatInSetupZone
import io.cortexkit.alfonso.bridge.flat.InSetupZoneChange as FlatInSetupZoneChange
import io.cortexkit.alfonso.bridge.setup.Model as ModelOfSetup
import io.cortexkit.alfonso.bridge.setup.Zone as ZoneOfSetup
import io.cortexkit.alfonso.bridge.setup.ZoneChange as ZoneChangeOfSetup

/** Each function puts one value into the buffer and returns its place there. */
internal class SetupWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inSetupModel(from: ModelOfSetup): Int {
        val provider = text(from.provider)
        val model = text(from.model)
        val variantIt = from.variant?.let { text(it) } ?: 0
        val serviceTier = from.serviceTier?.let { text(it) } ?: 0
        FlatInSetupModel.startInSetupModel(to)
        FlatInSetupModel.addProvider(to, provider)
        FlatInSetupModel.addModel(to, model)
        FlatInSetupModel.addVariantIt(to, variantIt)
        FlatInSetupModel.addServiceTier(to, serviceTier)
        return FlatInSetupModel.endInSetupModel(to)
    }

    fun inSetupZone(from: ZoneOfSetup): Int {
        val changes = places(from.changes) { inSetupZoneChange(it) }
        FlatInSetupZone.startInSetupZone(to)
        FlatInSetupZone.addOffset(to, from.offset)
        FlatInSetupZone.addChanges(to, changes)
        return FlatInSetupZone.endInSetupZone(to)
    }

    fun inSetupZoneChange(from: ZoneChangeOfSetup): Int {
        FlatInSetupZoneChange.startInSetupZoneChange(to)
        FlatInSetupZoneChange.addAt(to, from.at)
        FlatInSetupZoneChange.addOffset(to, from.offset)
        return FlatInSetupZoneChange.endInSetupZoneChange(to)
    }
}
