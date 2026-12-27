// Made by rust/phone-mirror from rust/phone-documents/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.documents

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.PageOmission
import io.cortexkit.alfonso.bridge.Part
import io.cortexkit.alfonso.bridge.words.Misled

/** A chat on a computer. */
data class Chat(
    /** The computer. */
    val computer: ComputerKey,
    /** The program that runs it. */
    val harness: String,
    /** Its session. */
    val session: String,
)

/** A picture or a video in a row of a chat. */
data class Picture(
    /** By what the computer knows it. */
    val key: PictureKey,
    /** Its size in pixels as it's drawn, if the row says it. */
    val size: Pair<Long, Long>?,
    /** How many bytes the whole one has, if the row says it. */
    val bytes: Long?,
    /** It's a video, so only a small picture of it can stand there. */
    val isVideo: Boolean,
)

/** By what a picture is known. */
sealed interface PictureKey {
    /** A photo of the person, or a picture that a tool has returned: the SHA-256 of its bytes. */
    data class Checksum(val text: String) : PictureKey

    /** One that the Fonso has sent. */
    data class Sent(
        /** The artifact. */
        val artifact: String,
        /** The message that sent it. */
        val message: String,
    ) : PictureKey
}

/** Where a document lies. */
sealed interface Source {
    /** A file on a computer. */
    data class File(
        /** The computer. */
        val computer: ComputerKey,
        /** Its path. */
        val path: String,
    ) : Source

    /** An artifact, also one that hangs on a question. */
    data class Artifact(
        /** The computer of the chat or the question. The artifact can be on another one by now. */
        val computer: ComputerKey,
        /** Its id. */
        val id: String,
    ) : Source

    /** Something that hangs on a question and has no id of its own. */
    data class Attachment(
        /** The computer. */
        val computer: ComputerKey,
        /** The question's id. */
        val question: String,
        /** Its place among what hangs on the question. */
        val index: Long,
    ) : Source

    /**
     * A picture as a whole, or another file with a checksum in a chat: what the person has sent, and what a tool has
     * returned.
     */
    data class Media(
        /** The chat. */
        val chat: Chat,
        /** The SHA-256 of its bytes. */
        val sha256: String,
    ) : Source
}

/** A document to be opened. */
data class Opening(
    /** Where it lies. */
    val source: Source,
    /**
     * What the row calls it. A file is always called by the last part of its path, and an artifact by its own title.
     */
    val name: String?,
    /** The type that the row names for it. */
    val mime: String?,
    /** The line that the link points at. */
    val line: Long?,
    /** What it was opened from. A computer makes a page of the web only of something whose place it knows. */
    val within: Within,
    /**
     * The artifact list's decision. `null` when opening a bare id without a list record, or when this isn't an
     * artifact.
     */
    val artifactIsPage: Boolean?,
)

/** What a document was opened from. */
sealed interface Within {
    /** A chat, or a board. A page that is made of a file is read with the rights of this session's Fonso. */
    data class Chat(val chat: io.cortexkit.alfonso.bridge.documents.Chat) : Within

    /** What hangs on the question with this id. A link in its words doesn't. */
    data class Question(val question: String) : Within

    /** Somewhere else, for example the list of artifacts. A file from there has only its source. */
    data object Elsewhere : Within
}

/** Whether a link opens, and what. */
sealed interface Opens {
    /** It doesn't, or nobody knows it yet. It's plain text. */
    data object Not : Opens

    /** This address on the web, in the browser of the phone. It's what a long press shows. */
    data class Web(
        /** The address that opens, even if the label names another site. */
        val address: String,
        /** The warning to show if the label and the address name different sites. */
        val misled: Misled?,
    ) : Opens

    /** The page of this question. */
    data class Question(val question: String) : Opens

    /** A document: a chip. A tap is an `Event::Open`. */
    data class Document(
        /** How to open it. */
        val source: Source,
        /** The line that the link points at. */
        val line: Long?,
        /** Its size, if the computer has said it. */
        val size: Long?,
        /** The name of the file, or the title of the artifact. */
        val name: String?,
    ) : Opens
}

