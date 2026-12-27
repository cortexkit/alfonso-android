// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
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
import io.cortexkit.alfonso.bridge.flat.InWordsMisled as FlatInWordsMisled

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class DocumentsUpReader(private val all: UpReader) {
    private val inDocumentsOpeningSource = FlatInDocumentsSource()
    private val inDocumentsOpeningWithin = FlatInDocumentsWithin()
    private val inDocumentsOpensDocumentSource = FlatInDocumentsSource()
    private val inDocumentsOpensWebMisled = FlatInWordsMisled()
    private val inDocumentsSourceMediaChat = FlatInDocumentsChat()
    private val inDocumentsSpotPiece = FlatInDocumentsPiece()
    private val inDocumentsWithinChatChat = FlatInDocumentsChat()

    fun inDocumentsChat(from: FlatInDocumentsChat): ChatOfDocuments = ChatOfDocuments(
        computer = ComputerKey(from.computer()),
        harness = from.harness(),
        session = from.session(),
    )

    fun inDocumentsOpens(from: FlatInDocumentsOpens): OpensOfDocuments = when (val variant = from.variant()) {
        FlatInDocumentsOpensVariant.Not -> OpensOfDocuments.Not
        FlatInDocumentsOpensVariant.Web -> OpensOfDocuments.Web(
            address = from.address(),
            misled = from.misled(inDocumentsOpensWebMisled)?.let { all.words.inWordsMisled(it) },
        )
        FlatInDocumentsOpensVariant.Question -> OpensOfDocuments.Question(question = from.question())
        FlatInDocumentsOpensVariant.Document -> OpensOfDocuments.Document(
            source = inDocumentsSource(from.source(inDocumentsOpensDocumentSource)),
            line = if (from.hasLine()) from.line() else null,
            size = if (from.hasSize()) from.size() else null,
            name = from.name(),
        )
        else -> throw BadBytes("OpensOfDocuments $variant")
    }

    fun inDocumentsSource(from: FlatInDocumentsSource): SourceOfDocuments = when (val variant = from.variant()) {
        FlatInDocumentsSourceVariant.File -> SourceOfDocuments.File(computer = ComputerKey(from.computer()), path = from.path())
        FlatInDocumentsSourceVariant.Artifact -> SourceOfDocuments.Artifact(computer = ComputerKey(from.computer()), id = from.id())
        FlatInDocumentsSourceVariant.Attachment -> SourceOfDocuments.Attachment(
            computer = ComputerKey(from.computer()),
            question = from.question(),
            index = from.index(),
        )
        FlatInDocumentsSourceVariant.Media -> SourceOfDocuments.Media(
            chat = inDocumentsChat(from.chat(inDocumentsSourceMediaChat)),
            sha256 = from.sha256(),
        )
        else -> throw BadBytes("SourceOfDocuments $variant")
    }

    fun inDocumentsPiece(from: FlatInDocumentsPiece): PieceOfDocuments = PieceOfDocuments(
        block = from.block(),
        text = from.text(),
    )

    fun inDocumentsOpening(from: FlatInDocumentsOpening): OpeningOfDocuments = OpeningOfDocuments(
        source = inDocumentsSource(from.source(inDocumentsOpeningSource)),
        name = from.name(),
        mime = from.mime(),
        line = if (from.hasLine()) from.line() else null,
        within = inDocumentsWithin(from.within(inDocumentsOpeningWithin)),
        artifactIsPage = if (from.hasArtifactIsPage()) from.artifactIsPage() else null,
    )

    fun inDocumentsWithin(from: FlatInDocumentsWithin): WithinOfDocuments = when (val variant = from.variant()) {
        FlatInDocumentsWithinVariant.Chat -> WithinOfDocuments.Chat(chat = inDocumentsChat(from.chat(inDocumentsWithinChatChat)))
        FlatInDocumentsWithinVariant.Question -> WithinOfDocuments.Question(question = from.question())
        FlatInDocumentsWithinVariant.Elsewhere -> WithinOfDocuments.Elsewhere
        else -> throw BadBytes("WithinOfDocuments $variant")
    }

    fun inDocumentsSpot(from: FlatInDocumentsSpot): SpotOfDocuments = SpotOfDocuments(
        piece = inDocumentsPiece(from.piece(inDocumentsSpotPiece)),
        letter = from.letter(),
    )
}
