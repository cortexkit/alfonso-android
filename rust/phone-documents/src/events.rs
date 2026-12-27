//! What goes in and what comes out.

use std::fmt;
use std::ops::Range;
use std::sync::Arc;

use phone_merge::{ComputerKey, Millis};
use phone_wire::PageOmission;
use phone_words::Link;

use crate::confirmed::Confirmed;
use crate::kind::{Facts, Kind};
use crate::manifest::ManifestFault;
use crate::paths::PageFiles;

/// The name of a file in the folder of documents, without the folder. A whole document is named by its checksum, and
/// nothing from outside ever gets into a name.
pub type FileName = Arc<str>;

/// The id of a row of a chat, as the caller has it.
pub type RowId = Arc<str>;

/// One question to a computer, from [`Order::Ask`] to [`Event::Answered`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AskId(pub(crate) u64);

/// One write, from [`Order::Write`] to [`Event::Stored`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WriteId(pub(crate) u64);

/// A page that shows a document. The caller gives the number and never uses one twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ViewId(pub u64);

/// A chat on a computer.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Chat {
    /// The computer.
    pub computer: ComputerKey,
    /// The program that runs it.
    pub harness: Arc<str>,
    /// Its session.
    pub session: Arc<str>,
}

/// A picture or a video in a row of a chat.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Picture {
    /// By what the computer knows it.
    pub key: PictureKey,
    /// Its size in pixels as it's drawn, if the row says it.
    pub size: Option<(u32, u32)>,
    /// How many bytes the whole one has, if the row says it.
    pub bytes: Option<u64>,
    /// It's a video, so only a small picture of it can stand there.
    pub is_video: bool,
}

/// By what a picture is known.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PictureKey {
    /// A photo of the person, or a picture that a tool has returned: the SHA-256 of its bytes.
    Checksum(Arc<str>),
    /// One that the Fonso has sent.
    Sent {
        /// The artifact.
        artifact: Arc<str>,
        /// The message that sent it.
        message: Arc<str>,
    },
}

/// A row of a chat that is on the screen, or less than a screen away from it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// Its id.
    pub id: RowId,
    /// Whether some of it is on the screen.
    pub on_screen: bool,
    /// The links of its text, by [`links`](crate::links).
    pub links: Arc<[Link]>,
    /// Its pictures and videos.
    pub pictures: Arc<[Picture]>,
}

/// Where a document lies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// A file on a computer.
    File {
        /// The computer.
        computer: ComputerKey,
        /// Its path.
        path: Arc<str>,
    },
    /// An artifact, also one that hangs on a question.
    Artifact {
        /// The computer of the chat or the question. The artifact can be on another one by now.
        computer: ComputerKey,
        /// Its id.
        id: Arc<str>,
    },
    /// Something that hangs on a question and has no id of its own.
    Attachment {
        /// The computer.
        computer: ComputerKey,
        /// The question's id.
        question: Arc<str>,
        /// Its place among what hangs on the question.
        index: u64,
    },
    /// A picture as a whole, or another file with a checksum in a chat: what the person has sent, and what a tool has
    /// returned.
    Media {
        /// The chat.
        chat: Chat,
        /// The SHA-256 of its bytes.
        sha256: Arc<str>,
    },
}

/// A document to be opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opening {
    /// Where it lies.
    pub source: Source,
    /// What the row calls it. A file is always called by the last part of its path, and an artifact by its own title.
    pub name: Option<Arc<str>>,
    /// The type that the row names for it.
    pub mime: Option<Arc<str>>,
    /// The line that the link points at.
    pub line: Option<u64>,
    /// What it was opened from. A computer makes a page of the web only of something whose place it knows.
    pub within: Within,
    /// The artifact list's decision. `None` when opening a bare id without a list record, or when this isn't an artifact.
    pub artifact_is_page: Option<bool>,
}

