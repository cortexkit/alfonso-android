// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.artifacts.About as AboutOfArtifacts
import io.cortexkit.alfonso.bridge.artifacts.Opens as OpensOfArtifacts
import io.cortexkit.alfonso.bridge.artifacts.Page as PageOfArtifacts
import io.cortexkit.alfonso.bridge.artifacts.Row as RowOfArtifacts
import io.cortexkit.alfonso.bridge.artifacts.ShortType as ShortTypeOfArtifacts
import io.cortexkit.alfonso.bridge.flat.InArtifactsAbout as FlatInArtifactsAbout
import io.cortexkit.alfonso.bridge.flat.InArtifactsAboutVariant as FlatInArtifactsAboutVariant
import io.cortexkit.alfonso.bridge.flat.InArtifactsOpens as FlatInArtifactsOpens
import io.cortexkit.alfonso.bridge.flat.InArtifactsOpensVariant as FlatInArtifactsOpensVariant
import io.cortexkit.alfonso.bridge.flat.InArtifactsPage as FlatInArtifactsPage
import io.cortexkit.alfonso.bridge.flat.InArtifactsRow as FlatInArtifactsRow
import io.cortexkit.alfonso.bridge.flat.InArtifactsShortType as FlatInArtifactsShortType
import io.cortexkit.alfonso.bridge.flat.InArtifactsShortTypeVariant as FlatInArtifactsShortTypeVariant

