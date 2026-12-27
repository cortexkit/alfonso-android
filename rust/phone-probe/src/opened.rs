//! Opening what a row of a chat names, down to its bytes on this phone.

use std::time::{Duration, Instant};

use phone_core::phone_documents::{Opening, Opens, Source, State, Target, Within};
use phone_core::{
    CommandId, Kind, LinkIn, OnDocument, OpenDocument, OpenPage, PageInput, PageNumber, View,
};
use serde_json::json;

use crate::deeds::Showing;
use crate::lines::{DocumentOf, End, PageName, Refusal};
use crate::phone::{Came, Phone};
use crate::rows::{Named, names};
use crate::shown::code;

/// A file that can't be read is brought once more by the core. After so many times nobody waits for it.
const TRIES: u32 = 3;
/// The pause before each of them.
const AGAIN: Duration = Duration::from_secs(1);

pub struct Opened {
    of: DocumentOf,
    shows: Showing,
    /// The page that was opened, and the command for it.
    page: Option<(OpenPage, CommandId)>,
    /// The document that was open before. News of it can still be on its way.
    former: Option<PageNumber>,
    /// All of a large document was asked for.
    is_wanted: bool,
    is_read: bool,
    tries: u32,
    kind: String,
}

fn no(code: &str, message: &str) -> Refusal {
    Refusal::new(code, message)
}

impl Opened {
    pub fn new(of: DocumentOf) -> Self {
        let name = PageName::Chat {
            fonso: of.fonso.clone(),
            level: None,
            words: None,
        };
        Self {
            of,
            shows: Showing::new(name),
            page: None,
            former: None,
            is_wanted: false,
            is_read: false,
            tries: 0,
            kind: String::new(),
        }
    }

    /// What the row names there, as a tap on it opens it. `None` while its chat or its computer isn't known yet.
    fn finds(&self, phone: &Phone) -> Option<Result<OpenDocument, Refusal>> {
        let chat = phone.pages.chat_of(&self.of.fonso)?;
        let Some(row) = chat.rows.iter().find(|row| *row.key == *self.of.row) else {
            let why = || no("no_such_row", "the page has no row with this key");
            return chat.is_settled().then(|| Err(why()));
        };
        let its = phone.pages.fonso_named(chat.fonso.as_str())?;
        let Some(computer) = its.on.clone() else {
            let message = "nobody knows on which paired computer this Fonso is";
            return Some(Err(no("no_computer", message)));
        };
        let Some(named) = names(row).into_iter().nth(self.of.number) else {
            let message = "the row names nothing with this number";
            return Some(Err(no("no_such_name", message)));
        };
        let linked = |source, line| {
            // In the chat stands the same as on the board of this Fonso: it's read in the session in which the Fonso runs.
            Ok(OpenDocument::Linked {
                from: LinkIn::Board(chat.fonso.clone()),
                link: Box::new(Opens::Document {
                    source,
                    line,
                    size: None,
                    name: None,
                }),
            })
        };
        Some(match named {
            Named::Link(Target::File { path, line }) => {
                linked(Source::File { computer, path }, line)
            }
            Named::Link(Target::Artifact { id, .. }) => {
                linked(Source::Artifact { computer, id }, None)
            }
            Named::Artifact { id, name, mime } => Ok(OpenDocument::Named(Box::new(Opening {
                source: Source::Artifact {
                    computer,
                    id: id.into(),
                },
                name: name.map(Into::into),
                mime: mime.map(Into::into),
                line: None,
                within: Within::Elsewhere,
                artifact_is_page: None,
            }))),
            Named::Link(Target::Web { .. }) => {
                Err(no("on_the_web", "it opens in the browser of the phone"))
            }
            Named::Link(Target::Question(_)) => {
                Err(no("a_question", "\"show\" opens the page of a question"))
            }
            Named::Link(Target::Nothing) | Named::Nothing => {
                Err(no("nothing", "a phone can't open this"))
            }
        })
    }

    /// The command is over, so whoever needs the chat may close the document.
    pub fn is_over(&self, phone: &mut Phone) {
        if let Some((page, _)) = &self.page {
            phone.is_done_with(page);
        }
    }

    pub fn goes_on(
        &mut self,
        phone: &mut Phone,
        id: u64,
        now: Instant,
        at: &mut Option<Instant>,
    ) -> Option<End> {
        let Some((page, command)) = &self.page else {
            // While a document lies over the chat, its rows are still here. So several can be opened one after the other without
            // going back to the chat in between.
            let is_known = phone.pages.chat_of(&self.of.fonso).is_some();
            if !is_known && let Err(why) = self.shows.is_there(phone)? {
                return Some(Err(why));
            }
            let open = match self.finds(phone)? {
                Ok(open) => OpenPage::Document(open),
                Err(why) => return Some(Err(why)),
            };
            self.former = phone.pages.document.take().map(|its| its.number);
            let command = phone.looks_at(View::Document, Some(open.clone()));
            self.page = Some((open, command));
            return None;
        };
        if let Some(why) = phone.was_refused(*command) {
            return Some(Err(Refusal::new(why, "the app doesn't open this")));
        }
        if !phone.has_open(page) {
            let message = "another page was opened before it was there";
            return Some(Err(no("closed", message)));
        }
        if self.is_read {
            let Came::Document(read) = phone.take_what_came(id)? else {
                return None;
            };
            if let Some((path, sha256, size)) = read {
                let file = path.to_string_lossy();
                let end = json!({"kind": self.kind, "size": size, "sha256": sha256, "file": file});
                return Some(Ok(end));
            }
            self.tries += 1;
            if self.tries >= TRIES {
                return Some(Err(no("not_to_be_had", "its file can't be read")));
            }
            self.is_read = false;
            *at = Some(now + AGAIN);
            return None;
        }
        if at.is_some() {
            return None;
        }
        let document = phone.pages.document.as_ref()?;
        let number = document.number;
        if self.former == Some(number) {
            return None;
        }
        match document.page.state.clone() {
            State::Loading | State::Playing { .. } => None,
            State::Large { .. } => {
                if !std::mem::replace(&mut self.is_wanted, true) {
                    let wants = PageInput::Document(OnDocument::LoadAll);
                    phone.command(Kind::OnPage(number, wants));
                }
                None
            }
            State::Ready { file, kind, .. } => {
                self.kind = code(&kind);
                self.is_read = true;
                phone.reads_a_document(id, file);
                None
            }
            State::BeingWritten => Some(Err(no("being_written", "the video isn't finished yet"))),
            State::Leads { .. } => Some(Err(no("on_the_web", "it's only a link to the web"))),
            State::Failed { trouble: why, .. } => Some(Err(Refusal::new(
                code(&why),
                "the document isn't to be had",
            ))),
        }
    }
}
