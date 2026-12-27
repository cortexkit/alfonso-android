// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.documents.Chat as ChatOfDocuments
import io.cortexkit.alfonso.bridge.documents.Opening as OpeningOfDocuments
import io.cortexkit.alfonso.bridge.documents.Opens as OpensOfDocuments
import io.cortexkit.alfonso.bridge.documents.Piece as PieceOfDocuments
import io.cortexkit.alfonso.bridge.documents.Source as SourceOfDocuments
import io.cortexkit.alfonso.bridge.documents.Spot as SpotOfDocuments
import io.cortexkit.alfonso.bridge.documents.Within as WithinOfDocuments
import io.cortexkit.alfonso.bridge.flat.InDocumentsChat as FlatInDocumentsChat
import io.cortexkit.alfonso.bridge.flat.InDocumentsOpening as FlatInDocumentsOpening
import io.cortexkit.alfonso.bridge.flat.InDocumentsOpens as FlatInDocumentsOpens
import io.cortexkit.alfonso.bridge.flat.InDocumentsOpensVariant as FlatInDocumentsOpensVariant
import io.cortexkit.alfonso.bridge.flat.InDocumentsPiece as FlatInDocumentsPiece
import io.cortexkit.alfonso.bridge.flat.InDocumentsSource as FlatInDocumentsSource
import io.cortexkit.alfonso.bridge.flat.InDocumentsSourceVariant as FlatInDocumentsSourceVariant
import io.cortexkit.alfonso.bridge.flat.InDocumentsSpot as FlatInDocumentsSpot
import io.cortexkit.alfonso.bridge.flat.InDocumentsWithin as FlatInDocumentsWithin
import io.cortexkit.alfonso.bridge.flat.InDocumentsWithinVariant as FlatInDocumentsWithinVariant

