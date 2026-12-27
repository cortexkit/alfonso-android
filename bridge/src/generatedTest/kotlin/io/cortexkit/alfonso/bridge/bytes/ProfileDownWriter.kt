// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InProfileKnown as FlatInProfileKnown
import io.cortexkit.alfonso.bridge.flat.InProfileLineOfReplyLength as FlatInProfileLineOfReplyLength
import io.cortexkit.alfonso.bridge.flat.InProfileLineOfTechnical as FlatInProfileLineOfTechnical
import io.cortexkit.alfonso.bridge.flat.InProfileLineOfText as FlatInProfileLineOfText
import io.cortexkit.alfonso.bridge.flat.InProfileLines as FlatInProfileLines
import io.cortexkit.alfonso.bridge.flat.InProfilePage as FlatInProfilePage
import io.cortexkit.alfonso.bridge.flat.InProfilePlace as FlatInProfilePlace
import io.cortexkit.alfonso.bridge.flat.InProfileProblem as FlatInProfileProblem
import io.cortexkit.alfonso.bridge.flat.InProfileProblemVariant as FlatInProfileProblemVariant
import io.cortexkit.alfonso.bridge.flat.InProfileSaved as FlatInProfileSaved
import io.cortexkit.alfonso.bridge.flat.InProfileSavedEnd as FlatInProfileSavedEnd
import io.cortexkit.alfonso.bridge.flat.InProfileSavedEndVariant as FlatInProfileSavedEndVariant
import io.cortexkit.alfonso.bridge.flat.InProfileScope as FlatInProfileScope
import io.cortexkit.alfonso.bridge.flat.InProfileValueOfReplyLength as FlatInProfileValueOfReplyLength
import io.cortexkit.alfonso.bridge.flat.InProfileValueOfReplyLengthVariant as FlatInProfileValueOfReplyLengthVariant
import io.cortexkit.alfonso.bridge.flat.InProfileValueOfTechnical as FlatInProfileValueOfTechnical
import io.cortexkit.alfonso.bridge.flat.InProfileValueOfTechnicalVariant as FlatInProfileValueOfTechnicalVariant
import io.cortexkit.alfonso.bridge.flat.InProfileValueOfText as FlatInProfileValueOfText
import io.cortexkit.alfonso.bridge.flat.InProfileValueOfTextVariant as FlatInProfileValueOfTextVariant
import io.cortexkit.alfonso.bridge.flat.InProfileWhat as FlatInProfileWhat
import io.cortexkit.alfonso.bridge.flat.InProfileWhatVariant as FlatInProfileWhatVariant
import io.cortexkit.alfonso.bridge.profile.Known as KnownOfProfile
import io.cortexkit.alfonso.bridge.profile.LineOfReplyLength as LineOfReplyLengthOfProfile
import io.cortexkit.alfonso.bridge.profile.LineOfTechnical as LineOfTechnicalOfProfile
import io.cortexkit.alfonso.bridge.profile.LineOfText as LineOfTextOfProfile
import io.cortexkit.alfonso.bridge.profile.Lines as LinesOfProfile
import io.cortexkit.alfonso.bridge.profile.Page as PageOfProfile
import io.cortexkit.alfonso.bridge.profile.Place as PlaceOfProfile
import io.cortexkit.alfonso.bridge.profile.Problem as ProblemOfProfile
import io.cortexkit.alfonso.bridge.profile.Saved as SavedOfProfile
import io.cortexkit.alfonso.bridge.profile.SavedEnd as SavedEndOfProfile
import io.cortexkit.alfonso.bridge.profile.Scope as ScopeOfProfile
import io.cortexkit.alfonso.bridge.profile.ValueOfReplyLength as ValueOfReplyLengthOfProfile
import io.cortexkit.alfonso.bridge.profile.ValueOfTechnical as ValueOfTechnicalOfProfile
import io.cortexkit.alfonso.bridge.profile.ValueOfText as ValueOfTextOfProfile
import io.cortexkit.alfonso.bridge.profile.What as WhatOfProfile