/** Each function puts one value into the buffer and returns its place there. */
internal class ArtifactsDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inArtifactsPage(from: PageOfArtifacts): Int {
        val newReplies = places(from.newReplies) { inArtifactsRow(it) }
        val recent = places(from.recent) { inArtifactsRow(it) }
        FlatInArtifactsPage.startInArtifactsPage(to)
        FlatInArtifactsPage.addIsThere(to, from.isThere)
        FlatInArtifactsPage.addPhase(to, from.phase.ordinal)
        FlatInArtifactsPage.addNewReplies(to, newReplies)
        FlatInArtifactsPage.addRecent(to, recent)
        FlatInArtifactsPage.addCount(to, from.count)
        FlatInArtifactsPage.addHasMore(to, from.hasMore)
        FlatInArtifactsPage.addIsLoadingOlder(to, from.isLoadingOlder)
        FlatInArtifactsPage.addHasFailed(to, from.hasFailed)
        return FlatInArtifactsPage.endInArtifactsPage(to)
    }

    fun inArtifactsRow(from: RowOfArtifacts): Int {
        val key = text(from.key)
        val title = text(from.title)
        val about = inArtifactsAbout(from.about)
        val opens = inArtifactsOpens(from.opens)
        FlatInArtifactsRow.startInArtifactsRow(to)
        FlatInArtifactsRow.addKey(to, key)
        FlatInArtifactsRow.addTitle(to, title)
        FlatInArtifactsRow.addKind(to, from.kind.ordinal)
        FlatInArtifactsRow.addAbout(to, about)
        from.at?.let { present { FlatInArtifactsRow.addAt(to, it) } }
        FlatInArtifactsRow.addOpens(to, opens)
        from.withoutNotes?.let { present { FlatInArtifactsRow.addWithoutNotes(to, it.ordinal) } }
        return FlatInArtifactsRow.endInArtifactsRow(to)
    }

    fun inArtifactsAbout(from: AboutOfArtifacts): Int = when (from) {
        is AboutOfArtifacts.Notes -> {
            FlatInArtifactsAbout.startInArtifactsAbout(to)
            FlatInArtifactsAbout.addVariant(to, FlatInArtifactsAboutVariant.Notes)
            FlatInArtifactsAbout.addOpen(to, from.open)
            FlatInArtifactsAbout.addAll(to, from.all)
            FlatInArtifactsAbout.endInArtifactsAbout(to)
        }
        is AboutOfArtifacts.File -> {
            val shortIt = inArtifactsShortType(from.short)
            FlatInArtifactsAbout.startInArtifactsAbout(to)
            FlatInArtifactsAbout.addVariant(to, FlatInArtifactsAboutVariant.File)
            FlatInArtifactsAbout.addShortIt(to, shortIt)
            from.bytes?.let { present { FlatInArtifactsAbout.addBytes(to, it) } }
            FlatInArtifactsAbout.endInArtifactsAbout(to)
        }
        is AboutOfArtifacts.Link -> {
            val host = from.host?.let { text(it) } ?: 0
            FlatInArtifactsAbout.startInArtifactsAbout(to)
            FlatInArtifactsAbout.addVariant(to, FlatInArtifactsAboutVariant.Link)
            FlatInArtifactsAbout.addHost(to, host)
            FlatInArtifactsAbout.endInArtifactsAbout(to)
        }
    }

    fun inArtifactsShortType(from: ShortTypeOfArtifacts): Int = when (from) {
        ShortTypeOfArtifacts.Markdown -> {
            FlatInArtifactsShortType.startInArtifactsShortType(to)
            FlatInArtifactsShortType.addVariant(to, FlatInArtifactsShortTypeVariant.Markdown)
            FlatInArtifactsShortType.endInArtifactsShortType(to)
        }
        ShortTypeOfArtifacts.Text -> {
            FlatInArtifactsShortType.startInArtifactsShortType(to)
            FlatInArtifactsShortType.addVariant(to, FlatInArtifactsShortTypeVariant.Text)
            FlatInArtifactsShortType.endInArtifactsShortType(to)
        }
        ShortTypeOfArtifacts.Image -> {
            FlatInArtifactsShortType.startInArtifactsShortType(to)
            FlatInArtifactsShortType.addVariant(to, FlatInArtifactsShortTypeVariant.Image)
            FlatInArtifactsShortType.endInArtifactsShortType(to)
        }
        ShortTypeOfArtifacts.Video -> {
            FlatInArtifactsShortType.startInArtifactsShortType(to)
            FlatInArtifactsShortType.addVariant(to, FlatInArtifactsShortTypeVariant.Video)
            FlatInArtifactsShortType.endInArtifactsShortType(to)
        }
        ShortTypeOfArtifacts.Diff -> {
            FlatInArtifactsShortType.startInArtifactsShortType(to)
            FlatInArtifactsShortType.addVariant(to, FlatInArtifactsShortTypeVariant.Diff)
            FlatInArtifactsShortType.endInArtifactsShortType(to)
        }
        ShortTypeOfArtifacts.File -> {
            FlatInArtifactsShortType.startInArtifactsShortType(to)
            FlatInArtifactsShortType.addVariant(to, FlatInArtifactsShortTypeVariant.File)
            FlatInArtifactsShortType.endInArtifactsShortType(to)
        }
        is ShortTypeOfArtifacts.Named -> {
            val word = text(from.word)
            FlatInArtifactsShortType.startInArtifactsShortType(to)
            FlatInArtifactsShortType.addVariant(to, FlatInArtifactsShortTypeVariant.Named)
            FlatInArtifactsShortType.addWord(to, word)
            FlatInArtifactsShortType.endInArtifactsShortType(to)
        }
    }

    fun inArtifactsOpens(from: OpensOfArtifacts): Int = when (from) {
        is OpensOfArtifacts.Review -> {
            val review = text(from.review.text)
            val computer = text(from.computer.text)
            val document = all.notes.inNotesDocument(from.document)
            FlatInArtifactsOpens.startInArtifactsOpens(to)
            FlatInArtifactsOpens.addVariant(to, FlatInArtifactsOpensVariant.Review)
            FlatInArtifactsOpens.addReview(to, review)
            FlatInArtifactsOpens.addComputer(to, computer)
            FlatInArtifactsOpens.addDocument(to, document)
            FlatInArtifactsOpens.endInArtifactsOpens(to)
        }
        is OpensOfArtifacts.Artifact -> {
            val opening = all.documents.inDocumentsOpening(from.opening)
            FlatInArtifactsOpens.startInArtifactsOpens(to)
            FlatInArtifactsOpens.addVariant(to, FlatInArtifactsOpensVariant.Artifact)
            FlatInArtifactsOpens.addOpening(to, opening)
            FlatInArtifactsOpens.endInArtifactsOpens(to)
        }
        is OpensOfArtifacts.WebPage -> {
            val opening = all.documents.inDocumentsOpening(from.opening)
            FlatInArtifactsOpens.startInArtifactsOpens(to)
            FlatInArtifactsOpens.addVariant(to, FlatInArtifactsOpensVariant.WebPage)
            FlatInArtifactsOpens.addOpening(to, opening)
            FlatInArtifactsOpens.endInArtifactsOpens(to)
        }
        is OpensOfArtifacts.Web -> {
            val address = text(from.address)
            val misled = from.misled?.let { all.words.inWordsMisled(it) } ?: 0
            FlatInArtifactsOpens.startInArtifactsOpens(to)
            FlatInArtifactsOpens.addVariant(to, FlatInArtifactsOpensVariant.Web)
            FlatInArtifactsOpens.addAddress(to, address)
            FlatInArtifactsOpens.addMisled(to, misled)
            FlatInArtifactsOpens.endInArtifactsOpens(to)
        }
        OpensOfArtifacts.Nothing -> {
            FlatInArtifactsOpens.startInArtifactsOpens(to)
            FlatInArtifactsOpens.addVariant(to, FlatInArtifactsOpensVariant.Nothing)
            FlatInArtifactsOpens.endInArtifactsOpens(to)
        }
    }
}
