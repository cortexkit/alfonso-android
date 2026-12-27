// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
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
import io.cortexkit.alfonso.bridge.profile.Locked as LockedOfProfile
import io.cortexkit.alfonso.bridge.profile.Page as PageOfProfile
import io.cortexkit.alfonso.bridge.profile.Place as PlaceOfProfile
import io.cortexkit.alfonso.bridge.profile.Problem as ProblemOfProfile
import io.cortexkit.alfonso.bridge.profile.ReplyLength as ReplyLengthOfProfile
import io.cortexkit.alfonso.bridge.profile.SaveId as SaveIdOfProfile
import io.cortexkit.alfonso.bridge.profile.Saved as SavedOfProfile
import io.cortexkit.alfonso.bridge.profile.SavedEnd as SavedEndOfProfile
import io.cortexkit.alfonso.bridge.profile.Scope as ScopeOfProfile
import io.cortexkit.alfonso.bridge.profile.ScopeKind as ScopeKindOfProfile
import io.cortexkit.alfonso.bridge.profile.Technical as TechnicalOfProfile
import io.cortexkit.alfonso.bridge.profile.ValueOfReplyLength as ValueOfReplyLengthOfProfile
import io.cortexkit.alfonso.bridge.profile.ValueOfTechnical as ValueOfTechnicalOfProfile
import io.cortexkit.alfonso.bridge.profile.ValueOfText as ValueOfTextOfProfile
import io.cortexkit.alfonso.bridge.profile.What as WhatOfProfile

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ProfileReader(private val all: DownReader) {
    private val inProfileKnownPlaces = FlatInProfilePlace()
    private val inProfileLineOfReplyLengthValue = FlatInProfileValueOfReplyLength()
    private val inProfileLineOfTechnicalValue = FlatInProfileValueOfTechnical()
    private val inProfileLineOfTextValue = FlatInProfileValueOfText()
    private val inProfileLinesCalled = FlatInProfileLineOfText()
    private val inProfileLinesName = FlatInProfileLineOfText()
    private val inProfileLinesPronouns = FlatInProfileLineOfText()
    private val inProfileLinesReplyLength = FlatInProfileLineOfReplyLength()
    private val inProfileLinesTechnical = FlatInProfileLineOfTechnical()
    private val inProfileLinesTimeZone = FlatInProfileLineOfText()
    private val inProfilePageLines = FlatInProfileLines()
    private val inProfilePageSaved = FlatInProfileSaved()
    private val inProfilePlaceScope = FlatInProfileScope()
    private val inProfilePlaceText = FlatInProfileLineOfText()
    private val inProfileSavedEnd = FlatInProfileSavedEnd()
    private val inProfileSavedEndProblemProblem = FlatInProfileProblem()
    private val inProfileSavedWhat = FlatInProfileWhat()
    private val inProfileWhatKnowsScope = FlatInProfileScope()

    fun inProfilePage(from: FlatInProfilePage): PageOfProfile = PageOfProfile(
        lines = from.lines(inProfilePageLines)?.let { inProfileLines(it) },
        locked = if (from.hasLocked()) inProfileLocked(from.locked()) else null,
        saving = if (from.hasSaving()) SaveIdOfProfile(from.saving()) else null,
        saved = from.saved(inProfilePageSaved)?.let { inProfileSaved(it) },
        notRead = list(from.notReadLength()) { ComputerKey(from.notRead(it)) },
    )

    fun inProfileLines(from: FlatInProfileLines): LinesOfProfile = LinesOfProfile(
        name = inProfileLineOfText(from.name(inProfileLinesName)),
        called = inProfileLineOfText(from.called(inProfileLinesCalled)),
        pronouns = inProfileLineOfText(from.pronouns(inProfileLinesPronouns)),
        technical = inProfileLineOfTechnical(from.technical(inProfileLinesTechnical)),
        replyLength = inProfileLineOfReplyLength(from.replyLength(inProfileLinesReplyLength)),
        timeZone = inProfileLineOfText(from.timeZone(inProfileLinesTimeZone)),
        knownIn = from.knownIn(),
    )

    fun inProfileLineOfText(from: FlatInProfileLineOfText): LineOfTextOfProfile = LineOfTextOfProfile(
        value = inProfileValueOfText(from.value(inProfileLineOfTextValue)),
        isSaving = from.isSaving(),
    )

    fun inProfileValueOfText(from: FlatInProfileValueOfText): ValueOfTextOfProfile = when (val variant = from.variant()) {
        FlatInProfileValueOfTextVariant.NotSet -> ValueOfTextOfProfile.NotSet
        FlatInProfileValueOfTextVariant.Is -> ValueOfTextOfProfile.Is(value = from.value())
        FlatInProfileValueOfTextVariant.NotKnown -> ValueOfTextOfProfile.NotKnown
        else -> throw BadBytes("ValueOfTextOfProfile $variant")
    }

    fun inProfileTechnical(number: Int): TechnicalOfProfile = TechnicalOfProfile.entries[number]

    fun inProfileLineOfTechnical(from: FlatInProfileLineOfTechnical): LineOfTechnicalOfProfile = LineOfTechnicalOfProfile(
        value = inProfileValueOfTechnical(from.value(inProfileLineOfTechnicalValue)),
        isSaving = from.isSaving(),
    )

    fun inProfileValueOfTechnical(from: FlatInProfileValueOfTechnical): ValueOfTechnicalOfProfile = when (val variant = from.variant()) {
        FlatInProfileValueOfTechnicalVariant.NotSet -> ValueOfTechnicalOfProfile.NotSet
        FlatInProfileValueOfTechnicalVariant.Is -> ValueOfTechnicalOfProfile.Is(value = inProfileTechnical(from.value()))
        FlatInProfileValueOfTechnicalVariant.NotKnown -> ValueOfTechnicalOfProfile.NotKnown
        else -> throw BadBytes("ValueOfTechnicalOfProfile $variant")
    }

    fun inProfileReplyLength(number: Int): ReplyLengthOfProfile = ReplyLengthOfProfile.entries[number]

    fun inProfileLineOfReplyLength(from: FlatInProfileLineOfReplyLength): LineOfReplyLengthOfProfile = LineOfReplyLengthOfProfile(
        value = inProfileValueOfReplyLength(from.value(inProfileLineOfReplyLengthValue)),
        isSaving = from.isSaving(),
    )

    fun inProfileValueOfReplyLength(from: FlatInProfileValueOfReplyLength): ValueOfReplyLengthOfProfile = when (val variant = from.variant()) {
        FlatInProfileValueOfReplyLengthVariant.NotSet -> ValueOfReplyLengthOfProfile.NotSet
        FlatInProfileValueOfReplyLengthVariant.Is -> ValueOfReplyLengthOfProfile.Is(value = inProfileReplyLength(from.value()))
        FlatInProfileValueOfReplyLengthVariant.NotKnown -> ValueOfReplyLengthOfProfile.NotKnown
        else -> throw BadBytes("ValueOfReplyLengthOfProfile $variant")
    }

    fun inProfileLocked(number: Int): LockedOfProfile = LockedOfProfile.entries[number]

    fun inProfileSaved(from: FlatInProfileSaved): SavedOfProfile = SavedOfProfile(
        id = SaveIdOfProfile(from.id()),
        what = inProfileWhat(from.what(inProfileSavedWhat)),
        end = inProfileSavedEnd(from.end(inProfileSavedEnd)),
    )

    fun inProfileWhat(from: FlatInProfileWhat): WhatOfProfile = when (val variant = from.variant()) {
        FlatInProfileWhatVariant.Name -> WhatOfProfile.Name
        FlatInProfileWhatVariant.Called -> WhatOfProfile.Called
        FlatInProfileWhatVariant.Pronouns -> WhatOfProfile.Pronouns
        FlatInProfileWhatVariant.Technical -> WhatOfProfile.Technical
        FlatInProfileWhatVariant.ReplyLength -> WhatOfProfile.ReplyLength
        FlatInProfileWhatVariant.TimeZone -> WhatOfProfile.TimeZone
        FlatInProfileWhatVariant.Knows -> WhatOfProfile.Knows(scope = inProfileScope(from.scope(inProfileWhatKnowsScope)))
        else -> throw BadBytes("WhatOfProfile $variant")
    }

    fun inProfileScope(from: FlatInProfileScope): ScopeOfProfile = ScopeOfProfile(
        kind = inProfileScopeKind(from.kind()),
        id = from.id(),
    )

    fun inProfileScopeKind(number: Int): ScopeKindOfProfile = ScopeKindOfProfile.entries[number]

    fun inProfileSavedEnd(from: FlatInProfileSavedEnd): SavedEndOfProfile = when (val variant = from.variant()) {
        FlatInProfileSavedEndVariant.Done -> SavedEndOfProfile.Done
        FlatInProfileSavedEndVariant.Problem -> SavedEndOfProfile.Problem(
            problem = inProfileProblem(from.problem(inProfileSavedEndProblemProblem)),
        )
        FlatInProfileSavedEndVariant.UnknownTimeZone -> SavedEndOfProfile.UnknownTimeZone
        FlatInProfileSavedEndVariant.PlaceGone -> SavedEndOfProfile.PlaceGone
        FlatInProfileSavedEndVariant.NotSaved -> SavedEndOfProfile.NotSaved
        FlatInProfileSavedEndVariant.NotConfirmed -> SavedEndOfProfile.NotConfirmed
        else -> throw BadBytes("SavedEndOfProfile $variant")
    }

    fun inProfileProblem(from: FlatInProfileProblem): ProblemOfProfile = when (val variant = from.variant()) {
        FlatInProfileProblemVariant.TooLong -> ProblemOfProfile.TooLong(most = from.most())
        FlatInProfileProblemVariant.NotOneLine -> ProblemOfProfile.NotOneLine
        else -> throw BadBytes("ProblemOfProfile $variant")
    }

    fun inProfileKnown(from: FlatInProfileKnown): KnownOfProfile = KnownOfProfile(
        places = list(from.placesLength()) { inProfilePlace(from.places(inProfileKnownPlaces, it)) },
        isReading = from.isReading(),
        notRead = list(from.notReadLength()) { ComputerKey(from.notRead(it)) },
        away = list(from.awayLength()) { ComputerKey(from.away(it)) },
    )

    fun inProfilePlace(from: FlatInProfilePlace): PlaceOfProfile = PlaceOfProfile(
        scope = inProfileScope(from.scope(inProfilePlaceScope)),
        name = from.name(),
        text = inProfileLineOfText(from.text(inProfilePlaceText)),
        locked = if (from.hasLocked()) inProfileLocked(from.locked()) else null,
    )
}