/// What a document was opened from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Within {
    /// A chat, or a board. A page that is made of a file is read with the rights of this session's Fonso.
    Chat(Chat),
    /// What hangs on the question with this id. A link in its words doesn't.
    Question(Arc<str>),
    /// Somewhere else, for example the list of artifacts. A file from there has only its source.
    Elsewhere,
}

/// A copy that this phone has itself, for example of a photo that was sent from here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Own {
    /// The SHA-256 of its bytes: 64 hex digits in small letters.
    pub sha256: Arc<str>,
    /// Where it is. Nothing here ever deletes it.
    pub path: Arc<str>,
    /// What it is, by [`Facts::read`].
    pub facts: Facts,
}

/// Something that has happened.
///
/// An event about something that is over changes nothing, so the caller needn't sort them out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// The computer answers, in a session that has just begun. Also to be said when the old one wasn't missed.
    Answers(ComputerKey),
    /// The computer doesn't answer any more. Everything that was asked in the old session is over.
    Silent(ComputerKey),
    /// The computer isn't paired any more. Everything of it goes.
    Unpaired(ComputerKey),
    /// The person has signed out. Everything goes, and every page is closed.
    SignedOut,
    /// The person wants the room back. Every finished file goes that nobody looks at just now. What is being loaded goes on, and what the
    /// person has allowed stays.
    Clear,

    /// The rows of a chat that are on the screen or less than a screen away, the nearest first. It's always the whole
    /// list, and the same one once more costs nothing. The first one opens the chat.
    Rows(Chat, Vec<Row>),
    /// The chat is closed.
    Left(Chat),
    /// The questions in the bell's list. It's always the whole list.
    Questions(Vec<Arc<str>>),
    /// The copies that this phone has itself. It's always the whole list.
    Own(Vec<Own>),

    /// The person opens a document.
    Open(ViewId, Opening),
    /// Like `Open`, but from a visible link whose words may name a site. Never part of a saved opening.
    OpenLink(ViewId, Opening, Arc<str>),
    /// The person wants to hand a document to another app that is too large to be shown here, so all of it has to come.
    Load(ViewId),
    /// The player needs these bytes of a video and can't go on without them: the place, and how many.
    Needs(ViewId, u64, u64),
    /// So many bytes are free on the phone. To be said before a video is opened, and now and then while one is open.
    Free(u64),
    /// The person tries again after a [`Trouble`].
    Again(ViewId),
    /// The person wants to see the [newer](Page::newer) one.
    ShowNewer(ViewId),
    /// The page is closed.
    Close(ViewId),

    /// The person wants to see the document as the page of the web that it is ([`Page::web`]). Only this has the computer
    /// make one. It's also "Try again" after [`WebState::Failed`]. While it's coming, when it's there, and when it was
    /// refused, it changes nothing.
    Page(ViewId),
    /// The page of the web waits for this file and can't go on without it. Answered with [`Order::File`], once and in any
    /// case.
    NeedsFile(ViewId, u64),
    /// The person has confirmed that this page of the web may run fully.
    RunFully(ViewId),

    /// The answer to an [`Order::Ask`], or `None` when there is none.
    Answered(AskId, Option<Answer>),
    /// The answer to an [`Order::Look`], or `None` if the file can't be read.
    Looked(WriteId, Option<Seen>),
    /// The answer to an [`Order::Read`], or `None` if the file can't be read.
    Read(WriteId, Option<Contents>),
    /// The answer to an [`Order::Write`] or an [`Order::Keep`]: whether all of it is on the storage.
    Stored(WriteId, bool),
    /// Somebody wanted to read this file of the folder, and it isn't there any more or can't be read. Android may empty
    /// the folder whenever the phone is full.
    FileGone(FileName),
    /// Nothing but the time. To be sent when [`Documents::wake_at`](crate::Documents::wake_at) has come, after
    /// everything else that waits.
    Tick,
}

/// What was seen in a file that was read from its beginning to its end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seen {
    pub(crate) sha256: String,
    pub(crate) facts: Facts,
}

