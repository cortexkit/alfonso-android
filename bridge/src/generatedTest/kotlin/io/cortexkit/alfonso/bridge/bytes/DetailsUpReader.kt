// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.details.Tab as TabOfDetails
import io.cortexkit.alfonso.bridge.details.WorkKey as WorkKeyOfDetails
import io.cortexkit.alfonso.bridge.details.WorkKind as WorkKindOfDetails
import io.cortexkit.alfonso.bridge.flat.InDetailsWorkKey as FlatInDetailsWorkKey
import io.cortexkit.alfonso.bridge.flat.InDetailsWorkKind as FlatInDetailsWorkKind
import io.cortexkit.alfonso.bridge.flat.InDetailsWorkKindVariant as FlatInDetailsWorkKindVariant

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class DetailsUpReader(private val all: UpReader) {
    private val inDetailsWorkKeyKind = FlatInDetailsWorkKind()

    fun inDetailsWorkKey(from: FlatInDetailsWorkKey): WorkKeyOfDetails = WorkKeyOfDetails(
        kind = inDetailsWorkKind(from.kind(inDetailsWorkKeyKind)),
        id = from.id(),
    )

    fun inDetailsWorkKind(from: FlatInDetailsWorkKind): WorkKindOfDetails = when (val variant = from.variant()) {
        FlatInDetailsWorkKindVariant.Mason -> WorkKindOfDetails.Mason
        FlatInDetailsWorkKindVariant.Sidekick -> WorkKindOfDetails.Sidekick
        FlatInDetailsWorkKindVariant.Consult -> WorkKindOfDetails.Consult
        FlatInDetailsWorkKindVariant.Campaign -> WorkKindOfDetails.Campaign
        FlatInDetailsWorkKindVariant.Other -> WorkKindOfDetails.Other(word = from.word())
        else -> throw BadBytes("WorkKindOfDetails $variant")
    }

    fun inDetailsTab(number: Int): TabOfDetails = TabOfDetails.entries[number]
}
