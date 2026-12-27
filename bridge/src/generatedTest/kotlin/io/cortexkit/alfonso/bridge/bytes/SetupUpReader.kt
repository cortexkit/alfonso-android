// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InSetupModel as FlatInSetupModel
import io.cortexkit.alfonso.bridge.flat.InSetupZone as FlatInSetupZone
import io.cortexkit.alfonso.bridge.flat.InSetupZoneChange as FlatInSetupZoneChange
import io.cortexkit.alfonso.bridge.setup.ApplyButton as ApplyButtonOfSetup
import io.cortexkit.alfonso.bridge.setup.Model as ModelOfSetup
import io.cortexkit.alfonso.bridge.setup.Place as PlaceOfSetup
import io.cortexkit.alfonso.bridge.setup.QuietKind as QuietKindOfSetup
import io.cortexkit.alfonso.bridge.setup.Until as UntilOfSetup
import io.cortexkit.alfonso.bridge.setup.Zone as ZoneOfSetup
import io.cortexkit.alfonso.bridge.setup.ZoneChange as ZoneChangeOfSetup

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class SetupUpReader(private val all: UpReader) {
    private val inSetupZoneChanges = FlatInSetupZoneChange()

    fun inSetupPlace(number: Int): PlaceOfSetup = PlaceOfSetup.entries[number]

    fun inSetupModel(from: FlatInSetupModel): ModelOfSetup = ModelOfSetup(
        provider = from.provider(),
        model = from.model(),
        variant = from.variantIt(),
        serviceTier = from.serviceTier(),
    )

    fun inSetupQuietKind(number: Int): QuietKindOfSetup = QuietKindOfSetup.entries[number]

    fun inSetupUntil(number: Int): UntilOfSetup = UntilOfSetup.entries[number]

    fun inSetupApplyButton(number: Int): ApplyButtonOfSetup = ApplyButtonOfSetup.entries[number]

    fun inSetupZone(from: FlatInSetupZone): ZoneOfSetup = ZoneOfSetup(
        offset = from.offset(),
        changes = list(from.changesLength()) { inSetupZoneChange(from.changes(inSetupZoneChanges, it)) },
    )

    fun inSetupZoneChange(from: FlatInSetupZoneChange): ZoneChangeOfSetup = ZoneChangeOfSetup(
        at = from.at(),
        offset = from.offset(),
    )
}
