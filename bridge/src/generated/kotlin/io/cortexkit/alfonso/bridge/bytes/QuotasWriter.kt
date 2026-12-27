// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InQuotasAccountKey as FlatInQuotasAccountKey
import io.cortexkit.alfonso.bridge.flat.InQuotasAccountKeyVariant as FlatInQuotasAccountKeyVariant
import io.cortexkit.alfonso.bridge.flat.InQuotasResetKind as FlatInQuotasResetKind
import io.cortexkit.alfonso.bridge.flat.InQuotasResetKindVariant as FlatInQuotasResetKindVariant
import io.cortexkit.alfonso.bridge.quotas.AccountKey as AccountKeyOfQuotas
import io.cortexkit.alfonso.bridge.quotas.ResetKind as ResetKindOfQuotas

/** Each function puts one value into the buffer and returns its place there. */
internal class QuotasWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inQuotasAccountKey(from: AccountKeyOfQuotas): Int = when (from) {
        is AccountKeyOfQuotas.Shared -> {
            val provider = text(from.provider)
            val account = text(from.account)
            val person = from.person?.let { text(it) } ?: 0
            FlatInQuotasAccountKey.startInQuotasAccountKey(to)
            FlatInQuotasAccountKey.addVariant(to, FlatInQuotasAccountKeyVariant.Shared)
            FlatInQuotasAccountKey.addProvider(to, provider)
            FlatInQuotasAccountKey.addAccount(to, account)
            FlatInQuotasAccountKey.addPerson(to, person)
            FlatInQuotasAccountKey.endInQuotasAccountKey(to)
        }
        is AccountKeyOfQuotas.SameKey -> {
            val provider = text(from.provider)
            val key = text(from.key)
            FlatInQuotasAccountKey.startInQuotasAccountKey(to)
            FlatInQuotasAccountKey.addVariant(to, FlatInQuotasAccountKeyVariant.SameKey)
            FlatInQuotasAccountKey.addProvider(to, provider)
            FlatInQuotasAccountKey.addKey(to, key)
            FlatInQuotasAccountKey.endInQuotasAccountKey(to)
        }
        is AccountKeyOfQuotas.Own -> {
            val computer = text(from.computer.text)
            val provider = text(from.provider)
            val ownAccount = from.account?.let { text(it) } ?: 0
            val person = from.person?.let { text(it) } ?: 0
            val signIn = from.signIn?.let { text(it) } ?: 0
            FlatInQuotasAccountKey.startInQuotasAccountKey(to)
            FlatInQuotasAccountKey.addVariant(to, FlatInQuotasAccountKeyVariant.Own)
            FlatInQuotasAccountKey.addComputer(to, computer)
            FlatInQuotasAccountKey.addProvider(to, provider)
            FlatInQuotasAccountKey.addOwnAccount(to, ownAccount)
            FlatInQuotasAccountKey.addPerson(to, person)
            FlatInQuotasAccountKey.addSignIn(to, signIn)
            FlatInQuotasAccountKey.addNumber(to, from.number)
            FlatInQuotasAccountKey.endInQuotasAccountKey(to)
        }
    }

    fun inQuotasResetKind(from: ResetKindOfQuotas): Int = when (from) {
        ResetKindOfQuotas.Session -> {
            FlatInQuotasResetKind.startInQuotasResetKind(to)
            FlatInQuotasResetKind.addVariant(to, FlatInQuotasResetKindVariant.Session)
            FlatInQuotasResetKind.endInQuotasResetKind(to)
        }
        ResetKindOfQuotas.Weekly -> {
            FlatInQuotasResetKind.startInQuotasResetKind(to)
            FlatInQuotasResetKind.addVariant(to, FlatInQuotasResetKindVariant.Weekly)
            FlatInQuotasResetKind.endInQuotasResetKind(to)
        }
        ResetKindOfQuotas.Full -> {
            FlatInQuotasResetKind.startInQuotasResetKind(to)
            FlatInQuotasResetKind.addVariant(to, FlatInQuotasResetKindVariant.Full)
            FlatInQuotasResetKind.endInQuotasResetKind(to)
        }
        ResetKindOfQuotas.ModelWeekly -> {
            FlatInQuotasResetKind.startInQuotasResetKind(to)
            FlatInQuotasResetKind.addVariant(to, FlatInQuotasResetKindVariant.ModelWeekly)
            FlatInQuotasResetKind.endInQuotasResetKind(to)
        }
        is ResetKindOfQuotas.Other -> {
            val word = text(from.word)
            FlatInQuotasResetKind.startInQuotasResetKind(to)
            FlatInQuotasResetKind.addVariant(to, FlatInQuotasResetKindVariant.Other)
            FlatInQuotasResetKind.addWord(to, word)
            FlatInQuotasResetKind.endInQuotasResetKind(to)
        }
    }
}
