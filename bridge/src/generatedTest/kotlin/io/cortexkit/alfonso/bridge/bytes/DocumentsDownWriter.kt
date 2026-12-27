// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.documents.Chat as ChatOfDocuments
import io.cortexkit.alfonso.bridge.documents.Kind as KindOfDocuments
import io.cortexkit.alfonso.bridge.documents.Line as LineOfDocuments
import io.cortexkit.alfonso.bridge.documents.Marked as MarkedOfDocuments
import io.cortexkit.alfonso.bridge.documents.NoPage as NoPageOfDocuments
import io.cortexkit.alfonso.bridge.documents.Opening as OpeningOfDocuments
import io.cortexkit.alfonso.bridge.documents.Opens as OpensOfDocuments
import io.cortexkit.alfonso.bridge.documents.Page as PageOfDocuments
import io.cortexkit.alfonso.bridge.documents.PageFile as PageFileOfDocuments
import io.cortexkit.alfonso.bridge.documents.Picture as PictureOfDocuments
import io.cortexkit.alfonso.bridge.documents.PictureKey as PictureKeyOfDocuments
import io.cortexkit.alfonso.bridge.documents.Piece as PieceOfDocuments
import io.cortexkit.alfonso.bridge.documents.Shape as ShapeOfDocuments
import io.cortexkit.alfonso.bridge.documents.Shows as ShowsOfDocuments
import io.cortexkit.alfonso.bridge.documents.Small as SmallOfDocuments
import io.cortexkit.alfonso.bridge.documents.Source as SourceOfDocuments
import io.cortexkit.alfonso.bridge.documents.State as StateOfDocuments
import io.cortexkit.alfonso.bridge.documents.Stored as StoredOfDocuments
import io.cortexkit.alfonso.bridge.documents.Trouble as TroubleOfDocuments
import io.cortexkit.alfonso.bridge.documents.Video as VideoOfDocuments
import io.cortexkit.alfonso.bridge.documents.Web as WebOfDocuments
import io.cortexkit.alfonso.bridge.documents.WebPage as WebPageOfDocuments
import io.cortexkit.alfonso.bridge.documents.WebState as WebStateOfDocuments
import io.cortexkit.alfonso.bridge.documents.Window as WindowOfDocuments
import io.cortexkit.alfonso.bridge.documents.Within as WithinOfDocuments
import io.cortexkit.alfonso.bridge.flat.InDocumentsChat as FlatInDocumentsChat
import io.cortexkit.alfonso.bridge.flat.InDocumentsKind as FlatInDocumentsKind
import io.cortexkit.alfonso.bridge.flat.InDocumentsKindVariant as FlatInDocumentsKindVariant
import io.cortexkit.alfonso.bridge.flat.InDocumentsLine as FlatInDocumentsLine
import io.cortexkit.alfonso.bridge.flat.InDocumentsMarked as FlatInDocumentsMarked
import io.cortexkit.alfonso.bridge.flat.InDocumentsNoPage as FlatInDocumentsNoPage
import io.cortexkit.alfonso.bridge.flat.InDocumentsNoPageVariant as FlatInDocumentsNoPageVariant
import io.cortexkit.alfonso.bridge.flat.InDocumentsOpening as FlatInDocumentsOpening
import io.cortexkit.alfonso.bridge.flat.InDocumentsOpens as FlatInDocumentsOpens
import io.cortexkit.alfonso.bridge.flat.InDocumentsOpensVariant as FlatInDocumentsOpensVariant
import io.cortexkit.alfonso.bridge.flat.InDocumentsPage as FlatInDocumentsPage
import io.cortexkit.alfonso.bridge.flat.InDocumentsPageFile as FlatInDocumentsPageFile
import io.cortexkit.alfonso.bridge.flat.InDocumentsPicture as FlatInDocumentsPicture
import io.cortexkit.alfonso.bridge.flat.InDocumentsPictureKey as FlatInDocumentsPictureKey
import io.cortexkit.alfonso.bridge.flat.InDocumentsPictureKeyVariant as FlatInDocumentsPictureKeyVariant
import io.cortexkit.alfonso.bridge.flat.InDocumentsPiece as FlatInDocumentsPiece
import io.cortexkit.alfonso.bridge.flat.InDocumentsShape as FlatInDocumentsShape
import io.cortexkit.alfonso.bridge.flat.InDocumentsShapeVariant as FlatInDocumentsShapeVariant
import io.cortexkit.alfonso.bridge.flat.InDocumentsShows as FlatInDocumentsShows
import io.cortexkit.alfonso.bridge.flat.InDocumentsShowsVariant as FlatInDocumentsShowsVariant
import io.cortexkit.alfonso.bridge.flat.InDocumentsSmall as FlatInDocumentsSmall
import io.cortexkit.alfonso.bridge.flat.InDocumentsSource as FlatInDocumentsSource
import io.cortexkit.alfonso.bridge.flat.InDocumentsSourceVariant as FlatInDocumentsSourceVariant
import io.cortexkit.alfonso.bridge.flat.InDocumentsState as FlatInDocumentsState
import io.cortexkit.alfonso.bridge.flat.InDocumentsStateVariant as FlatInDocumentsStateVariant
import io.cortexkit.alfonso.bridge.flat.InDocumentsStored as FlatInDocumentsStored
import io.cortexkit.alfonso.bridge.flat.InDocumentsStoredVariant as FlatInDocumentsStoredVariant
import io.cortexkit.alfonso.bridge.flat.InDocumentsTrouble as FlatInDocumentsTrouble
import io.cortexkit.alfonso.bridge.flat.InDocumentsTroubleVariant as FlatInDocumentsTroubleVariant
import io.cortexkit.alfonso.bridge.flat.InDocumentsVideo as FlatInDocumentsVideo
import io.cortexkit.alfonso.bridge.flat.InDocumentsWeb as FlatInDocumentsWeb
import io.cortexkit.alfonso.bridge.flat.InDocumentsWebPage as FlatInDocumentsWebPage
import io.cortexkit.alfonso.bridge.flat.InDocumentsWebState as FlatInDocumentsWebState
import io.cortexkit.alfonso.bridge.flat.InDocumentsWebStateVariant as FlatInDocumentsWebStateVariant
import io.cortexkit.alfonso.bridge.flat.InDocumentsWindow as FlatInDocumentsWindow
import io.cortexkit.alfonso.bridge.flat.InDocumentsWithin as FlatInDocumentsWithin
import io.cortexkit.alfonso.bridge.flat.InDocumentsWithinVariant as FlatInDocumentsWithinVariant
import io.cortexkit.alfonso.bridge.flat.PairOfU32AndU32 as FlatPairOfU32AndU32

