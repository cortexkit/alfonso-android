// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InProfileChange as FlatInProfileChange
import io.cortexkit.alfonso.bridge.flat.InProfileChangeVariant as FlatInProfileChangeVariant
import io.cortexkit.alfonso.bridge.flat.InProfileScope as FlatInProfileScope
import io.cortexkit.alfonso.bridge.profile.Change as ChangeOfProfile
import io.cortexkit.alfonso.bridge.profile.ReplyLength as ReplyLengthOfProfile
import io.cortexkit.alfonso.bridge.profile.Scope as ScopeOfProfile
import io.cortexkit.alfonso.bridge.profile.ScopeKind as ScopeKindOfProfile
import io.cortexkit.alfonso.bridge.profile.Technical as TechnicalOfProfile

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ProfileUpReader(private val all: UpReader) {
    private val inProfileChangeKnowsScope = FlatInProfileScope()

    fun inProfileTechnical(number: Int): TechnicalOfProfile = TechnicalOfProfile.entries[number]

    fun inProfileReplyLength(number: Int): ReplyLengthOfProfile = ReplyLengthOfProfile.entries[number]

    fun inProfileScope(from: FlatInProfileScope): ScopeOfProfile = ScopeOfProfile(
        kind = inProfileScopeKind(from.kind()),
        id = from.id(),
    )

    fun inProfileScopeKind(number: Int): ScopeKindOfProfile = ScopeKindOfProfile.entries[number]

    fun inProfileChange(from: FlatInProfileChange): ChangeOfProfile = when (val variant = from.variant()) {
        FlatInProfileChangeVariant.Name -> ChangeOfProfile.Name(text = from.text())
        FlatInProfileChangeVariant.Called -> ChangeOfProfile.Called(text = from.text())
        FlatInProfileChangeVariant.Pronouns -> ChangeOfProfile.Pronouns(text = from.text())
        FlatInProfileChangeVariant.Technical -> ChangeOfProfile.Technical(technical = inProfileTechnical(from.technical()))
        FlatInProfileChangeVariant.ReplyLength -> ChangeOfProfile.ReplyLength(replyLength = inProfileReplyLength(from.replyLength()))
        FlatInProfileChangeVariant.TimeZone -> ChangeOfProfile.TimeZone(text = from.timeZoneText())
        FlatInProfileChangeVariant.Knows -> ChangeOfProfile.Knows(
            scope = inProfileScope(from.scope(inProfileChangeKnowsScope)),
            text = from.text(),
        )
        else -> throw BadBytes("ChangeOfProfile $variant")
    }
}