/** What a page of a document shows. */
data class Page(
    /** What it's called. It has no path in it and no sign that can't be seen. `null` for a picture without a name. */
    val name: String?,
    /** The computer that it comes from. */
    val computer: ComputerKey,
    /** Its size, as soon as it's known. */
    val size: Long?,
    /** So many of its bytes are on the phone. */
    val loaded: Long,
    /** The small picture of the same thing, to be shown until the whole one is there. */
    val small: Stored?,
    /** How far it is. */
    val state: State,
    /**
     * The computer has another version of this file by now. What is shown stays as it is, at its place, until the
     * person wants to see the newer one.
     */
    val newer: Boolean,
    /** The computer no longer has the file. The page still shows the copy it already had. */
    val sourceIsGone: Boolean,
    /** It can also be shown as a page of the web. What [Page.state] has is its source then. */
    val web: Web?,
)

/** A document as a page of the web. */
data class Web(
    /** The form in which the document opens. */
    val opens: Form,
    /** How far the page is. */
    val state: WebState,
)

/** The two forms of a document that is a page of the web. */
enum class Form {
    /** The page. */
    Page,

    /** Its text. A link that names a line means that. */
    Source,
}

/** How far a page of the web is. */
sealed interface WebState {
    /** Nobody has asked for it, so nothing is made or loaded for it. */
    data object NotAsked : WebState

    /** The computer makes it, or its beginning is on its way. */
    data object Preparing : WebState

    /** It can be drawn. Its own file is there, and the others may still be coming. */
    data class There(val page: WebPage) : WebState

    /** It can't be shown. The same question would have the same answer, so nobody can try again. */
    data class Refused(val why: NoPage) : WebState

    /** It couldn't be prepared this time. `Event::Page` tries again. */
    data class Failed(val why: PageTrouble) : WebState
}

/** A page of the web that can be drawn. */
data class WebPage(
    /** The number of the page's own file. */
    val entry: Long,
    /** The path of its address, encoded and with its slash in front. The page names its other files from there. */
    val address: String,
    /** Everything that it may have. */
    val files: List<PageFile>,
    /** Whether it may use the network. */
    val network: Boolean,
    /**
     * What the person has to hear of because it isn't there. The paths are only words: some are addresses on the web.
     */
    val leftOut: List<PageOmission>,
    /**
     * The person has confirmed that it may run fully. Never for a page without the network, whose scripts don't run.
     */
    val runsFully: Boolean,
)

/** Why a page of the web isn't shown, for good. */
sealed interface NoPage {
    /** The computer doesn't know the Fonso's session any more. */
    data object SessionUnknown : NoPage

    /** Nothing at the computer can make a page of this Fonso's files. */
    data object NotOffered : NoPage

    /** The Fonso can't read it. */
    data object NotReadable : NoPage

    /** The page itself is too large. */
    data object TooLarge : NoPage

    /** It's no page of the web. */
    data object NotAPage : NoPage

    /** The Fonso isn't connected just now. */
    data object NotConnected : NoPage

    /** The computer can't tell in which of its places the session has to read it. */
    data object WhichSession : NoPage

    /** The computer doesn't understand the question. */
    data object NotUnderstood : NoPage

    /** Whoever reads the Fonso's files has refused the computer. */
    data object ReaderRefused : NoPage

    /** The computer makes pages only for the phone that is paired with it. */
    data object NotPaired : NoPage

    /** The question isn't there any more. */
    data object QuestionGone : NoPage

    /** The artifact isn't there any more. */
    data object ArtifactGone : NoPage

    /** It's only a link. */
    data class OnlyALink(
        /** It hangs on a question. */
        val onAQuestion: Boolean,
    ) : NoPage

    /** It doesn't hang on this question. */
    data object NotOnTheQuestion : NoPage

    /** What the computer has sent breaks a rule of the phone. */
    data class NotAccepted(val fault: ManifestFault) : NoPage

    /** The computer was unpaired. */
    data object Unpaired : NoPage

    /** The computer has refused with this code, which nobody here knows. */
    data class Other(val word: String) : NoPage
}

/** Why a page of the web isn't there this time. */
enum class PageTrouble {
    /** The computer is just preparing several others. */
    Busy,

    /** One of its files has changed or couldn't be read while it was being prepared. */
    FilesUnreadable,

    /** The computer couldn't keep a copy to read from. */
    NoCopy,

    /** The computer doesn't answer. It goes on by itself when it's back. */
    NotReachable,

    /** What came isn't what the computer has sealed, also at the second time. */
    Damaged,

    /** The phone couldn't store it. Its storage is probably full. */
    NotStored,

    /** Something else, about which there's nothing to say. */
    Other,
}

/** How far a document is. */
sealed interface State {
    /** It's on its way. */
    data object Loading : State

