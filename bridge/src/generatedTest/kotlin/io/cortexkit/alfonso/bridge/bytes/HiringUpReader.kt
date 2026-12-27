// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InHiringPersonaPreview as FlatInHiringPersonaPreview
import io.cortexkit.alfonso.bridge.flat.PersonaInfo as FlatPersonaInfo
import io.cortexkit.alfonso.bridge.hiring.Field as FieldOfHiring
import io.cortexkit.alfonso.bridge.hiring.PersonaPreview as PersonaPreviewOfHiring

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class HiringUpReader(private val all: UpReader) {
    private val inHiringPersonaPreviewInfo = FlatPersonaInfo()

    fun inHiringPersonaPreview(from: FlatInHiringPersonaPreview): PersonaPreviewOfHiring = PersonaPreviewOfHiring(
        selector = from.selector(),
        info = from.info(inHiringPersonaPreviewInfo)?.let { all.wire.personaInfo(it) },
    )

    fun inHiringField(number: Int): FieldOfHiring = FieldOfHiring.entries[number]
}
