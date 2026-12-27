// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InProfileChange as FlatInProfileChange
import io.cortexkit.alfonso.bridge.flat.InProfileChangeVariant as FlatInProfileChangeVariant
import io.cortexkit.alfonso.bridge.flat.InProfileScope as FlatInProfileScope
import io.cortexkit.alfonso.bridge.profile.Change as ChangeOfProfile
import io.cortexkit.alfonso.bridge.profile.Scope as ScopeOfProfile

/** Each function puts one value into the buffer and returns its place there. */
internal class ProfileWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inProfileScope(from: ScopeOfProfile): Int {
        val id = text(from.id)
        FlatInProfileScope.startInProfileScope(to)
        FlatInProfileScope.addKind(to, from.kind.ordinal)
        FlatInProfileScope.addId(to, id)
        return FlatInProfileScope.endInProfileScope(to)
    }

    fun inProfileChange(from: ChangeOfProfile): Int = when (from) {
        is ChangeOfProfile.Name -> {
            val text = text(from.text)
            FlatInProfileChange.startInProfileChange(to)
            FlatInProfileChange.addVariant(to, FlatInProfileChangeVariant.Name)
            FlatInProfileChange.addText(to, text)
            FlatInProfileChange.endInProfileChange(to)
        }
        is ChangeOfProfile.Called -> {
            val text = text(from.text)
            FlatInProfileChange.startInProfileChange(to)
            FlatInProfileChange.addVariant(to, FlatInProfileChangeVariant.Called)
            FlatInProfileChange.addText(to, text)
            FlatInProfileChange.endInProfileChange(to)
        }
        is ChangeOfProfile.Pronouns -> {
            val text = text(from.text)
            FlatInProfileChange.startInProfileChange(to)
            FlatInProfileChange.addVariant(to, FlatInProfileChangeVariant.Pronouns)
            FlatInProfileChange.addText(to, text)
            FlatInProfileChange.endInProfileChange(to)
        }
        is ChangeOfProfile.Technical -> {
            FlatInProfileChange.startInProfileChange(to)
            FlatInProfileChange.addVariant(to, FlatInProfileChangeVariant.Technical)
            FlatInProfileChange.addTechnical(to, from.technical.ordinal)
            FlatInProfileChange.endInProfileChange(to)
        }
        is ChangeOfProfile.ReplyLength -> {
            FlatInProfileChange.startInProfileChange(to)
            FlatInProfileChange.addVariant(to, FlatInProfileChangeVariant.ReplyLength)
            FlatInProfileChange.addReplyLength(to, from.replyLength.ordinal)
            FlatInProfileChange.endInProfileChange(to)
        }
        is ChangeOfProfile.TimeZone -> {
            val timeZoneText = from.text?.let { text(it) } ?: 0
            FlatInProfileChange.startInProfileChange(to)
            FlatInProfileChange.addVariant(to, FlatInProfileChangeVariant.TimeZone)
            FlatInProfileChange.addTimeZoneText(to, timeZoneText)
            FlatInProfileChange.endInProfileChange(to)
        }
        is ChangeOfProfile.Knows -> {
            val scope = inProfileScope(from.scope)
            val text = text(from.text)
            FlatInProfileChange.startInProfileChange(to)
            FlatInProfileChange.addVariant(to, FlatInProfileChangeVariant.Knows)
            FlatInProfileChange.addScope(to, scope)
            FlatInProfileChange.addText(to, text)
            FlatInProfileChange.endInProfileChange(to)
        }
    }
}