/// All bytes of a file.
#[derive(Clone, PartialEq, Eq)]
pub struct Contents(pub Vec<u8>);

/// Without the bytes, which are private.
impl fmt::Debug for Contents {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Contents({} bytes)", self.0.len())
    }
}

/// What a computer has answered.
#[derive(Clone, PartialEq, Eq)]
pub enum Answer {
    /// The body as it came. For `artifact.read_range` and `operator.file_read_range` these are the bytes
    /// themselves.
    Body(Vec<u8>),
    /// A refusal, with its code.
    Refused(String),
}

/// Without the body, which is private.
impl fmt::Debug for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Body(bytes) => write!(f, "Body({} bytes)", bytes.len()),
            Self::Refused(code) => write!(f, "Refused({code})"),
        }
    }
}

/// How important a question is, the most important first. All of them come after everything that makes a page itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rank {
    /// The person has opened it and waits.
    Opened,
    /// A link on the screen.
    Link,
    /// A small picture on the screen.
    Small,
}

/// One call to a computer. It changes nothing there that anybody sees, so it can be repeated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    /// The service on the computer.
    pub service: &'static str,
    /// The operation.
    pub operation: &'static str,
    /// The parameters: the text of a JSON object.
    pub params: String,
}

/// A write to the folder.
#[derive(Clone, PartialEq, Eq)]
pub struct Write {
    /// Its number, for [`Event::Stored`].
    pub number: WriteId,
    /// The file. The first write to it makes it, or empties it if it's there.
    pub file: FileName,
    /// Where the bytes go. It's the end of what is there, unless the file has got its length by an [`Order::Lengthen`].
    pub at: u64,
    /// The bytes.
    pub bytes: Vec<u8>,
    /// This was the last piece, and the document is whole and right. Once the bytes are safe on the storage, the file
    /// gets this name, and then the note is stored beside it.
    pub keep: Option<(FileName, Note)>,
}

/// Without the bytes.
impl fmt::Debug for Write {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (file, length) = (&self.file, self.bytes.len());
        let keep = self.keep.as_ref().map(|(name, _)| name);
        write!(
            f,
            "Write({:?}, {file}, {} + {length}, {keep:?})",
            self.number, self.at
        )
    }
}

/// What is stored beside a file: where it came from and when it was opened last, in this crate's own form. It has paths
/// and titles in it, so it's as private as the document.
#[derive(Clone, PartialEq, Eq)]
pub struct Note(pub(crate) Vec<u8>);

impl Note {
    /// Takes over what was stored, whatever it is.
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    /// What has to be stored.
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

/// Without what is in it.
impl fmt::Debug for Note {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Note")
    }
}

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    /// Ask a computer, beside everything else. Answered with [`Event::Answered`], once.
    Ask {
        /// The number of this question.
        ask: AskId,
        /// The computer.
        computer: ComputerKey,
        /// What to call.
        call: Call,
        /// After this time the answer isn't needed any more.
        time: Millis,
        /// Its place among the others that wait for this computer.
        rank: Rank,
    },
    /// The answer to this question isn't needed any more, and nothing is loaded for it any longer.
    Forget(AskId),
    /// Write to the folder. Answered with [`Event::Stored`], once.
    Write(Write),
    /// Make this file as long as it says. What is in it stays, and if it isn't there, it's made. The pieces of a video go to
    /// their places in it. There's no answer: if it fails, so does the write that follows.
    Lengthen(FileName, u64),
    /// Read this file once from its beginning to its end with [`Seen::read`], beside everything else, and answer with
    /// [`Event::Looked`]. It can be 256 MB, and somebody is watching it.
    Look(WriteId, FileName),
    /// Read this whole file and answer with [`Event::Read`]. It has at most 1 MB.
    Read(WriteId, Stored),
    /// All of the file is there and right. Once it's safe on the storage, it gets this name, and then the note is stored
    /// beside it. Answered with [`Event::Stored`], once. Whoever has the file open can go on reading it.
    Keep {
        /// The number, for the answer.
        number: WriteId,
        /// The file until now.
        file: FileName,
        /// Its name from now on.
        name: FileName,
        /// The note.
        note: Note,
    },
    /// Store this note in place of the one beside this file. If it fails, nothing is lost but the order in which files go.
    Note(FileName, Note),
    /// Delete these files and their notes. One that isn't there is no failure.
    Delete(Vec<FileName>),
    /// Empty the folder and delete all notes.
    DeleteEverything,
    /// These rows look different now: ask for their links and pictures again.
    Rows(Chat, Vec<RowId>),
    /// This page looks different now.
    Page(ViewId, Page),
    /// The end of every [`Event::NeedsFile`] for this file that has come so far.
    File {
        /// The page.
        view: ViewId,
        /// The number of the file.
        file: u64,
        /// Where it is. `None` if it isn't to be had: no such file, one that can't be loaded, one that has taken too long, or
        /// a page that is closed. The page gets the same empty answer for all of them.
        stored: Option<Stored>,
    },
    /// Store this in place of what was stored before. It comes back in [`Found::run_fully`](crate::Found::run_fully).
    RunFully(Confirmed),
}

