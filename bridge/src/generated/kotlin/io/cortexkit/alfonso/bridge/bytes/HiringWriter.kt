// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InHiringPersonaPreview as FlatInHiringPersonaPreview
import io.cortexkit.alfonso.bridge.hiring.PersonaPreview as PersonaPreviewOfHiring

/** Each function puts one value into the buffer and returns its place there. */
internal class HiringWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inHiringPersonaPreview(from: PersonaPreviewOfHiring): Int {
        val selector = text(from.selector)
        val info = from.info?.let { all.wire.personaInfo(it) } ?: 0
        FlatInHiringPersonaPreview.startInHiringPersonaPreview(to)
        FlatInHiringPersonaPreview.addSelector(to, selector)
        FlatInHiringPersonaPreview.addInfo(to, info)
        return FlatInHiringPersonaPreview.endInHiringPersonaPreview(to)
    }
}