/** Each function puts one value into the buffer and returns its place there. */
internal class ProfileDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inProfilePage(from: PageOfProfile): Int {
        val lines = from.lines?.let { inProfileLines(it) } ?: 0
        val saved = from.saved?.let { inProfileSaved(it) } ?: 0
        val notRead = places(from.notRead) { text(it.text) }
        FlatInProfilePage.startInProfilePage(to)
        FlatInProfilePage.addLines(to, lines)
        from.locked?.let { present { FlatInProfilePage.addLocked(to, it.ordinal) } }
        from.saving?.let { present { FlatInProfilePage.addSaving(to, it.number) } }
        FlatInProfilePage.addSaved(to, saved)
        FlatInProfilePage.addNotRead(to, notRead)
        return FlatInProfilePage.endInProfilePage(to)
    }

    fun inProfileLines(from: LinesOfProfile): Int {
        val name = inProfileLineOfText(from.name)
        val called = inProfileLineOfText(from.called)
        val pronouns = inProfileLineOfText(from.pronouns)
        val technical = inProfileLineOfTechnical(from.technical)
        val replyLength = inProfileLineOfReplyLength(from.replyLength)
        val timeZone = inProfileLineOfText(from.timeZone)
        FlatInProfileLines.startInProfileLines(to)
        FlatInProfileLines.addName(to, name)
        FlatInProfileLines.addCalled(to, called)
        FlatInProfileLines.addPronouns(to, pronouns)
        FlatInProfileLines.addTechnical(to, technical)
        FlatInProfileLines.addReplyLength(to, replyLength)
        FlatInProfileLines.addTimeZone(to, timeZone)
        FlatInProfileLines.addKnownIn(to, from.knownIn)
        return FlatInProfileLines.endInProfileLines(to)
    }

    fun inProfileLineOfText(from: LineOfTextOfProfile): Int {
        val value = inProfileValueOfText(from.value)
        FlatInProfileLineOfText.startInProfileLineOfText(to)
        FlatInProfileLineOfText.addValue(to, value)
        FlatInProfileLineOfText.addIsSaving(to, from.isSaving)
        return FlatInProfileLineOfText.endInProfileLineOfText(to)
    }

    fun inProfileValueOfText(from: ValueOfTextOfProfile): Int = when (from) {
        ValueOfTextOfProfile.NotSet -> {
            FlatInProfileValueOfText.startInProfileValueOfText(to)
            FlatInProfileValueOfText.addVariant(to, FlatInProfileValueOfTextVariant.NotSet)
            FlatInProfileValueOfText.endInProfileValueOfText(to)
        }
        is ValueOfTextOfProfile.Is -> {
            val value = text(from.value)
            FlatInProfileValueOfText.startInProfileValueOfText(to)
            FlatInProfileValueOfText.addVariant(to, FlatInProfileValueOfTextVariant.Is)
            FlatInProfileValueOfText.addValue(to, value)
            FlatInProfileValueOfText.endInProfileValueOfText(to)
        }
        ValueOfTextOfProfile.NotKnown -> {
            FlatInProfileValueOfText.startInProfileValueOfText(to)
            FlatInProfileValueOfText.addVariant(to, FlatInProfileValueOfTextVariant.NotKnown)
            FlatInProfileValueOfText.endInProfileValueOfText(to)
        }
    }

    fun inProfileLineOfTechnical(from: LineOfTechnicalOfProfile): Int {
        val value = inProfileValueOfTechnical(from.value)
        FlatInProfileLineOfTechnical.startInProfileLineOfTechnical(to)
        FlatInProfileLineOfTechnical.addValue(to, value)
        FlatInProfileLineOfTechnical.addIsSaving(to, from.isSaving)
        return FlatInProfileLineOfTechnical.endInProfileLineOfTechnical(to)
    }

    fun inProfileValueOfTechnical(from: ValueOfTechnicalOfProfile): Int = when (from) {
        ValueOfTechnicalOfProfile.NotSet -> {
            FlatInProfileValueOfTechnical.startInProfileValueOfTechnical(to)
            FlatInProfileValueOfTechnical.addVariant(to, FlatInProfileValueOfTechnicalVariant.NotSet)
            FlatInProfileValueOfTechnical.endInProfileValueOfTechnical(to)
        }
        is ValueOfTechnicalOfProfile.Is -> {
            FlatInProfileValueOfTechnical.startInProfileValueOfTechnical(to)
            FlatInProfileValueOfTechnical.addVariant(to, FlatInProfileValueOfTechnicalVariant.Is)
            FlatInProfileValueOfTechnical.addValue(to, from.value.ordinal)
            FlatInProfileValueOfTechnical.endInProfileValueOfTechnical(to)
        }
        ValueOfTechnicalOfProfile.NotKnown -> {
            FlatInProfileValueOfTechnical.startInProfileValueOfTechnical(to)
            FlatInProfileValueOfTechnical.addVariant(to, FlatInProfileValueOfTechnicalVariant.NotKnown)
            FlatInProfileValueOfTechnical.endInProfileValueOfTechnical(to)
        }
    }

    fun inProfileLineOfReplyLength(from: LineOfReplyLengthOfProfile): Int {
        val value = inProfileValueOfReplyLength(from.value)
        FlatInProfileLineOfReplyLength.startInProfileLineOfReplyLength(to)
        FlatInProfileLineOfReplyLength.addValue(to, value)
        FlatInProfileLineOfReplyLength.addIsSaving(to, from.isSaving)
        return FlatInProfileLineOfReplyLength.endInProfileLineOfReplyLength(to)
    }

    fun inProfileValueOfReplyLength(from: ValueOfReplyLengthOfProfile): Int = when (from) {
        ValueOfReplyLengthOfProfile.NotSet -> {
            FlatInProfileValueOfReplyLength.startInProfileValueOfReplyLength(to)
            FlatInProfileValueOfReplyLength.addVariant(to, FlatInProfileValueOfReplyLengthVariant.NotSet)
            FlatInProfileValueOfReplyLength.endInProfileValueOfReplyLength(to)
        }
        is ValueOfReplyLengthOfProfile.Is -> {
            FlatInProfileValueOfReplyLength.startInProfileValueOfReplyLength(to)
            FlatInProfileValueOfReplyLength.addVariant(to, FlatInProfileValueOfReplyLengthVariant.Is)
            FlatInProfileValueOfReplyLength.addValue(to, from.value.ordinal)
            FlatInProfileValueOfReplyLength.endInProfileValueOfReplyLength(to)
        }
        ValueOfReplyLengthOfProfile.NotKnown -> {
            FlatInProfileValueOfReplyLength.startInProfileValueOfReplyLength(to)
            FlatInProfileValueOfReplyLength.addVariant(to, FlatInProfileValueOfReplyLengthVariant.NotKnown)
            FlatInProfileValueOfReplyLength.endInProfileValueOfReplyLength(to)
        }
    }

    fun inProfileSaved(from: SavedOfProfile): Int {
        val what = inProfileWhat(from.what)
        val end = inProfileSavedEnd(from.end)
        FlatInProfileSaved.startInProfileSaved(to)
        FlatInProfileSaved.addId(to, from.id.number)
        FlatInProfileSaved.addWhat(to, what)
        FlatInProfileSaved.addEnd(to, end)
        return FlatInProfileSaved.endInProfileSaved(to)
    }

    fun inProfileWhat(from: WhatOfProfile): Int = when (from) {
        WhatOfProfile.Name -> {
            FlatInProfileWhat.startInProfileWhat(to)
            FlatInProfileWhat.addVariant(to, FlatInProfileWhatVariant.Name)
            FlatInProfileWhat.endInProfileWhat(to)
        }
        WhatOfProfile.Called -> {
            FlatInProfileWhat.startInProfileWhat(to)
            FlatInProfileWhat.addVariant(to, FlatInProfileWhatVariant.Called)
            FlatInProfileWhat.endInProfileWhat(to)
        }
        WhatOfProfile.Pronouns -> {
            FlatInProfileWhat.startInProfileWhat(to)
            FlatInProfileWhat.addVariant(to, FlatInProfileWhatVariant.Pronouns)
            FlatInProfileWhat.endInProfileWhat(to)
        }
        WhatOfProfile.Technical -> {
            FlatInProfileWhat.startInProfileWhat(to)
            FlatInProfileWhat.addVariant(to, FlatInProfileWhatVariant.Technical)
            FlatInProfileWhat.endInProfileWhat(to)
        }
        WhatOfProfile.ReplyLength -> {
            FlatInProfileWhat.startInProfileWhat(to)
            FlatInProfileWhat.addVariant(to, FlatInProfileWhatVariant.ReplyLength)
            FlatInProfileWhat.endInProfileWhat(to)
        }
        WhatOfProfile.TimeZone -> {
            FlatInProfileWhat.startInProfileWhat(to)
            FlatInProfileWhat.addVariant(to, FlatInProfileWhatVariant.TimeZone)
            FlatInProfileWhat.endInProfileWhat(to)
        }
        is WhatOfProfile.Knows -> {
            val scope = inProfileScope(from.scope)
            FlatInProfileWhat.startInProfileWhat(to)
            FlatInProfileWhat.addVariant(to, FlatInProfileWhatVariant.Knows)
            FlatInProfileWhat.addScope(to, scope)
            FlatInProfileWhat.endInProfileWhat(to)
        }
    }

    fun inProfileScope(from: ScopeOfProfile): Int {
        val id = text(from.id)
        FlatInProfileScope.startInProfileScope(to)
        FlatInProfileScope.addKind(to, from.kind.ordinal)
        FlatInProfileScope.addId(to, id)
        return FlatInProfileScope.endInProfileScope(to)
    }

    fun inProfileSavedEnd(from: SavedEndOfProfile): Int = when (from) {
        SavedEndOfProfile.Done -> {
            FlatInProfileSavedEnd.startInProfileSavedEnd(to)
            FlatInProfileSavedEnd.addVariant(to, FlatInProfileSavedEndVariant.Done)
            FlatInProfileSavedEnd.endInProfileSavedEnd(to)
        }
        is SavedEndOfProfile.Problem -> {
            val problem = inProfileProblem(from.problem)
            FlatInProfileSavedEnd.startInProfileSavedEnd(to)
            FlatInProfileSavedEnd.addVariant(to, FlatInProfileSavedEndVariant.Problem)
            FlatInProfileSavedEnd.addProblem(to, problem)
            FlatInProfileSavedEnd.endInProfileSavedEnd(to)
        }
        SavedEndOfProfile.UnknownTimeZone -> {
            FlatInProfileSavedEnd.startInProfileSavedEnd(to)
            FlatInProfileSavedEnd.addVariant(to, FlatInProfileSavedEndVariant.UnknownTimeZone)
            FlatInProfileSavedEnd.endInProfileSavedEnd(to)
        }
        SavedEndOfProfile.PlaceGone -> {
            FlatInProfileSavedEnd.startInProfileSavedEnd(to)
            FlatInProfileSavedEnd.addVariant(to, FlatInProfileSavedEndVariant.PlaceGone)
            FlatInProfileSavedEnd.endInProfileSavedEnd(to)
        }
        SavedEndOfProfile.NotSaved -> {
            FlatInProfileSavedEnd.startInProfileSavedEnd(to)
            FlatInProfileSavedEnd.addVariant(to, FlatInProfileSavedEndVariant.NotSaved)
            FlatInProfileSavedEnd.endInProfileSavedEnd(to)
        }
        SavedEndOfProfile.NotConfirmed -> {
            FlatInProfileSavedEnd.startInProfileSavedEnd(to)
            FlatInProfileSavedEnd.addVariant(to, FlatInProfileSavedEndVariant.NotConfirmed)
            FlatInProfileSavedEnd.endInProfileSavedEnd(to)
        }
    }

    fun inProfileProblem(from: ProblemOfProfile): Int = when (from) {
        is ProblemOfProfile.TooLong -> {
            FlatInProfileProblem.startInProfileProblem(to)
            FlatInProfileProblem.addVariant(to, FlatInProfileProblemVariant.TooLong)
            FlatInProfileProblem.addMost(to, from.most)
            FlatInProfileProblem.endInProfileProblem(to)
        }
        ProblemOfProfile.NotOneLine -> {
            FlatInProfileProblem.startInProfileProblem(to)
            FlatInProfileProblem.addVariant(to, FlatInProfileProblemVariant.NotOneLine)
            FlatInProfileProblem.endInProfileProblem(to)
        }
    }

    fun inProfileKnown(from: KnownOfProfile): Int {
        val places = places(from.places) { inProfilePlace(it) }
        val notRead = places(from.notRead) { text(it.text) }
        val away = places(from.away) { text(it.text) }
        FlatInProfileKnown.startInProfileKnown(to)
        FlatInProfileKnown.addPlaces(to, places)
        FlatInProfileKnown.addIsReading(to, from.isReading)
        FlatInProfileKnown.addNotRead(to, notRead)
        FlatInProfileKnown.addAway(to, away)
        return FlatInProfileKnown.endInProfileKnown(to)
    }

    fun inProfilePlace(from: PlaceOfProfile): Int {
        val scope = inProfileScope(from.scope)
        val name = from.name?.let { text(it) } ?: 0
        val text = inProfileLineOfText(from.text)
        FlatInProfilePlace.startInProfilePlace(to)
        FlatInProfilePlace.addScope(to, scope)
        FlatInProfilePlace.addName(to, name)
        FlatInProfilePlace.addText(to, text)
        from.locked?.let { present { FlatInProfilePlace.addLocked(to, it.ordinal) } }
        return FlatInProfilePlace.endInProfilePlace(to)
    }
}