/// Whether a link opens, and what.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Opens {
    /// It doesn't, or nobody knows it yet. It's plain text.
    Not,
    /// This address on the web, in the browser of the phone. It's what a long press shows.
    Web {
        /// The address that opens, even if the label names another site.
        address: Arc<str>,
        /// The warning to show if the label and the address name different sites.
        misled: Option<phone_words::Misled>,
    },
    /// The page of this question.
    Question(Arc<str>),
    /// A document: a chip. A tap is an [`Event::Open`].
    Document {
        /// How to open it.
        source: Source,
        /// The line that the link points at.
        line: Option<u64>,
        /// Its size, if the computer has said it.
        size: Option<u64>,
        /// The name of the file, or the title of the artifact.
        name: Option<Arc<str>>,
    },
}

/// What a page of a document shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// What it's called. It has no path in it and no sign that can't be seen. `None` for a picture without a name.
    pub name: Option<Arc<str>>,
    /// The computer that it comes from.
    pub computer: ComputerKey,
    /// Its size, as soon as it's known.
    pub size: Option<u64>,
    /// So many of its bytes are on the phone.
    pub loaded: u64,
    /// The small picture of the same thing, to be shown until the whole one is there.
    pub small: Option<Stored>,
    /// How far it is.
    pub state: State,
    /// The computer has another version of this file by now. What is shown stays as it is, at its place, until the
    /// person wants to see the newer one.
    pub newer: bool,
    /// The computer no longer has the file. The page still shows the copy it already had.
    pub source_is_gone: bool,
    /// It can also be shown as a page of the web. What [`state`](Self::state) has is its source then.
    pub web: Option<Web>,
}

/// A document as a page of the web.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Web {
    /// The form in which the document opens.
    pub opens: Form,
    /// How far the page is.
    pub state: WebState,
}

/// The two forms of a document that is a page of the web.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// The page.
    Page,
    /// Its text. A link that names a line means that.
    Source,
}

/// How far a page of the web is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WebState {
    /// Nobody has asked for it, so nothing is made or loaded for it.
    NotAsked,
    /// The computer makes it, or its beginning is on its way.
    Preparing,
    /// It can be drawn. Its own file is there, and the others may still be coming.
    There(WebPage),
    /// It can't be shown. The same question would have the same answer, so nobody can try again.
    Refused(NoPage),
    /// It couldn't be prepared this time. [`Event::Page`] tries again.
    Failed(PageTrouble),
}

/// A page of the web that can be drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebPage {
    /// The number of the page's own file.
    pub entry: u64,
    /// The path of its address, encoded and with its slash in front. The page names its other files from there.
    pub address: Arc<str>,
    /// Everything that it may have.
    pub files: PageFiles,
    /// Whether it may use the network.
    pub network: bool,
    /// What the person has to hear of because it isn't there. The paths are only words: some are addresses on the web.
    pub left_out: Arc<[PageOmission]>,
    /// The person has confirmed that it may run fully. Never for a page without the network, whose scripts don't run.
    pub runs_fully: bool,
}