/** Each function puts one value into the buffer and returns its place there. */
internal class DocumentsWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inDocumentsChat(from: ChatOfDocuments): Int {
        val computer = text(from.computer.text)
        val harness = text(from.harness)
        val session = text(from.session)
        FlatInDocumentsChat.startInDocumentsChat(to)
        FlatInDocumentsChat.addComputer(to, computer)
        FlatInDocumentsChat.addHarness(to, harness)
        FlatInDocumentsChat.addSession(to, session)
        return FlatInDocumentsChat.endInDocumentsChat(to)
    }

    fun inDocumentsOpens(from: OpensOfDocuments): Int = when (from) {
        OpensOfDocuments.Not -> {
            FlatInDocumentsOpens.startInDocumentsOpens(to)
            FlatInDocumentsOpens.addVariant(to, FlatInDocumentsOpensVariant.Not)
            FlatInDocumentsOpens.endInDocumentsOpens(to)
        }
        is OpensOfDocuments.Web -> {
            val address = text(from.address)
            val misled = from.misled?.let { all.words.inWordsMisled(it) } ?: 0
            FlatInDocumentsOpens.startInDocumentsOpens(to)
            FlatInDocumentsOpens.addVariant(to, FlatInDocumentsOpensVariant.Web)
            FlatInDocumentsOpens.addAddress(to, address)
            FlatInDocumentsOpens.addMisled(to, misled)
            FlatInDocumentsOpens.endInDocumentsOpens(to)
        }
        is OpensOfDocuments.Question -> {
            val question = text(from.question)
            FlatInDocumentsOpens.startInDocumentsOpens(to)
            FlatInDocumentsOpens.addVariant(to, FlatInDocumentsOpensVariant.Question)
            FlatInDocumentsOpens.addQuestion(to, question)
            FlatInDocumentsOpens.endInDocumentsOpens(to)
        }
        is OpensOfDocuments.Document -> {
            val source = inDocumentsSource(from.source)
            val name = from.name?.let { text(it) } ?: 0
            FlatInDocumentsOpens.startInDocumentsOpens(to)
            FlatInDocumentsOpens.addVariant(to, FlatInDocumentsOpensVariant.Document)
            FlatInDocumentsOpens.addSource(to, source)
            from.line?.let { present { FlatInDocumentsOpens.addLine(to, it) } }
            from.size?.let { present { FlatInDocumentsOpens.addSize(to, it) } }
            FlatInDocumentsOpens.addName(to, name)
            FlatInDocumentsOpens.endInDocumentsOpens(to)
        }
    }

    fun inDocumentsSource(from: SourceOfDocuments): Int = when (from) {
        is SourceOfDocuments.File -> {
            val computer = text(from.computer.text)
            val path = text(from.path)
            FlatInDocumentsSource.startInDocumentsSource(to)
            FlatInDocumentsSource.addVariant(to, FlatInDocumentsSourceVariant.File)
            FlatInDocumentsSource.addComputer(to, computer)
            FlatInDocumentsSource.addPath(to, path)
            FlatInDocumentsSource.endInDocumentsSource(to)
        }
        is SourceOfDocuments.Artifact -> {
            val computer = text(from.computer.text)
            val id = text(from.id)
            FlatInDocumentsSource.startInDocumentsSource(to)
            FlatInDocumentsSource.addVariant(to, FlatInDocumentsSourceVariant.Artifact)
            FlatInDocumentsSource.addComputer(to, computer)
            FlatInDocumentsSource.addId(to, id)
            FlatInDocumentsSource.endInDocumentsSource(to)
        }
        is SourceOfDocuments.Attachment -> {
            val computer = text(from.computer.text)
            val question = text(from.question)
            FlatInDocumentsSource.startInDocumentsSource(to)
            FlatInDocumentsSource.addVariant(to, FlatInDocumentsSourceVariant.Attachment)
            FlatInDocumentsSource.addComputer(to, computer)
            FlatInDocumentsSource.addQuestion(to, question)
            FlatInDocumentsSource.addIndex(to, from.index)
            FlatInDocumentsSource.endInDocumentsSource(to)
        }
        is SourceOfDocuments.Media -> {
            val chat = inDocumentsChat(from.chat)
            val sha256 = text(from.sha256)
            FlatInDocumentsSource.startInDocumentsSource(to)
            FlatInDocumentsSource.addVariant(to, FlatInDocumentsSourceVariant.Media)
            FlatInDocumentsSource.addChat(to, chat)
            FlatInDocumentsSource.addSha256(to, sha256)
            FlatInDocumentsSource.endInDocumentsSource(to)
        }
    }

    fun inDocumentsPiece(from: PieceOfDocuments): Int {
        FlatInDocumentsPiece.startInDocumentsPiece(to)
        FlatInDocumentsPiece.addBlock(to, from.block)
        FlatInDocumentsPiece.addText(to, from.text)
        return FlatInDocumentsPiece.endInDocumentsPiece(to)
    }

    fun inDocumentsOpening(from: OpeningOfDocuments): Int {
        val source = inDocumentsSource(from.source)
        val name = from.name?.let { text(it) } ?: 0
        val mime = from.mime?.let { text(it) } ?: 0
        val within = inDocumentsWithin(from.within)
        FlatInDocumentsOpening.startInDocumentsOpening(to)
        FlatInDocumentsOpening.addSource(to, source)
        FlatInDocumentsOpening.addName(to, name)
        FlatInDocumentsOpening.addMime(to, mime)
        from.line?.let { present { FlatInDocumentsOpening.addLine(to, it) } }
        FlatInDocumentsOpening.addWithin(to, within)
        from.artifactIsPage?.let { present { FlatInDocumentsOpening.addArtifactIsPage(to, it) } }
        return FlatInDocumentsOpening.endInDocumentsOpening(to)
    }

    fun inDocumentsWithin(from: WithinOfDocuments): Int = when (from) {
        is WithinOfDocuments.Chat -> {
            val chat = inDocumentsChat(from.chat)
            FlatInDocumentsWithin.startInDocumentsWithin(to)
            FlatInDocumentsWithin.addVariant(to, FlatInDocumentsWithinVariant.Chat)
            FlatInDocumentsWithin.addChat(to, chat)
            FlatInDocumentsWithin.endInDocumentsWithin(to)
        }
        is WithinOfDocuments.Question -> {
            val question = text(from.question)
            FlatInDocumentsWithin.startInDocumentsWithin(to)
            FlatInDocumentsWithin.addVariant(to, FlatInDocumentsWithinVariant.Question)
            FlatInDocumentsWithin.addQuestion(to, question)
            FlatInDocumentsWithin.endInDocumentsWithin(to)
        }
        WithinOfDocuments.Elsewhere -> {
            FlatInDocumentsWithin.startInDocumentsWithin(to)
            FlatInDocumentsWithin.addVariant(to, FlatInDocumentsWithinVariant.Elsewhere)
            FlatInDocumentsWithin.endInDocumentsWithin(to)
        }
    }

    fun inDocumentsSpot(from: SpotOfDocuments): Int {
        val piece = inDocumentsPiece(from.piece)
        FlatInDocumentsSpot.startInDocumentsSpot(to)
        FlatInDocumentsSpot.addPiece(to, piece)
        FlatInDocumentsSpot.addLetter(to, from.letter)
        return FlatInDocumentsSpot.endInDocumentsSpot(to)
    }
}