    /** It's too large to be shown here, so no more of it comes by itself. `Event::Load` brings the rest. */
    data class Large(
        /** What its beginning says about it. */
        val kind: Kind,
        /** Whether "Open with…" may stand there. Not for something that can still turn out to be an app package. */
        val mayBeOpened: Boolean,
    ) : State

    /** A video that can be played while it's still coming. */
    data class Playing(
        /** The file. It's as long as the video. */
        val file: Stored,
        /**
         * The parts of it that are there, by their first byte and the one behind their last. The player may read these
         * and nothing else, and names what it needs beyond them with `Event::Needs`.
         */
        val there: List<Part>,
        /** The computer doesn't answer, so nothing more comes just now. It goes on by itself when it's back. */
        val isStuck: Boolean,
    ) : State

    /** A video that is still being written at the computer. Nothing of it is loaded. `Event::Again` asks once more. */
    data object BeingWritten : State

    /** All of it is there. */
    data class Ready(
        /** The file to show. */
        val file: Stored,
        /** What it is. */
        val kind: Kind,
        /** The line to show, if the link points at one. */
        val line: Long?,
        /** It was still being written when it was loaded, so there may be more of it by now. Nothing of it is kept. */
        val growing: Boolean,
    ) : State

    /** It's only a link to this address on the web, and opens like one. */
    data class Leads(
        /** The address that opens, even if the label names another site. */
        val address: String,
        /** The warning to show if the opening label and the address name different sites. */
        val misled: Misled?,
    ) : State

    /** It can't be shown. */
    data class Failed(
        /** Why nothing can be shown. */
        val trouble: Trouble,
        /** A new attempt can have a different result. */
        val canPass: Boolean,
    ) : State
}

/** Where a finished file is. */
sealed interface Stored {
    /** In the folder of documents, under this name. */
    data class Folder(val name: String) : Stored

    /** Somewhere else on the phone, at the place that an `Own` has named. */
    data class Own(val path: String) : Stored

    /**
     * Nowhere: the page is a copy of something in a chat, and only the app's memory has it. Nothing of this crate gives
     * it out.
     */
    data object Memory : Stored
}

/** Why a document isn't shown. */
sealed interface Trouble {
    /** It isn't there any more, or it's no file. */
    data object Gone : Trouble

    /** The computer doesn't give it out. That's right for keys. */
    data object Denied : Trouble

    /** It's larger than a phone loads. [Page.size] says how large, if it's known. */
    data object TooLarge : Trouble

    /**
     * The computer doesn't answer. This says nothing about the document. It goes on by itself when the computer is back
     * while the page is open.
     */
    data object NotReachable : Trouble

    /** It has changed each time while it was read. */
    data object KeepsChanging : Trouble

    /**
     * What came isn't what the computer has, also at the second time. A video that was already playing isn't loaded
     * twice: it has stopped loading.
     */
    data object Damaged : Trouble

    /** The phone couldn't store it. Its storage is probably full. */
    data object NotStored : Trouble

    /** The computer doesn't offer such documents to this phone. An older version may not know how. */
    data object NotOffered : Trouble

    /** The computer was unpaired while the page was open. */
    data object Unpaired : Trouble

    /** The computer has refused for a reason that this version doesn't know. */
    data class Refused(val code: String) : Trouble
}

/** What the place of a small picture shows. */
data class Small(
    /** The form of its place. It doesn't change while the row is on the screen. */
    val shape: Shape,
    /** What stands in it. */
    val shows: Shows,
    /** What is known about it if it's a video that the computer has read. */
    val video: Video?,
)

/** The form of a place. */
sealed interface Shape {
    /** Nobody knows its size. */
    data object Square : Shape

    /** The size of the picture in pixels. */
    data class Of(val width: Long, val height: Long) : Shape
}

/** What stands in the place of a small picture. */
sealed interface Shows {
    /** Nothing yet. */
    data object Nothing : Shows

    /** This picture. */
    data class Picture(val stored: Stored) : Shows

    /**
     * The computer can't make a small one, and the whole one has so many bytes. It isn't loaded by itself. The place
     * says how large it is, and a tap opens it. Then it stands here, too.
     */
    data class Large(val bytes: Long) : Shows

    /**
     * The computer can't make one: a quiet sign and the name. A tap can still open the document itself. For a video
     * whose facts are known ([Small.video]), it's a tile without a picture.
     */
    data object NotThere : Shows
}

/** What a computer has read from the beginning of a video. */
data class Video(
    /** How long it is. */
    val length: Long?,
    /** Its width as it's shown. */
    val width: Long,
    /** Its height as it's shown. */
    val height: Long,
)