/// Why a page of the web isn't shown, for good.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoPage {
    /// The computer doesn't know the Fonso's session any more.
    SessionUnknown,
    /// Nothing at the computer can make a page of this Fonso's files.
    NotOffered,
    /// The Fonso can't read it.
    NotReadable,
    /// The page itself is too large.
    TooLarge,
    /// It's no page of the web.
    NotAPage,
    /// The Fonso isn't connected just now.
    NotConnected,
    /// The computer can't tell in which of its places the session has to read it.
    WhichSession,
    /// The computer doesn't understand the question.
    NotUnderstood,
    /// Whoever reads the Fonso's files has refused the computer.
    ReaderRefused,
    /// The computer makes pages only for the phone that is paired with it.
    NotPaired,
    /// The question isn't there any more.
    QuestionGone,
    /// The artifact isn't there any more.
    ArtifactGone,
    /// It's only a link.
    OnlyALink {
        /// It hangs on a question.
        on_a_question: bool,
    },
    /// It doesn't hang on this question.
    NotOnTheQuestion,
    /// What the computer has sent breaks a rule of the phone.
    NotAccepted(ManifestFault),
    /// The computer was unpaired.
    Unpaired,
    /// The computer has refused with this code, which nobody here knows.
    Other(String),
}

/// Why a page of the web isn't there this time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageTrouble {
    /// The computer is just preparing several others.
    Busy,
    /// One of its files has changed or couldn't be read while it was being prepared.
    FilesUnreadable,
    /// The computer couldn't keep a copy to read from.
    NoCopy,
    /// The computer doesn't answer. It goes on by itself when it's back.
    NotReachable,
    /// What came isn't what the computer has sealed, also at the second time.
    Damaged,
    /// The phone couldn't store it. Its storage is probably full.
    NotStored,
    /// Something else, about which there's nothing to say.
    Other,
}

/// How far a document is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// It's on its way.
    Loading,
    /// It's too large to be shown here, so no more of it comes by itself. [`Event::Load`] brings the rest.
    Large {
        /// What its beginning says about it.
        kind: Kind,
        /// Whether "Open with…" may stand there. Not for something that can still turn out to be an app package.
        may_be_opened: bool,
    },
    /// A video that can be played while it's still coming.
    Playing {
        /// The file. It's as long as the video.
        file: Stored,
        /// The parts of it that are there, by their first byte and the one behind their last. The player may read these
        /// and nothing else, and names what it needs beyond them with [`Event::Needs`].
        there: Vec<Range<u64>>,
        /// The computer doesn't answer, so nothing more comes just now. It goes on by itself when it's back.
        is_stuck: bool,
    },
    /// A video that is still being written at the computer. Nothing of it is loaded. [`Event::Again`] asks once more.
    BeingWritten,
    /// All of it is there.
    Ready {
        /// The file to show.
        file: Stored,
        /// What it is.
        kind: Kind,
        /// The line to show, if the link points at one.
        line: Option<u64>,
        /// It was still being written when it was loaded, so there may be more of it by now. Nothing of it is kept.
        growing: bool,
    },
    /// It's only a link to this address on the web, and opens like one.
    Leads {
        /// The address that opens, even if the label names another site.
        address: Arc<str>,
        /// The warning to show if the opening label and the address name different sites.
        misled: Option<phone_words::Misled>,
    },
    /// It can't be shown.
    Failed {
        /// Why nothing can be shown.
        trouble: Trouble,
        /// A new attempt can have a different result.
        can_pass: bool,
    },
}

impl State {
    /// A failure with the action the page can offer for it.
    pub fn failed(trouble: Trouble) -> Self {
        let can_pass = trouble.can_pass();
        Self::Failed { trouble, can_pass }
    }
}

