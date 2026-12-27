// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.artifacts.About as AboutOfArtifacts
import io.cortexkit.alfonso.bridge.artifacts.Kind as KindOfArtifacts
import io.cortexkit.alfonso.bridge.artifacts.Opens as OpensOfArtifacts
import io.cortexkit.alfonso.bridge.artifacts.Page as PageOfArtifacts
import io.cortexkit.alfonso.bridge.artifacts.Phase as PhaseOfArtifacts
import io.cortexkit.alfonso.bridge.artifacts.Row as RowOfArtifacts
import io.cortexkit.alfonso.bridge.artifacts.ShortType as ShortTypeOfArtifacts
import io.cortexkit.alfonso.bridge.artifacts.WithoutNotes as WithoutNotesOfArtifacts
import io.cortexkit.alfonso.bridge.flat.InArtifactsAbout as FlatInArtifactsAbout
import io.cortexkit.alfonso.bridge.flat.InArtifactsAboutVariant as FlatInArtifactsAboutVariant
import io.cortexkit.alfonso.bridge.flat.InArtifactsOpens as FlatInArtifactsOpens
import io.cortexkit.alfonso.bridge.flat.InArtifactsOpensVariant as FlatInArtifactsOpensVariant
import io.cortexkit.alfonso.bridge.flat.InArtifactsPage as FlatInArtifactsPage
import io.cortexkit.alfonso.bridge.flat.InArtifactsRow as FlatInArtifactsRow
import io.cortexkit.alfonso.bridge.flat.InArtifactsShortType as FlatInArtifactsShortType
import io.cortexkit.alfonso.bridge.flat.InArtifactsShortTypeVariant as FlatInArtifactsShortTypeVariant
import io.cortexkit.alfonso.bridge.flat.InDocumentsOpening as FlatInDocumentsOpening
import io.cortexkit.alfonso.bridge.flat.InNotesDocument as FlatInNotesDocument
import io.cortexkit.alfonso.bridge.flat.InWordsMisled as FlatInWordsMisled
import io.cortexkit.alfonso.bridge.notes.ReviewId as ReviewIdOfNotes

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ArtifactsReader(private val all: DownReader) {
    private val inArtifactsAboutFileShortIt = FlatInArtifactsShortType()
    private val inArtifactsOpensArtifactOpening = FlatInDocumentsOpening()
    private val inArtifactsOpensReviewDocument = FlatInNotesDocument()
    private val inArtifactsOpensWebMisled = FlatInWordsMisled()
    private val inArtifactsOpensWebPageOpening = FlatInDocumentsOpening()
    private val inArtifactsPageNewReplies = FlatInArtifactsRow()
    private val inArtifactsPageRecent = FlatInArtifactsRow()
    private val inArtifactsRowAbout = FlatInArtifactsAbout()
    private val inArtifactsRowOpens = FlatInArtifactsOpens()

    fun inArtifactsPage(from: FlatInArtifactsPage, last: PageOfArtifacts? = null): PageOfArtifacts = PageOfArtifacts(
        isThere = from.isThere(),
        phase = inArtifactsPhase(from.phase()),
        newReplies = if (from.newRepliesSame()) before(last).newReplies else list(from.newRepliesLength()) { inArtifactsRow(from.newReplies(inArtifactsPageNewReplies, it)) },
        recent = if (from.recentSame()) before(last).recent else list(from.recentLength()) { inArtifactsRow(from.recent(inArtifactsPageRecent, it)) },
        count = from.count(),
        hasMore = from.hasMore(),
        isLoadingOlder = from.isLoadingOlder(),
        hasFailed = from.hasFailed(),
    )

    fun inArtifactsPhase(number: Int): PhaseOfArtifacts = PhaseOfArtifacts.entries[number]

    fun inArtifactsRow(from: FlatInArtifactsRow): RowOfArtifacts = RowOfArtifacts(
        key = from.key(),
        title = from.title(),
        kind = inArtifactsKind(from.kind()),
        about = inArtifactsAbout(from.about(inArtifactsRowAbout)),
        at = if (from.hasAt()) from.at() else null,
        opens = inArtifactsOpens(from.opens(inArtifactsRowOpens)),
        withoutNotes = if (from.hasWithoutNotes()) inArtifactsWithoutNotes(from.withoutNotes()) else null,
    )

    fun inArtifactsKind(number: Int): KindOfArtifacts = KindOfArtifacts.entries[number]

    fun inArtifactsAbout(from: FlatInArtifactsAbout): AboutOfArtifacts = when (val variant = from.variant()) {
        FlatInArtifactsAboutVariant.Notes -> AboutOfArtifacts.Notes(open = from.open(), all = from.all())
        FlatInArtifactsAboutVariant.File -> AboutOfArtifacts.File(
            short = inArtifactsShortType(from.shortIt(inArtifactsAboutFileShortIt)),
            bytes = if (from.hasBytes()) from.bytes() else null,
        )
        FlatInArtifactsAboutVariant.Link -> AboutOfArtifacts.Link(host = from.host())
        else -> throw BadBytes("AboutOfArtifacts $variant")
    }

    fun inArtifactsShortType(from: FlatInArtifactsShortType): ShortTypeOfArtifacts = when (val variant = from.variant()) {
        FlatInArtifactsShortTypeVariant.Markdown -> ShortTypeOfArtifacts.Markdown
        FlatInArtifactsShortTypeVariant.Text -> ShortTypeOfArtifacts.Text
        FlatInArtifactsShortTypeVariant.Image -> ShortTypeOfArtifacts.Image
        FlatInArtifactsShortTypeVariant.Video -> ShortTypeOfArtifacts.Video
        FlatInArtifactsShortTypeVariant.Diff -> ShortTypeOfArtifacts.Diff
        FlatInArtifactsShortTypeVariant.File -> ShortTypeOfArtifacts.File
        FlatInArtifactsShortTypeVariant.Named -> ShortTypeOfArtifacts.Named(word = from.word())
        else -> throw BadBytes("ShortTypeOfArtifacts $variant")
    }

    fun inArtifactsOpens(from: FlatInArtifactsOpens): OpensOfArtifacts = when (val variant = from.variant()) {
        FlatInArtifactsOpensVariant.Review -> OpensOfArtifacts.Review(
            review = ReviewIdOfNotes(from.review()),
            computer = ComputerKey(from.computer()),
            document = all.notes.inNotesDocument(from.document(inArtifactsOpensReviewDocument)),
        )
        FlatInArtifactsOpensVariant.Artifact -> OpensOfArtifacts.Artifact(
            opening = all.documents.inDocumentsOpening(from.opening(inArtifactsOpensArtifactOpening)),
        )
        FlatInArtifactsOpensVariant.WebPage -> OpensOfArtifacts.WebPage(
            opening = all.documents.inDocumentsOpening(from.opening(inArtifactsOpensWebPageOpening)),
        )
        FlatInArtifactsOpensVariant.Web -> OpensOfArtifacts.Web(
            address = from.address(),
            misled = from.misled(inArtifactsOpensWebMisled)?.let { all.words.inWordsMisled(it) },
        )
        FlatInArtifactsOpensVariant.Nothing -> OpensOfArtifacts.Nothing
        else -> throw BadBytes("OpensOfArtifacts $variant")
    }

    fun inArtifactsWithoutNotes(number: Int): WithoutNotesOfArtifacts = WithoutNotesOfArtifacts.entries[number]
}