/** Each function puts one value into the buffer and returns its place there. */
internal class DocumentsDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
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

    fun inDocumentsMarked(from: MarkedOfDocuments): Int {
        val piece = inDocumentsPiece(from.piece)
        val letters = all.std.span(from.letters)
        FlatInDocumentsMarked.startInDocumentsMarked(to)
        FlatInDocumentsMarked.addPiece(to, piece)
        FlatInDocumentsMarked.addLetters(to, letters)
        return FlatInDocumentsMarked.endInDocumentsMarked(to)
    }

    fun inDocumentsPiece(from: PieceOfDocuments): Int {
        FlatInDocumentsPiece.startInDocumentsPiece(to)
        FlatInDocumentsPiece.addBlock(to, from.block)
        FlatInDocumentsPiece.addText(to, from.text)
        return FlatInDocumentsPiece.endInDocumentsPiece(to)
    }

    fun inDocumentsPage(from: PageOfDocuments): Int {
        val name = from.name?.let { text(it) } ?: 0
        val computer = text(from.computer.text)
        val small = from.small?.let { inDocumentsStored(it) } ?: 0
        val state = inDocumentsState(from.state)
        val web = from.web?.let { inDocumentsWeb(it) } ?: 0
        FlatInDocumentsPage.startInDocumentsPage(to)
        FlatInDocumentsPage.addName(to, name)
        FlatInDocumentsPage.addComputer(to, computer)
        from.size?.let { present { FlatInDocumentsPage.addSize(to, it) } }
        FlatInDocumentsPage.addLoaded(to, from.loaded)
        FlatInDocumentsPage.addSmall(to, small)
        FlatInDocumentsPage.addState(to, state)
        FlatInDocumentsPage.addNewer(to, from.newer)
        FlatInDocumentsPage.addSourceIsGone(to, from.sourceIsGone)
        FlatInDocumentsPage.addWeb(to, web)
        return FlatInDocumentsPage.endInDocumentsPage(to)
    }

    fun inDocumentsStored(from: StoredOfDocuments): Int = when (from) {
        is StoredOfDocuments.Folder -> {
            val name = text(from.name)
            FlatInDocumentsStored.startInDocumentsStored(to)
            FlatInDocumentsStored.addVariant(to, FlatInDocumentsStoredVariant.Folder)
            FlatInDocumentsStored.addName(to, name)
            FlatInDocumentsStored.endInDocumentsStored(to)
        }
        is StoredOfDocuments.Own -> {
            val path = text(from.path)
            FlatInDocumentsStored.startInDocumentsStored(to)
            FlatInDocumentsStored.addVariant(to, FlatInDocumentsStoredVariant.Own)
            FlatInDocumentsStored.addPath(to, path)
            FlatInDocumentsStored.endInDocumentsStored(to)
        }
        StoredOfDocuments.Memory -> {
            FlatInDocumentsStored.startInDocumentsStored(to)
            FlatInDocumentsStored.addVariant(to, FlatInDocumentsStoredVariant.Memory)
            FlatInDocumentsStored.endInDocumentsStored(to)
        }
    }

    fun inDocumentsState(from: StateOfDocuments): Int = when (from) {
        StateOfDocuments.Loading -> {
            FlatInDocumentsState.startInDocumentsState(to)
            FlatInDocumentsState.addVariant(to, FlatInDocumentsStateVariant.Loading)
            FlatInDocumentsState.endInDocumentsState(to)
        }
        is StateOfDocuments.Large -> {
            val kind = inDocumentsKind(from.kind)
            FlatInDocumentsState.startInDocumentsState(to)
            FlatInDocumentsState.addVariant(to, FlatInDocumentsStateVariant.Large)
            FlatInDocumentsState.addKind(to, kind)
            FlatInDocumentsState.addMayBeOpened(to, from.mayBeOpened)
            FlatInDocumentsState.endInDocumentsState(to)
        }
        is StateOfDocuments.Playing -> {
            val file = inDocumentsStored(from.file)
            val there = places(from.there) { all.std.part(it) }
            FlatInDocumentsState.startInDocumentsState(to)
            FlatInDocumentsState.addVariant(to, FlatInDocumentsStateVariant.Playing)
            FlatInDocumentsState.addFile(to, file)
            FlatInDocumentsState.addThere(to, there)
            FlatInDocumentsState.addIsStuck(to, from.isStuck)
            FlatInDocumentsState.endInDocumentsState(to)
        }
        StateOfDocuments.BeingWritten -> {
            FlatInDocumentsState.startInDocumentsState(to)
            FlatInDocumentsState.addVariant(to, FlatInDocumentsStateVariant.BeingWritten)
            FlatInDocumentsState.endInDocumentsState(to)
        }
        is StateOfDocuments.Ready -> {
            val file = inDocumentsStored(from.file)
            val kind = inDocumentsKind(from.kind)
            FlatInDocumentsState.startInDocumentsState(to)
            FlatInDocumentsState.addVariant(to, FlatInDocumentsStateVariant.Ready)
            FlatInDocumentsState.addFile(to, file)
            FlatInDocumentsState.addKind(to, kind)
            from.line?.let { present { FlatInDocumentsState.addLine(to, it) } }
            FlatInDocumentsState.addGrowing(to, from.growing)
            FlatInDocumentsState.endInDocumentsState(to)
        }
        is StateOfDocuments.Leads -> {
            val address = text(from.address)
            val misled = from.misled?.let { all.words.inWordsMisled(it) } ?: 0
            FlatInDocumentsState.startInDocumentsState(to)
            FlatInDocumentsState.addVariant(to, FlatInDocumentsStateVariant.Leads)
            FlatInDocumentsState.addAddress(to, address)
            FlatInDocumentsState.addMisled(to, misled)
            FlatInDocumentsState.endInDocumentsState(to)
        }
        is StateOfDocuments.Failed -> {
            val trouble = inDocumentsTrouble(from.trouble)
            FlatInDocumentsState.startInDocumentsState(to)
            FlatInDocumentsState.addVariant(to, FlatInDocumentsStateVariant.Failed)
            FlatInDocumentsState.addTrouble(to, trouble)
            FlatInDocumentsState.addCanPass(to, from.canPass)
            FlatInDocumentsState.endInDocumentsState(to)
        }
    }

    fun inDocumentsKind(from: KindOfDocuments): Int = when (from) {
        is KindOfDocuments.Picture -> {
            FlatInDocumentsKind.startInDocumentsKind(to)
            FlatInDocumentsKind.addVariant(to, FlatInDocumentsKindVariant.Picture)
            FlatInDocumentsKind.addFormat(to, from.format.ordinal)
            FlatInDocumentsKind.addWidth(to, from.width)
            FlatInDocumentsKind.addHeight(to, from.height)
            FlatInDocumentsKind.endInDocumentsKind(to)
        }
        KindOfDocuments.Markdown -> {
            FlatInDocumentsKind.startInDocumentsKind(to)
            FlatInDocumentsKind.addVariant(to, FlatInDocumentsKindVariant.Markdown)
            FlatInDocumentsKind.endInDocumentsKind(to)
        }
        KindOfDocuments.Text -> {
            FlatInDocumentsKind.startInDocumentsKind(to)
            FlatInDocumentsKind.addVariant(to, FlatInDocumentsKindVariant.Text)
            FlatInDocumentsKind.endInDocumentsKind(to)
        }
        KindOfDocuments.Change -> {
            FlatInDocumentsKind.startInDocumentsKind(to)
            FlatInDocumentsKind.addVariant(to, FlatInDocumentsKindVariant.Change)
            FlatInDocumentsKind.endInDocumentsKind(to)
        }
        KindOfDocuments.Pdf -> {
            FlatInDocumentsKind.startInDocumentsKind(to)
            FlatInDocumentsKind.addVariant(to, FlatInDocumentsKindVariant.Pdf)
            FlatInDocumentsKind.endInDocumentsKind(to)
        }
        KindOfDocuments.Video -> {
            FlatInDocumentsKind.startInDocumentsKind(to)
            FlatInDocumentsKind.addVariant(to, FlatInDocumentsKindVariant.Video)
            FlatInDocumentsKind.endInDocumentsKind(to)
        }
        KindOfDocuments.AppPackage -> {
            FlatInDocumentsKind.startInDocumentsKind(to)
            FlatInDocumentsKind.addVariant(to, FlatInDocumentsKindVariant.AppPackage)
            FlatInDocumentsKind.endInDocumentsKind(to)
        }
        is KindOfDocuments.Other -> {
            FlatInDocumentsKind.startInDocumentsKind(to)
            FlatInDocumentsKind.addVariant(to, FlatInDocumentsKindVariant.Other)
            FlatInDocumentsKind.addSign(to, from.sign.ordinal)
            FlatInDocumentsKind.endInDocumentsKind(to)
        }
    }

    fun inDocumentsTrouble(from: TroubleOfDocuments): Int = when (from) {
        TroubleOfDocuments.Gone -> {
            FlatInDocumentsTrouble.startInDocumentsTrouble(to)
            FlatInDocumentsTrouble.addVariant(to, FlatInDocumentsTroubleVariant.Gone)
            FlatInDocumentsTrouble.endInDocumentsTrouble(to)
        }
        TroubleOfDocuments.Denied -> {
            FlatInDocumentsTrouble.startInDocumentsTrouble(to)
            FlatInDocumentsTrouble.addVariant(to, FlatInDocumentsTroubleVariant.Denied)
            FlatInDocumentsTrouble.endInDocumentsTrouble(to)
        }
        TroubleOfDocuments.TooLarge -> {
            FlatInDocumentsTrouble.startInDocumentsTrouble(to)
            FlatInDocumentsTrouble.addVariant(to, FlatInDocumentsTroubleVariant.TooLarge)
            FlatInDocumentsTrouble.endInDocumentsTrouble(to)
        }
        TroubleOfDocuments.NotReachable -> {
            FlatInDocumentsTrouble.startInDocumentsTrouble(to)
            FlatInDocumentsTrouble.addVariant(to, FlatInDocumentsTroubleVariant.NotReachable)
            FlatInDocumentsTrouble.endInDocumentsTrouble(to)
        }
        TroubleOfDocuments.KeepsChanging -> {
            FlatInDocumentsTrouble.startInDocumentsTrouble(to)
            FlatInDocumentsTrouble.addVariant(to, FlatInDocumentsTroubleVariant.KeepsChanging)
            FlatInDocumentsTrouble.endInDocumentsTrouble(to)
        }
        TroubleOfDocuments.Damaged -> {
            FlatInDocumentsTrouble.startInDocumentsTrouble(to)
            FlatInDocumentsTrouble.addVariant(to, FlatInDocumentsTroubleVariant.Damaged)
            FlatInDocumentsTrouble.endInDocumentsTrouble(to)
        }
        TroubleOfDocuments.NotStored -> {
            FlatInDocumentsTrouble.startInDocumentsTrouble(to)
            FlatInDocumentsTrouble.addVariant(to, FlatInDocumentsTroubleVariant.NotStored)
            FlatInDocumentsTrouble.endInDocumentsTrouble(to)
        }
        TroubleOfDocuments.NotOffered -> {
            FlatInDocumentsTrouble.startInDocumentsTrouble(to)
            FlatInDocumentsTrouble.addVariant(to, FlatInDocumentsTroubleVariant.NotOffered)
            FlatInDocumentsTrouble.endInDocumentsTrouble(to)
        }
        TroubleOfDocuments.Unpaired -> {
            FlatInDocumentsTrouble.startInDocumentsTrouble(to)
            FlatInDocumentsTrouble.addVariant(to, FlatInDocumentsTroubleVariant.Unpaired)
            FlatInDocumentsTrouble.endInDocumentsTrouble(to)
        }
        is TroubleOfDocuments.Refused -> {
            val code = text(from.code)
            FlatInDocumentsTrouble.startInDocumentsTrouble(to)
            FlatInDocumentsTrouble.addVariant(to, FlatInDocumentsTroubleVariant.Refused)
            FlatInDocumentsTrouble.addCode(to, code)
            FlatInDocumentsTrouble.endInDocumentsTrouble(to)
        }
    }

    fun inDocumentsWeb(from: WebOfDocuments): Int {
        val state = inDocumentsWebState(from.state)
        FlatInDocumentsWeb.startInDocumentsWeb(to)
        FlatInDocumentsWeb.addOpens(to, from.opens.ordinal)
        FlatInDocumentsWeb.addState(to, state)
        return FlatInDocumentsWeb.endInDocumentsWeb(to)
    }

    fun inDocumentsWebState(from: WebStateOfDocuments): Int = when (from) {
        WebStateOfDocuments.NotAsked -> {
            FlatInDocumentsWebState.startInDocumentsWebState(to)
            FlatInDocumentsWebState.addVariant(to, FlatInDocumentsWebStateVariant.NotAsked)
            FlatInDocumentsWebState.endInDocumentsWebState(to)
        }
        WebStateOfDocuments.Preparing -> {
            FlatInDocumentsWebState.startInDocumentsWebState(to)
            FlatInDocumentsWebState.addVariant(to, FlatInDocumentsWebStateVariant.Preparing)
            FlatInDocumentsWebState.endInDocumentsWebState(to)
        }
        is WebStateOfDocuments.There -> {
            val page = inDocumentsWebPage(from.page)
            FlatInDocumentsWebState.startInDocumentsWebState(to)
            FlatInDocumentsWebState.addVariant(to, FlatInDocumentsWebStateVariant.There)
            FlatInDocumentsWebState.addPage(to, page)
            FlatInDocumentsWebState.endInDocumentsWebState(to)
        }
        is WebStateOfDocuments.Refused -> {
            val why = inDocumentsNoPage(from.why)
            FlatInDocumentsWebState.startInDocumentsWebState(to)
            FlatInDocumentsWebState.addVariant(to, FlatInDocumentsWebStateVariant.Refused)
            FlatInDocumentsWebState.addWhy(to, why)
            FlatInDocumentsWebState.endInDocumentsWebState(to)
        }
        is WebStateOfDocuments.Failed -> {
            FlatInDocumentsWebState.startInDocumentsWebState(to)
            FlatInDocumentsWebState.addVariant(to, FlatInDocumentsWebStateVariant.Failed)
            FlatInDocumentsWebState.addFailedWhy(to, from.why.ordinal)
            FlatInDocumentsWebState.endInDocumentsWebState(to)
        }
    }

    fun inDocumentsWebPage(from: WebPageOfDocuments): Int {
        val address = text(from.address)
        val files = places(from.files) { inDocumentsPageFile(it) }
        val leftOut = places(from.leftOut) { all.wire.pageOmission(it) }
        FlatInDocumentsWebPage.startInDocumentsWebPage(to)
        FlatInDocumentsWebPage.addEntry(to, from.entry)
        FlatInDocumentsWebPage.addAddress(to, address)
        FlatInDocumentsWebPage.addFiles(to, files)
        FlatInDocumentsWebPage.addNetwork(to, from.network)
        FlatInDocumentsWebPage.addLeftOut(to, leftOut)
        FlatInDocumentsWebPage.addRunsFully(to, from.runsFully)
        return FlatInDocumentsWebPage.endInDocumentsWebPage(to)
    }

    fun inDocumentsPageFile(from: PageFileOfDocuments): Int {
        val path = text(from.path)
        val mime = text(from.mime)
        FlatInDocumentsPageFile.startInDocumentsPageFile(to)
        FlatInDocumentsPageFile.addNumber(to, from.number)
        FlatInDocumentsPageFile.addPath(to, path)
        FlatInDocumentsPageFile.addMime(to, mime)
        FlatInDocumentsPageFile.addSize(to, from.size)
        FlatInDocumentsPageFile.addIsThere(to, from.isThere)
        return FlatInDocumentsPageFile.endInDocumentsPageFile(to)
    }

    fun inDocumentsNoPage(from: NoPageOfDocuments): Int = when (from) {
        NoPageOfDocuments.SessionUnknown -> {
            FlatInDocumentsNoPage.startInDocumentsNoPage(to)
            FlatInDocumentsNoPage.addVariant(to, FlatInDocumentsNoPageVariant.SessionUnknown)
            FlatInDocumentsNoPage.endInDocumentsNoPage(to)
        }
        NoPageOfDocuments.NotOffered -> {
            FlatInDocumentsNoPage.startInDocumentsNoPage(to)
            FlatInDocumentsNoPage.addVariant(to, FlatInDocumentsNoPageVariant.NotOffered)
            FlatInDocumentsNoPage.endInDocumentsNoPage(to)
        }
        NoPageOfDocuments.NotReadable -> {
            FlatInDocumentsNoPage.startInDocumentsNoPage(to)
            FlatInDocumentsNoPage.addVariant(to, FlatInDocumentsNoPageVariant.NotReadable)
            FlatInDocumentsNoPage.endInDocumentsNoPage(to)
        }
        NoPageOfDocuments.TooLarge -> {
            FlatInDocumentsNoPage.startInDocumentsNoPage(to)
            FlatInDocumentsNoPage.addVariant(to, FlatInDocumentsNoPageVariant.TooLarge)
            FlatInDocumentsNoPage.endInDocumentsNoPage(to)
        }
        NoPageOfDocuments.NotAPage -> {
            FlatInDocumentsNoPage.startInDocumentsNoPage(to)
            FlatInDocumentsNoPage.addVariant(to, FlatInDocumentsNoPageVariant.NotAPage)
            FlatInDocumentsNoPage.endInDocumentsNoPage(to)
        }
        NoPageOfDocuments.NotConnected -> {
            FlatInDocumentsNoPage.startInDocumentsNoPage(to)
            FlatInDocumentsNoPage.addVariant(to, FlatInDocumentsNoPageVariant.NotConnected)
            FlatInDocumentsNoPage.endInDocumentsNoPage(to)
        }
        NoPageOfDocuments.WhichSession -> {
            FlatInDocumentsNoPage.startInDocumentsNoPage(to)
            FlatInDocumentsNoPage.addVariant(to, FlatInDocumentsNoPageVariant.WhichSession)
            FlatInDocumentsNoPage.endInDocumentsNoPage(to)
        }
        NoPageOfDocuments.NotUnderstood -> {
            FlatInDocumentsNoPage.startInDocumentsNoPage(to)
            FlatInDocumentsNoPage.addVariant(to, FlatInDocumentsNoPageVariant.NotUnderstood)
            FlatInDocumentsNoPage.endInDocumentsNoPage(to)
        }
        NoPageOfDocuments.ReaderRefused -> {
            FlatInDocumentsNoPage.startInDocumentsNoPage(to)
            FlatInDocumentsNoPage.addVariant(to, FlatInDocumentsNoPageVariant.ReaderRefused)
            FlatInDocumentsNoPage.endInDocumentsNoPage(to)
        }
        NoPageOfDocuments.NotPaired -> {
            FlatInDocumentsNoPage.startInDocumentsNoPage(to)
            FlatInDocumentsNoPage.addVariant(to, FlatInDocumentsNoPageVariant.NotPaired)
            FlatInDocumentsNoPage.endInDocumentsNoPage(to)
        }
        NoPageOfDocuments.QuestionGone -> {
            FlatInDocumentsNoPage.startInDocumentsNoPage(to)
            FlatInDocumentsNoPage.addVariant(to, FlatInDocumentsNoPageVariant.QuestionGone)
            FlatInDocumentsNoPage.endInDocumentsNoPage(to)
        }
        NoPageOfDocuments.ArtifactGone -> {
            FlatInDocumentsNoPage.startInDocumentsNoPage(to)
            FlatInDocumentsNoPage.addVariant(to, FlatInDocumentsNoPageVariant.ArtifactGone)
            FlatInDocumentsNoPage.endInDocumentsNoPage(to)
        }
        is NoPageOfDocuments.OnlyALink -> {
            FlatInDocumentsNoPage.startInDocumentsNoPage(to)
            FlatInDocumentsNoPage.addVariant(to, FlatInDocumentsNoPageVariant.OnlyALink)
            FlatInDocumentsNoPage.addOnAQuestion(to, from.onAQuestion)
            FlatInDocumentsNoPage.endInDocumentsNoPage(to)
        }
        NoPageOfDocuments.NotOnTheQuestion -> {
            FlatInDocumentsNoPage.startInDocumentsNoPage(to)
            FlatInDocumentsNoPage.addVariant(to, FlatInDocumentsNoPageVariant.NotOnTheQuestion)
            FlatInDocumentsNoPage.endInDocumentsNoPage(to)
        }
        is NoPageOfDocuments.NotAccepted -> {
            FlatInDocumentsNoPage.startInDocumentsNoPage(to)
            FlatInDocumentsNoPage.addVariant(to, FlatInDocumentsNoPageVariant.NotAccepted)
            FlatInDocumentsNoPage.addFault(to, from.fault.ordinal)
            FlatInDocumentsNoPage.endInDocumentsNoPage(to)
        }
        NoPageOfDocuments.Unpaired -> {
            FlatInDocumentsNoPage.startInDocumentsNoPage(to)
            FlatInDocumentsNoPage.addVariant(to, FlatInDocumentsNoPageVariant.Unpaired)
            FlatInDocumentsNoPage.endInDocumentsNoPage(to)
        }
        is NoPageOfDocuments.Other -> {
            val word = text(from.word)
            FlatInDocumentsNoPage.startInDocumentsNoPage(to)
            FlatInDocumentsNoPage.addVariant(to, FlatInDocumentsNoPageVariant.Other)
            FlatInDocumentsNoPage.addWord(to, word)
            FlatInDocumentsNoPage.endInDocumentsNoPage(to)
        }
    }

    fun inDocumentsWindow(from: WindowOfDocuments): Int {
        val lines = places(from.lines) { inDocumentsLine(it) }
        FlatInDocumentsWindow.startInDocumentsWindow(to)
        FlatInDocumentsWindow.addLines(to, lines)
        FlatInDocumentsWindow.addMoreBefore(to, from.moreBefore)
        FlatInDocumentsWindow.addMoreBehind(to, from.moreBehind)
        return FlatInDocumentsWindow.endInDocumentsWindow(to)
    }

    fun inDocumentsLine(from: LineOfDocuments): Int {
        val text = text(from.text)
        val bytes = all.std.part(from.bytes)
        FlatInDocumentsLine.startInDocumentsLine(to)
        FlatInDocumentsLine.addNumber(to, from.number)
        FlatInDocumentsLine.addText(to, text)
        FlatInDocumentsLine.addMissing(to, from.missing)
        FlatInDocumentsLine.addBytes(to, bytes)
        return FlatInDocumentsLine.endInDocumentsLine(to)
    }

    fun inDocumentsSmall(from: SmallOfDocuments): Int {
        val shape = inDocumentsShape(from.shape)
        val shows = inDocumentsShows(from.shows)
        val video = from.video?.let { inDocumentsVideo(it) } ?: 0
        FlatInDocumentsSmall.startInDocumentsSmall(to)
        FlatInDocumentsSmall.addShape(to, shape)
        FlatInDocumentsSmall.addShows(to, shows)
        FlatInDocumentsSmall.addVideo(to, video)
        return FlatInDocumentsSmall.endInDocumentsSmall(to)
    }

    fun inDocumentsShape(from: ShapeOfDocuments): Int = when (from) {
        ShapeOfDocuments.Square -> {
            FlatInDocumentsShape.startInDocumentsShape(to)
            FlatInDocumentsShape.addVariant(to, FlatInDocumentsShapeVariant.Square)
            FlatInDocumentsShape.endInDocumentsShape(to)
        }
        is ShapeOfDocuments.Of -> {
            FlatInDocumentsShape.startInDocumentsShape(to)
            FlatInDocumentsShape.addVariant(to, FlatInDocumentsShapeVariant.Of)
            FlatInDocumentsShape.addWidth(to, from.width)
            FlatInDocumentsShape.addHeight(to, from.height)
            FlatInDocumentsShape.endInDocumentsShape(to)
        }
    }

    fun inDocumentsShows(from: ShowsOfDocuments): Int = when (from) {
        ShowsOfDocuments.Nothing -> {
            FlatInDocumentsShows.startInDocumentsShows(to)
            FlatInDocumentsShows.addVariant(to, FlatInDocumentsShowsVariant.Nothing)
            FlatInDocumentsShows.endInDocumentsShows(to)
        }
        is ShowsOfDocuments.Picture -> {
            val stored = inDocumentsStored(from.stored)
            FlatInDocumentsShows.startInDocumentsShows(to)
            FlatInDocumentsShows.addVariant(to, FlatInDocumentsShowsVariant.Picture)
            FlatInDocumentsShows.addStored(to, stored)
            FlatInDocumentsShows.endInDocumentsShows(to)
        }
        is ShowsOfDocuments.Large -> {
            FlatInDocumentsShows.startInDocumentsShows(to)
            FlatInDocumentsShows.addVariant(to, FlatInDocumentsShowsVariant.Large)
            FlatInDocumentsShows.addBytes(to, from.bytes)
            FlatInDocumentsShows.endInDocumentsShows(to)
        }
        ShowsOfDocuments.NotThere -> {
            FlatInDocumentsShows.startInDocumentsShows(to)
            FlatInDocumentsShows.addVariant(to, FlatInDocumentsShowsVariant.NotThere)
            FlatInDocumentsShows.endInDocumentsShows(to)
        }
    }

    fun inDocumentsVideo(from: VideoOfDocuments): Int {
        FlatInDocumentsVideo.startInDocumentsVideo(to)
        from.length?.let { present { FlatInDocumentsVideo.addLength(to, it) } }
        FlatInDocumentsVideo.addWidth(to, from.width)
        FlatInDocumentsVideo.addHeight(to, from.height)
        return FlatInDocumentsVideo.endInDocumentsVideo(to)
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

    fun inDocumentsPicture(from: PictureOfDocuments): Int {
        val key = inDocumentsPictureKey(from.key)
        val size = from.size?.let { pairOfU32AndU32(it) } ?: 0
        FlatInDocumentsPicture.startInDocumentsPicture(to)
        FlatInDocumentsPicture.addKey(to, key)
        FlatInDocumentsPicture.addSize(to, size)
        from.bytes?.let { present { FlatInDocumentsPicture.addBytes(to, it) } }
        FlatInDocumentsPicture.addIsVideo(to, from.isVideo)
        return FlatInDocumentsPicture.endInDocumentsPicture(to)
    }

    fun inDocumentsPictureKey(from: PictureKeyOfDocuments): Int = when (from) {
        is PictureKeyOfDocuments.Checksum -> {
            val text = text(from.text)
            FlatInDocumentsPictureKey.startInDocumentsPictureKey(to)
            FlatInDocumentsPictureKey.addVariant(to, FlatInDocumentsPictureKeyVariant.Checksum)
            FlatInDocumentsPictureKey.addText(to, text)
            FlatInDocumentsPictureKey.endInDocumentsPictureKey(to)
        }
        is PictureKeyOfDocuments.Sent -> {
            val artifact = text(from.artifact)
            val message = text(from.message)
            FlatInDocumentsPictureKey.startInDocumentsPictureKey(to)
            FlatInDocumentsPictureKey.addVariant(to, FlatInDocumentsPictureKeyVariant.Sent)
            FlatInDocumentsPictureKey.addArtifact(to, artifact)
            FlatInDocumentsPictureKey.addMessage(to, message)
            FlatInDocumentsPictureKey.endInDocumentsPictureKey(to)
        }
    }

    private fun pairOfU32AndU32(from: Pair<Long, Long>): Int {
        FlatPairOfU32AndU32.startPairOfU32AndU32(to)
        FlatPairOfU32AndU32.addFirst(to, from.first)
        FlatPairOfU32AndU32.addSecond(to, from.second)
        return FlatPairOfU32AndU32.endPairOfU32AndU32(to)
    }
}