/// Where a finished file is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stored {
    /// In the folder of documents, under this name.
    Folder(FileName),
    /// Somewhere else on the phone, at the place that an [`Own`] has named.
    Own(Arc<str>),
    /// Nowhere: the page is a copy of something in a chat, and only the app's memory has it. Nothing of this crate gives it out.
    Memory,
}

/// Why a document isn't shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// It isn't there any more, or it's no file.
    Gone,
    /// The computer doesn't give it out. That's right for keys.
    Denied,
    /// It's larger than a phone loads. [`Page::size`] says how large, if it's known.
    TooLarge,
    /// The computer doesn't answer. This says nothing about the document. It goes on by itself when the computer is back
    /// while the page is open.
    NotReachable,
    /// It has changed each time while it was read.
    KeepsChanging,
    /// What came isn't what the computer has, also at the second time. A video that was already playing isn't loaded twice:
    /// it has stopped loading.
    Damaged,
    /// The phone couldn't store it. Its storage is probably full.
    NotStored,
    /// The computer doesn't offer such documents to this phone. An older version may not know how.
    NotOffered,
    /// The computer was unpaired while the page was open.
    Unpaired,
    /// The computer has refused for a reason that this version doesn't know.
    Refused(String),
}

impl Trouble {
    /// Whether a new attempt can have a different result.
    pub fn can_pass(&self) -> bool {
        match self {
            Self::KeepsChanging
            | Self::Damaged
            | Self::NotStored
            | Self::NotReachable
            | Self::Refused(_) => true,
            Self::Gone | Self::Denied | Self::TooLarge | Self::NotOffered | Self::Unpaired => false,
        }
    }
}

/// What another app gets. The caller gives it a copy under this name, to read and only this one file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandOver {
    /// The file to be copied.
    pub file: Stored,
    /// The name of the copy. It's harmless on every file system.
    pub name: String,
    /// The type for Android. It's never the one of an app package.
    pub mime: &'static str,
    /// Whether it may be opened with another app. If not, it can only be shared.
    pub may_be_opened: bool,
}

/// What the place of a small picture shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Small {
    /// The form of its place. It doesn't change while the row is on the screen.
    pub shape: Shape,
    /// What stands in it.
    pub shows: Shows,
    /// What is known about it if it's a video that the computer has read.
    pub video: Option<Video>,
}

/// The form of a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// Nobody knows its size.
    Square,
    /// The size of the picture in pixels.
    Of(u32, u32),
}

impl Shape {
    /// The width and the height of the place when its longest side is this long.
    ///
    /// ```
    /// use phone_documents::Shape;
    ///
    /// assert_eq!(Shape::Of(1280, 720).with_side(180), (180, 101));
    /// assert_eq!(Shape::Square.with_side(180), (180, 180));
    /// ```
    pub fn with_side(self, longest: u32) -> (u32, u32) {
        let Self::Of(width, height) = self else {
            return (longest, longest);
        };
        let whole = u64::from(width.max(height)).max(1);
        let part = |side: u32| {
            let scaled = (u64::from(side) * u64::from(longest) + whole / 2) / whole;
            scaled.max(1) as u32
        };
        (part(width), part(height))
    }
}

/// What stands in the place of a small picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shows {
    /// Nothing yet.
    Nothing,
    /// This picture.
    Picture(Stored),
    /// The computer can't make a small one, and the whole one has so many bytes. It isn't loaded by itself. The place says
    /// how large it is, and a tap opens it. Then it stands here, too.
    Large(u64),
    /// The computer can't make one: a quiet sign and the name. A tap can still open the document itself. For a video whose
    /// facts are known ([`Small::video`]), it's a tile without a picture.
    NotThere,
}

/// What a computer has read from the beginning of a video.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Video {
    /// How long it is.
    #[serde(rename = "durationMs")]
    pub length: Option<u64>,
    /// Its width as it's shown.
    pub width: u32,
    /// Its height as it's shown.
    pub height: u32,
}
