// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.documents.Chat as ChatOfDocuments
import io.cortexkit.alfonso.bridge.documents.Form as FormOfDocuments
import io.cortexkit.alfonso.bridge.documents.Format as FormatOfDocuments
import io.cortexkit.alfonso.bridge.documents.Kind as KindOfDocuments
import io.cortexkit.alfonso.bridge.documents.Line as LineOfDocuments
import io.cortexkit.alfonso.bridge.documents.ManifestFault as ManifestFaultOfDocuments
import io.cortexkit.alfonso.bridge.documents.Marked as MarkedOfDocuments
import io.cortexkit.alfonso.bridge.documents.NoPage as NoPageOfDocuments
import io.cortexkit.alfonso.bridge.documents.Opening as OpeningOfDocuments
import io.cortexkit.alfonso.bridge.documents.Opens as OpensOfDocuments
import io.cortexkit.alfonso.bridge.documents.Page as PageOfDocuments
import io.cortexkit.alfonso.bridge.documents.PageFile as PageFileOfDocuments
import io.cortexkit.alfonso.bridge.documents.PageTrouble as PageTroubleOfDocuments
import io.cortexkit.alfonso.bridge.documents.Picture as PictureOfDocuments
import io.cortexkit.alfonso.bridge.documents.PictureKey as PictureKeyOfDocuments
import io.cortexkit.alfonso.bridge.documents.Piece as PieceOfDocuments
import io.cortexkit.alfonso.bridge.documents.Shape as ShapeOfDocuments
import io.cortexkit.alfonso.bridge.documents.Shows as ShowsOfDocuments
import io.cortexkit.alfonso.bridge.documents.Sign as SignOfDocuments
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
import io.cortexkit.alfonso.bridge.flat.InWordsMisled as FlatInWordsMisled
import io.cortexkit.alfonso.bridge.flat.PageOmission as FlatPageOmission
import io.cortexkit.alfonso.bridge.flat.PairOfU32AndU32 as FlatPairOfU32AndU32
import io.cortexkit.alfonso.bridge.flat.Part as FlatPart
import io.cortexkit.alfonso.bridge.flat.Span as FlatSpan

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class DocumentsReader(private val all: DownReader) {
    private val inDocumentsLineBytes = FlatPart()
    private val inDocumentsMarkedLetters = FlatSpan()
    private val inDocumentsMarkedPiece = FlatInDocumentsPiece()
    private val inDocumentsOpeningSource = FlatInDocumentsSource()
    private val inDocumentsOpeningWithin = FlatInDocumentsWithin()
    private val inDocumentsOpensDocumentSource = FlatInDocumentsSource()
    private val inDocumentsOpensWebMisled = FlatInWordsMisled()
    private val inDocumentsPageSmall = FlatInDocumentsStored()
    private val inDocumentsPageState = FlatInDocumentsState()
    private val inDocumentsPageWeb = FlatInDocumentsWeb()
    private val inDocumentsPictureKey = FlatInDocumentsPictureKey()
    private val inDocumentsPictureSize = FlatPairOfU32AndU32()
    private val inDocumentsShowsPictureStored = FlatInDocumentsStored()
    private val inDocumentsSmallShape = FlatInDocumentsShape()
    private val inDocumentsSmallShows = FlatInDocumentsShows()
    private val inDocumentsSmallVideo = FlatInDocumentsVideo()
    private val inDocumentsSourceMediaChat = FlatInDocumentsChat()
    private val inDocumentsStateFailedTrouble = FlatInDocumentsTrouble()
    private val inDocumentsStateLargeKind = FlatInDocumentsKind()
    private val inDocumentsStateLeadsMisled = FlatInWordsMisled()
    private val inDocumentsStatePlayingFile = FlatInDocumentsStored()
    private val inDocumentsStatePlayingThere = FlatPart()
    private val inDocumentsStateReadyFile = FlatInDocumentsStored()
    private val inDocumentsStateReadyKind = FlatInDocumentsKind()
    private val inDocumentsWebPageFiles = FlatInDocumentsPageFile()
    private val inDocumentsWebPageLeftOut = FlatPageOmission()
    private val inDocumentsWebState = FlatInDocumentsWebState()
    private val inDocumentsWebStateRefusedWhy = FlatInDocumentsNoPage()
    private val inDocumentsWebStateTherePage = FlatInDocumentsWebPage()
    private val inDocumentsWindowLines = FlatInDocumentsLine()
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

    fun inDocumentsMarked(from: FlatInDocumentsMarked): MarkedOfDocuments = MarkedOfDocuments(
        piece = inDocumentsPiece(from.piece(inDocumentsMarkedPiece)),
        letters = all.std.span(from.letters(inDocumentsMarkedLetters)),
    )

    fun inDocumentsPiece(from: FlatInDocumentsPiece): PieceOfDocuments = PieceOfDocuments(
        block = from.block(),
        text = from.text(),
    )

    fun inDocumentsPage(from: FlatInDocumentsPage): PageOfDocuments = PageOfDocuments(
        name = from.name(),
        computer = ComputerKey(from.computer()),
        size = if (from.hasSize()) from.size() else null,
        loaded = from.loaded(),
        small = from.small(inDocumentsPageSmall)?.let { inDocumentsStored(it) },
        state = inDocumentsState(from.state(inDocumentsPageState)),
        newer = from.newer(),
        sourceIsGone = from.sourceIsGone(),
        web = from.web(inDocumentsPageWeb)?.let { inDocumentsWeb(it) },
    )

    fun inDocumentsStored(from: FlatInDocumentsStored): StoredOfDocuments = when (val variant = from.variant()) {
        FlatInDocumentsStoredVariant.Folder -> StoredOfDocuments.Folder(name = from.name())
        FlatInDocumentsStoredVariant.Own -> StoredOfDocuments.Own(path = from.path())
        FlatInDocumentsStoredVariant.Memory -> StoredOfDocuments.Memory
        else -> throw BadBytes("StoredOfDocuments $variant")
    }

    fun inDocumentsState(from: FlatInDocumentsState): StateOfDocuments = when (val variant = from.variant()) {
        FlatInDocumentsStateVariant.Loading -> StateOfDocuments.Loading
        FlatInDocumentsStateVariant.Large -> StateOfDocuments.Large(
            kind = inDocumentsKind(from.kind(inDocumentsStateLargeKind)),
            mayBeOpened = from.mayBeOpened(),
        )
        FlatInDocumentsStateVariant.Playing -> StateOfDocuments.Playing(
            file = inDocumentsStored(from.file(inDocumentsStatePlayingFile)),
            there = list(from.thereLength()) { all.std.part(from.there(inDocumentsStatePlayingThere, it)) },
            isStuck = from.isStuck(),
        )
        FlatInDocumentsStateVariant.BeingWritten -> StateOfDocuments.BeingWritten
        FlatInDocumentsStateVariant.Ready -> StateOfDocuments.Ready(
            file = inDocumentsStored(from.file(inDocumentsStateReadyFile)),
            kind = inDocumentsKind(from.kind(inDocumentsStateReadyKind)),
            line = if (from.hasLine()) from.line() else null,
            growing = from.growing(),
        )
        FlatInDocumentsStateVariant.Leads -> StateOfDocuments.Leads(
            address = from.address(),
            misled = from.misled(inDocumentsStateLeadsMisled)?.let { all.words.inWordsMisled(it) },
        )
        FlatInDocumentsStateVariant.Failed -> StateOfDocuments.Failed(
            trouble = inDocumentsTrouble(from.trouble(inDocumentsStateFailedTrouble)),
            canPass = from.canPass(),
        )
        else -> throw BadBytes("StateOfDocuments $variant")
    }

    fun inDocumentsKind(from: FlatInDocumentsKind): KindOfDocuments = when (val variant = from.variant()) {
        FlatInDocumentsKindVariant.Picture -> KindOfDocuments.Picture(
            format = inDocumentsFormat(from.format()),
            width = from.width(),
            height = from.height(),
        )
        FlatInDocumentsKindVariant.Markdown -> KindOfDocuments.Markdown
        FlatInDocumentsKindVariant.Text -> KindOfDocuments.Text
        FlatInDocumentsKindVariant.Change -> KindOfDocuments.Change
        FlatInDocumentsKindVariant.Pdf -> KindOfDocuments.Pdf
        FlatInDocumentsKindVariant.Video -> KindOfDocuments.Video
        FlatInDocumentsKindVariant.AppPackage -> KindOfDocuments.AppPackage
        FlatInDocumentsKindVariant.Other -> KindOfDocuments.Other(sign = inDocumentsSign(from.sign()))
        else -> throw BadBytes("KindOfDocuments $variant")
    }

    fun inDocumentsFormat(number: Int): FormatOfDocuments = FormatOfDocuments.entries[number]

    fun inDocumentsSign(number: Int): SignOfDocuments = SignOfDocuments.entries[number]

    fun inDocumentsTrouble(from: FlatInDocumentsTrouble): TroubleOfDocuments = when (val variant = from.variant()) {
        FlatInDocumentsTroubleVariant.Gone -> TroubleOfDocuments.Gone
        FlatInDocumentsTroubleVariant.Denied -> TroubleOfDocuments.Denied
        FlatInDocumentsTroubleVariant.TooLarge -> TroubleOfDocuments.TooLarge
        FlatInDocumentsTroubleVariant.NotReachable -> TroubleOfDocuments.NotReachable
        FlatInDocumentsTroubleVariant.KeepsChanging -> TroubleOfDocuments.KeepsChanging
        FlatInDocumentsTroubleVariant.Damaged -> TroubleOfDocuments.Damaged
        FlatInDocumentsTroubleVariant.NotStored -> TroubleOfDocuments.NotStored
        FlatInDocumentsTroubleVariant.NotOffered -> TroubleOfDocuments.NotOffered
        FlatInDocumentsTroubleVariant.Unpaired -> TroubleOfDocuments.Unpaired
        FlatInDocumentsTroubleVariant.Refused -> TroubleOfDocuments.Refused(code = from.code())
        else -> throw BadBytes("TroubleOfDocuments $variant")
    }

    fun inDocumentsWeb(from: FlatInDocumentsWeb): WebOfDocuments = WebOfDocuments(
        opens = inDocumentsForm(from.opens()),
        state = inDocumentsWebState(from.state(inDocumentsWebState)),
    )

    fun inDocumentsForm(number: Int): FormOfDocuments = FormOfDocuments.entries[number]

    fun inDocumentsWebState(from: FlatInDocumentsWebState): WebStateOfDocuments = when (val variant = from.variant()) {
        FlatInDocumentsWebStateVariant.NotAsked -> WebStateOfDocuments.NotAsked
        FlatInDocumentsWebStateVariant.Preparing -> WebStateOfDocuments.Preparing
        FlatInDocumentsWebStateVariant.There -> WebStateOfDocuments.There(page = inDocumentsWebPage(from.page(inDocumentsWebStateTherePage)))
        FlatInDocumentsWebStateVariant.Refused -> WebStateOfDocuments.Refused(why = inDocumentsNoPage(from.why(inDocumentsWebStateRefusedWhy)))
        FlatInDocumentsWebStateVariant.Failed -> WebStateOfDocuments.Failed(why = inDocumentsPageTrouble(from.failedWhy()))
        else -> throw BadBytes("WebStateOfDocuments $variant")
    }

    fun inDocumentsWebPage(from: FlatInDocumentsWebPage): WebPageOfDocuments = WebPageOfDocuments(
        entry = from.entry(),
        address = from.address(),
        files = list(from.filesLength()) { inDocumentsPageFile(from.files(inDocumentsWebPageFiles, it)) },
        network = from.network(),
        leftOut = list(from.leftOutLength()) { all.wire.pageOmission(from.leftOut(inDocumentsWebPageLeftOut, it)) },
        runsFully = from.runsFully(),
    )

    fun inDocumentsPageFile(from: FlatInDocumentsPageFile): PageFileOfDocuments = PageFileOfDocuments(
        number = from.number(),
        path = from.path(),
        mime = from.mime(),
        size = from.size(),
        isThere = from.isThere(),
    )

    fun inDocumentsNoPage(from: FlatInDocumentsNoPage): NoPageOfDocuments = when (val variant = from.variant()) {
        FlatInDocumentsNoPageVariant.SessionUnknown -> NoPageOfDocuments.SessionUnknown
        FlatInDocumentsNoPageVariant.NotOffered -> NoPageOfDocuments.NotOffered
        FlatInDocumentsNoPageVariant.NotReadable -> NoPageOfDocuments.NotReadable
        FlatInDocumentsNoPageVariant.TooLarge -> NoPageOfDocuments.TooLarge
        FlatInDocumentsNoPageVariant.NotAPage -> NoPageOfDocuments.NotAPage
        FlatInDocumentsNoPageVariant.NotConnected -> NoPageOfDocuments.NotConnected
        FlatInDocumentsNoPageVariant.WhichSession -> NoPageOfDocuments.WhichSession
        FlatInDocumentsNoPageVariant.NotUnderstood -> NoPageOfDocuments.NotUnderstood
        FlatInDocumentsNoPageVariant.ReaderRefused -> NoPageOfDocuments.ReaderRefused
        FlatInDocumentsNoPageVariant.NotPaired -> NoPageOfDocuments.NotPaired
        FlatInDocumentsNoPageVariant.QuestionGone -> NoPageOfDocuments.QuestionGone
        FlatInDocumentsNoPageVariant.ArtifactGone -> NoPageOfDocuments.ArtifactGone
        FlatInDocumentsNoPageVariant.OnlyALink -> NoPageOfDocuments.OnlyALink(onAQuestion = from.onAQuestion())
        FlatInDocumentsNoPageVariant.NotOnTheQuestion -> NoPageOfDocuments.NotOnTheQuestion
        FlatInDocumentsNoPageVariant.NotAccepted -> NoPageOfDocuments.NotAccepted(fault = inDocumentsManifestFault(from.fault()))
        FlatInDocumentsNoPageVariant.Unpaired -> NoPageOfDocuments.Unpaired
        FlatInDocumentsNoPageVariant.Other -> NoPageOfDocuments.Other(word = from.word())
        else -> throw BadBytes("NoPageOfDocuments $variant")
    }

    fun inDocumentsManifestFault(number: Int): ManifestFaultOfDocuments = ManifestFaultOfDocuments.entries[number]

    fun inDocumentsPageTrouble(number: Int): PageTroubleOfDocuments = PageTroubleOfDocuments.entries[number]

    fun inDocumentsWindow(from: FlatInDocumentsWindow): WindowOfDocuments = WindowOfDocuments(
        lines = list(from.linesLength()) { inDocumentsLine(from.lines(inDocumentsWindowLines, it)) },
        moreBefore = from.moreBefore(),
        moreBehind = from.moreBehind(),
    )

    fun inDocumentsLine(from: FlatInDocumentsLine): LineOfDocuments = LineOfDocuments(
        number = from.number(),
        text = from.text(),
        missing = from.missing(),
        bytes = all.std.part(from.bytes(inDocumentsLineBytes)),
    )

    fun inDocumentsSmall(from: FlatInDocumentsSmall): SmallOfDocuments = SmallOfDocuments(
        shape = inDocumentsShape(from.shape(inDocumentsSmallShape)),
        shows = inDocumentsShows(from.shows(inDocumentsSmallShows)),
        video = from.video(inDocumentsSmallVideo)?.let { inDocumentsVideo(it) },
    )

    fun inDocumentsShape(from: FlatInDocumentsShape): ShapeOfDocuments = when (val variant = from.variant()) {
        FlatInDocumentsShapeVariant.Square -> ShapeOfDocuments.Square
        FlatInDocumentsShapeVariant.Of -> ShapeOfDocuments.Of(width = from.width(), height = from.height())
        else -> throw BadBytes("ShapeOfDocuments $variant")
    }

    fun inDocumentsShows(from: FlatInDocumentsShows): ShowsOfDocuments = when (val variant = from.variant()) {
        FlatInDocumentsShowsVariant.Nothing -> ShowsOfDocuments.Nothing
        FlatInDocumentsShowsVariant.Picture -> ShowsOfDocuments.Picture(
            stored = inDocumentsStored(from.stored(inDocumentsShowsPictureStored)),
        )
        FlatInDocumentsShowsVariant.Large -> ShowsOfDocuments.Large(bytes = from.bytes())
        FlatInDocumentsShowsVariant.NotThere -> ShowsOfDocuments.NotThere
        else -> throw BadBytes("ShowsOfDocuments $variant")
    }

    fun inDocumentsVideo(from: FlatInDocumentsVideo): VideoOfDocuments = VideoOfDocuments(
        length = if (from.hasLength()) from.length() else null,
        width = from.width(),
        height = from.height(),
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

    fun inDocumentsPicture(from: FlatInDocumentsPicture): PictureOfDocuments = PictureOfDocuments(
        key = inDocumentsPictureKey(from.key(inDocumentsPictureKey)),
        size = from.size(inDocumentsPictureSize)?.let { pairOfU32AndU32(it) },
        bytes = if (from.hasBytes()) from.bytes() else null,
        isVideo = from.isVideo(),
    )

    fun inDocumentsPictureKey(from: FlatInDocumentsPictureKey): PictureKeyOfDocuments = when (val variant = from.variant()) {
        FlatInDocumentsPictureKeyVariant.Checksum -> PictureKeyOfDocuments.Checksum(text = from.text())
        FlatInDocumentsPictureKeyVariant.Sent -> PictureKeyOfDocuments.Sent(artifact = from.artifact(), message = from.message())
        else -> throw BadBytes("PictureKeyOfDocuments $variant")
    }

    private fun pairOfU32AndU32(from: FlatPairOfU32AndU32) = Pair(from.first(), from.second())
}
