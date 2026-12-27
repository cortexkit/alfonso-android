// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.flat.InQuotasAccountKey as FlatInQuotasAccountKey
import io.cortexkit.alfonso.bridge.flat.InQuotasAccountKeyVariant as FlatInQuotasAccountKeyVariant
import io.cortexkit.alfonso.bridge.flat.InQuotasResetKind as FlatInQuotasResetKind
import io.cortexkit.alfonso.bridge.flat.InQuotasResetKindVariant as FlatInQuotasResetKindVariant
import io.cortexkit.alfonso.bridge.quotas.AccountKey as AccountKeyOfQuotas
import io.cortexkit.alfonso.bridge.quotas.ResetKind as ResetKindOfQuotas

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class QuotasUpReader(private val all: UpReader) {

    fun inQuotasAccountKey(from: FlatInQuotasAccountKey): AccountKeyOfQuotas = when (val variant = from.variant()) {
        FlatInQuotasAccountKeyVariant.Shared -> AccountKeyOfQuotas.Shared(
            provider = from.provider(),
            account = from.account(),
            person = from.person(),
        )
        FlatInQuotasAccountKeyVariant.SameKey -> AccountKeyOfQuotas.SameKey(provider = from.provider(), key = from.key())
        FlatInQuotasAccountKeyVariant.Own -> AccountKeyOfQuotas.Own(
            computer = ComputerKey(from.computer()),
            provider = from.provider(),
            account = from.ownAccount(),
            person = from.person(),
            signIn = from.signIn(),
            number = from.number(),
        )
        else -> throw BadBytes("AccountKeyOfQuotas $variant")
    }

    fun inQuotasResetKind(from: FlatInQuotasResetKind): ResetKindOfQuotas = when (val variant = from.variant()) {
        FlatInQuotasResetKindVariant.Session -> ResetKindOfQuotas.Session
        FlatInQuotasResetKindVariant.Weekly -> ResetKindOfQuotas.Weekly
        FlatInQuotasResetKindVariant.Full -> ResetKindOfQuotas.Full
        FlatInQuotasResetKindVariant.ModelWeekly -> ResetKindOfQuotas.ModelWeekly
        FlatInQuotasResetKindVariant.Other -> ResetKindOfQuotas.Other(word = from.word())
        else -> throw BadBytes("ResetKindOfQuotas $variant")
    }
}
