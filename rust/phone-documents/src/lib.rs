//! Files, artifacts and pictures that a chat or a question names.
//!
//! A Fonso, the AI partner that works on the person's computer, names files in its messages, sends pictures and videos, and
//! hangs documents on its questions. They lie on the computer and can be large, while the phone is a cheap one with little
//! memory and a network that breaks. This crate decides what a link leads to, what is loaded and in which order, what kind
//! of thing it is, what is kept, and which piece of a text a screen gets.
//!
//! It keeps five promises:
//!
//! 1. **A document that is shown is byte for byte one that the computer had.** Its checksum is compared before the page
//!    hears of it. Only something that is still being written has none, and says so ([`State::Ready`], `growing`). A video
//!    may play before, and ends if the checksum turns out to be wrong.
//! 2. **What is cut says so,** with how much is missing: [`Line::missing`], [`Lines::above`], [`Lines::below`].
//! 3. **Nothing is loaded for something that is closed.**
//! 4. **No file gets the person to install something.** An app package is known by its bytes, whatever it's called, and is
//!    never offered to be opened.
//! 5. **A page of the web gets the files that its sealed list names, byte for byte, and nothing else.** No request leads to
//!    another file, to one of another page, or to a path that isn't in the list.
//!
//! [`Documents`] is a state machine without a connection, a clock, a thread or a file. [`links`], [`Target`], [`Facts`] and
//! [`Lines`] stand beside it and need nothing.
//!
//! # How it's used
//!
//! At its start the app gives what the folder and the store hold to [`Documents::start`]. From then on it calls
//! [`Documents::handle`] with each [`Event`] and the time, and does the [`Order`]s in the order given. It waits for the
//! next event at most until [`Documents::wake_at`], and then sends [`Event::Tick`].
//!
//! ```
//! use phone_documents::*;
//! use phone_merge::{ComputerKey, Now};
//!
//! let now = Now { steady: 0, real: 1_800_000_000_000 };
//! let studio = ComputerKey::from("key-of-studio");
//! let found = Found { paired: vec![studio.clone()], ..Found::default() };
//! let (mut documents, _) = Documents::start(found, now);
//! documents.handle(Event::Answers(studio.clone()), now);
//!
//! // A row with a link comes to the screen, and the computer is asked whether the file is there.
//! let words = "The text is in [handout.md](/home/ada/handout.md).";
//! let chat = Chat { computer: studio, harness: "opencode2".into(), session: "ses_1".into() };
//! let row = Row { id: "m1".into(), on_screen: true, links: links(words).into(), pictures: [].into() };
//! let orders = documents.handle(Event::Rows(chat.clone(), vec![row.clone()]), now);
//! let [Order::Ask { ask, .. }] = orders[..] else { panic!("it asks") };
//! let answer = r#"{"result":{"entries":[{"status":"exists","size":10,"mtimeMs":1}]}}"#;
//! let orders = documents.handle(Event::Answered(ask, Some(Answer::Body(answer.into()))), now);
//! assert_eq!(orders, [Order::Rows(chat.clone(), vec!["m1".into()])]);
//!
//! // So the link is a chip now, and a tap opens it.
//! let Opens::Document { source, line, .. } = documents.opens(&chat, &row.links[0].target) else {
//!     panic!("it opens")
//! };
//! let page = ViewId(1);
//! let within = Within::Chat(chat.clone());
//! let opening = Opening { source, line, name: None, mime: None, within, artifact_is_page: None };
//! let orders = documents.handle(Event::Open(page, opening), now);
//! let Some(Order::Ask { ask, call, .. }) = orders.first() else { panic!("it asks") };
//! assert_eq!(call.operation, "operator.file_read");
//!
//! // The first piece is the whole file. It's written, and only then the page shows it.
//! let answer = r#"{"result":{"bytesB64":"IyBIYW5kb3V0","size":9,"offset":0,"nextOffset":9,"eof":true,
//!     "sha256":"73ab32e2fe85f647bdeb68f9cfbb3ec6421ff6cd15c57717ec0054a84b13e2a7"}}"#;
//! let orders = documents.handle(Event::Answered(*ask, Some(Answer::Body(answer.into()))), now);
//! let Some(Order::Write(write)) = orders.first() else { panic!("it writes") };
//! assert_eq!(write.bytes, b"# Handout");
//! documents.handle(Event::Stored(write.number, true), now);
//! let State::Ready { kind, .. } = documents.page(page).expect("it's open").state else { panic!("it's there") };
//! assert_eq!(kind, Kind::Markdown);
//! ```
//!
//! # The rules in short
//!
//! **Links.** The address decides, never the words. Only `http` and `https` are on the web. A path begins with `/`, or with a
//! drive on Windows, and one on a server is plain text and never asked about ([`phone_wire::paths`] says why). A file or an artifact is plain
//! text until a computer has said that it's there. Files are asked about up to 32 in one call and one call at a time;
//! artifacts one by one, four at a time. "It's there" holds as long as the chat is open. "It isn't" is asked again after
//! five minutes, for rows on the screen. **No answer is no no:** it's asked again after half a minute, and at once when the
//! computer is back. An artifact that its computer doesn't know is looked for at the others, once each.
//!
//! **Loading:**
//!
//! | | Size and checksum | Pieces |
//! |---|---|---|
//! | a file | with its first piece of 32 KB; each further question names the checksum | 1 MB, one at a time |
//! | a file at an older computer | the same; each further piece names the checksum | 32 KB, three at once |
//! | an artifact, also of a question | `artifact.stat` | 1 MB, one at a time |
//! | a file with a checksum in a chat | the row has the checksum, and the first piece the size | 1 MB, one at a time |
//!
//! - A piece counts when it's written. After a lost one the same comes again after two seconds, half as large down to 64 KB.
//!   When nothing has come for 20 seconds, the page says that the computer isn't reachable. It keeps what it has, and goes
//!   on from there when the computer is back.
//! - A document that has changed meanwhile is read anew, once.
//! - Whether a computer knows the large pieces of a file turns out at the first one, and holds for its session.
//! - `path_denied` means two things: a secret, and a file that was written just then. When the computer has said before that
//!   the file is there, it's the second one.
//! - What the app shows itself comes at once: up to 8 MB, pictures up to 32, PDFs and videos up to 64. Anything else up to
//!   64 MB waits after its first piece for [`Event::Load`].
//! - An open file is looked at for a newer version once a minute and after each new session, with a question that brings no
//!   bytes. What is shown stays until [`Event::ShowNewer`].
//!
//! **A video that is a finished artifact** plays while it comes ([`State::Playing`]), up to 256 MB. What the player names
//! with [`Event::Needs`] is the next piece. When all of it is there, it's read once as a whole, and only the right one is
//! kept.
//!
//! **A page of the web** that a Fonso has written ([`Page::web`]) can be drawn, and what the document itself shows is its text.
//! Its computer seals it: it reads the page and the files beside it once, and makes artifacts of them and of their list, the
//! manifest. An unchanged page gives the same ones.
//!
//! - The computer is asked only after [`Event::Page`]. A refusal is final, except for the three that pass
//!   ([`PageTrouble`]), and those are repeated only by the person. An answer that got lost is asked for again like all others.
//! - The manifest is refused as a whole if it has a path that leads out of the page, more than 64 files, more than 8 MB in one
//!   or more than 20 MB in all ([`ManifestFault`]).
//! - The page can be drawn as soon as its own file is there. The others come behind it: first what it waits for
//!   ([`Event::NeedsFile`]), then the rest in the order of the manifest. Four at once, and together no more than one piece of
//!   a document. A file whose bytes are wrong twice isn't to be had as long as the page is open.
//! - A path is read by one rule, for the manifest and for each request ([`PageFiles::number_of`]).
//! - The page waits 30 seconds for a file at most. The file goes on loading.
//! - A page that the person has let run fully is remembered by its bundle, so one that has changed asks again. The last 200
//!   are kept.
//!
//! **What it is,** the bytes say wherever they can ([`Facts::kind`]).
//!
//! **Small pictures** come for near rows, the nearest first, two at once from each computer. A row that has gone away loses
//! its place in the line; what is under way for it comes to its end and is kept. A picture of a Fonso that its computer
//! can't make smaller comes as a whole, up to 2 MB. The form of a place never changes while its row is on the screen.
//!
//! **What is kept:** one file for each checksum, 50 MB in all. The longest unopened goes first, and what somebody looks at
//! never goes. A file belongs to the computers where it was found, and goes with the last of them. The files of a page of the web
//! count as opened whenever its list was, and the list goes before them.
//!
//! # What the caller has to do
//!
//! - **The rows.** Find the links of each text once, with [`links`], and keep them with the row. Send [`Event::Rows`]
//!   whenever the rows on the screen or up to a screen away are others, and [`Event::Left`] when the chat closes. After
//!   [`Order::Rows`], ask [`Documents::shown`] and [`Documents::small`] for these rows again.
//! - **The questions.** Each [`Order::Ask`] is a look that waits behind everything that makes a page, in the order of
//!   [`Rank`]. It gets one [`Event::Answered`], also when it was too slow, unless [`Order::Forget`] has ended it. A refusal
//!   is an answer, with its code. The body of `artifact.read_range` and of
//!   `operator.file_read_range` is bytes and no JSON.
//! - **The sessions.** Send [`Event::Answers`] for each new session, also when the old one wasn't missed, and
//!   [`Event::Silent`] when there is none.
//! - **The folder.** One thread does [`Order::Lengthen`], [`Order::Write`], [`Order::Read`], [`Order::Keep`],
//!   [`Order::Note`] and [`Order::Delete`] in the order given. Make the bytes safe (`fsync`) before a file gets its name. Keep nothing else in the
//!   folder: at the start, whatever has no note is deleted. A note belongs into the store, under the name of its file.
//! - **The large look.** [`Order::Look`] reads up to 256 MB, so it goes to a thread of its own. If the file is deleted
//!   meanwhile, any answer will do.
//! - **A page.** Give each one its own number. Show what [`Order::Page`] says. The text of a [`Kind::Text`] and a
//!   [`Kind::Change`] comes from [`Lines`], beside the thread of the screen, because it reads the file once.
//! - **A page of the web.** Say [`Within`] in each [`Opening`]: without a chat, a file has no page. If [`Page::web`] is there,
//!   show the form that it opens in, and send [`Event::Page`] when that's the page, or when the person changes to it. Draw it
//!   when it's [`WebState::There`], and never look at the state of the text for that. What draws it gets the
//!   [`WebPage`] and nothing more: it finds the number of a request's file in [`WebPage::files`] and asks for that number. Send
//!   [`Event::NeedsFile`] and wait for the [`Order::File`], which comes in any case, also when the page is closed. Give out the
//!   file with the type from the list. If it can't be opened, say [`Event::FileGone`] and then [`Event::NeedsFile`] once more.
//!   A page that has stopped is drawn again from the same [`WebPage`].
//! - **The list of a page.** One thread does [`Order::Read`] in its order among the writes, and answers with the bytes.
//! - **What runs fully.** Store [`Order::RunFully`] and give it back in [`Found::run_fully`].
//! - **A player.** It may read the parts that [`State::Playing`] names and nothing else, and says [`Event::Needs`] when it
//!   waits for others. Keep the file open: it gets another name when it's whole. Say [`Event::Free`] before a video is
//!   opened. Without it, none above 64 MB is.
//! - **Another app.** [`Documents::hand_over`] says the name, the type, and whether "Open with…" may stand there at all.
//!   Give the other app a copy, in a folder that is emptied after a day.
//! - **Own copies.** Say with [`Event::Own`] which photos the phone has itself, and once more when one of them goes.
//! - **A file that can't be read.** Say [`Event::FileGone`].
//! - **The end.** At signing out send [`Event::SignedOut`], and empty the folder for other apps, too.
//!
//! # The way through the crate
//!
//! `events` is what goes in and out, and `machine` hands each event on. `target` reads addresses, `links` has an open chat
//! and its checks, `small` the small pictures. `opening` is the way of a document, `pieces` how it comes in order, and
//! `stream` how a video comes in the order of its player. `web` is the way of a page of the web, `manifest` what is accepted
//! of one, `paths` which file a request means, and `confirmed` which ones run fully. `kind`, `measure` and `package` look at
//! bytes. `folder` says what is kept, `name` what another app reads, `lines` what a screen gets of a text, and `laid` leads
//! from a selection on the screen back to the bytes of the file. `reply` knows the words of the computers,
//! and `limits` has every number.

