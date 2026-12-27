// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.details.WorkKey as WorkKeyOfDetails
import io.cortexkit.alfonso.bridge.details.WorkKind as WorkKindOfDetails
import io.cortexkit.alfonso.bridge.flat.InDetailsWorkKey as FlatInDetailsWorkKey
import io.cortexkit.alfonso.bridge.flat.InDetailsWorkKind as FlatInDetailsWorkKind
import io.cortexkit.alfonso.bridge.flat.InDetailsWorkKindVariant as FlatInDetailsWorkKindVariant

/** Each function puts one value into the buffer and returns its place there. */
internal class DetailsWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inDetailsWorkKey(from: WorkKeyOfDetails): Int {
        val kind = inDetailsWorkKind(from.kind)
        val id = text(from.id)
        FlatInDetailsWorkKey.startInDetailsWorkKey(to)
        FlatInDetailsWorkKey.addKind(to, kind)
        FlatInDetailsWorkKey.addId(to, id)
        return FlatInDetailsWorkKey.endInDetailsWorkKey(to)
    }

    fun inDetailsWorkKind(from: WorkKindOfDetails): Int = when (from) {
        WorkKindOfDetails.Mason -> {
            FlatInDetailsWorkKind.startInDetailsWorkKind(to)
            FlatInDetailsWorkKind.addVariant(to, FlatInDetailsWorkKindVariant.Mason)
            FlatInDetailsWorkKind.endInDetailsWorkKind(to)
        }
        WorkKindOfDetails.Sidekick -> {
            FlatInDetailsWorkKind.startInDetailsWorkKind(to)
            FlatInDetailsWorkKind.addVariant(to, FlatInDetailsWorkKindVariant.Sidekick)
            FlatInDetailsWorkKind.endInDetailsWorkKind(to)
        }
        WorkKindOfDetails.Consult -> {
            FlatInDetailsWorkKind.startInDetailsWorkKind(to)
            FlatInDetailsWorkKind.addVariant(to, FlatInDetailsWorkKindVariant.Consult)
            FlatInDetailsWorkKind.endInDetailsWorkKind(to)
        }
        WorkKindOfDetails.Campaign -> {
            FlatInDetailsWorkKind.startInDetailsWorkKind(to)
            FlatInDetailsWorkKind.addVariant(to, FlatInDetailsWorkKindVariant.Campaign)
            FlatInDetailsWorkKind.endInDetailsWorkKind(to)
        }
        is WorkKindOfDetails.Other -> {
            val word = text(from.word)
            FlatInDetailsWorkKind.startInDetailsWorkKind(to)
            FlatInDetailsWorkKind.addVariant(to, FlatInDetailsWorkKindVariant.Other)
            FlatInDetailsWorkKind.addWord(to, word)
            FlatInDetailsWorkKind.endInDetailsWorkKind(to)
        }
    }
}