mod confirmed;
mod events;
mod folder;
mod kind;
mod laid;
mod limits;
mod lines;
mod links;
mod machine;
mod manifest;
mod measure;
mod name;
mod opening;
mod package;
mod paths;
mod pieces;
mod reply;
mod small;
mod stream;
mod turn;
mod web;

pub use confirmed::Confirmed;
pub use events::{
    Answer, AskId, Call, Chat, Contents, Event, FileName, Form, HandOver, NoPage, Note, Opening,
    Opens, Order, Own, Page, PageTrouble, Picture, PictureKey, Rank, Row, RowId, Seen, Shape,
    Shows, Small, Source, State, Stored, Trouble, Video, ViewId, Web, WebPage, WebState, Within,
    Write, WriteId,
};
pub use kind::{Facts, Format, Kind, Sign};
pub use laid::{LaidOut, Markdown, Marked, Piece, Plain, Spot, selected};
pub use lines::{Bytes, Line, Lines, Window, whole_letters};
pub use machine::{Documents, Found, FoundFile};
pub use manifest::ManifestFault;
/// What [`Markdown::blocks`] is made of.
pub use occipital_blocks;
pub use paths::{PageFile, PageFiles};
pub use phone_words::{Link, Target, links};

/// What a computer says about a file that isn't in a page.
pub use phone_wire::{OmissionReason, PageOmission};
