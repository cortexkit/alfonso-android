//! The pages as a screen has them: each batch brings what is new, and the rows are kept here.

use std::sync::Arc;

use phone_core::phone_approval::{OpenedText, TextIs};
use phone_core::phone_commands::Page;
use phone_core::{
    AppFacts, Batch, BellFacts, CallsFacts, Change, CommandsFacts, Content, DocumentNews, Field,
    FieldFacts, FieldsFacts, FonsoFacts, FonsoId, HomeFacts, HomeRow, Keyed, LaneRow, ListChange,
    NeedsRow, PageNumber, View, WritingField, phone_approval, phone_question,
};

use crate::chat::Chat;
use crate::over::{SearchPage, StepPage};

/// All pages that have come. Those of an earlier core are forgotten with it.
#[derive(Default)]
pub struct Pages {
    pub app: Option<AppFacts>,
    pub home: Option<(Vec<HomeRow>, HomeFacts)>,
    pub bell: Option<(Vec<NeedsRow>, BellFacts)>,
    pub fonso: Option<Fonso>,
    pub question: Option<(PageNumber, phone_question::Page)>,
    pub approval: Option<(PageNumber, phone_approval::Page)>,
    /// The text of that approval, as long as the page names it. No line has a word of it.
    pub text: Option<Arc<OpenedText>>,
    /// The open document. The rows of its text are nowhere shown and stay here with the batch that brought them.
    pub document: Option<DocumentNews>,
    /// The chat that was opened last, as long as nothing but a document, a step or the search lies over it.
    pub chat: Option<Chat>,
    /// The commands with "/" of a chat, with the number of its page.
    pub commands: Option<(PageNumber, CommandsFacts)>,
    pub step: StepPage,
    pub search: SearchPage,
    /// The fields on the screen, and what stands in the place of each.
    pub fields: FieldsFacts,
    /// The call that is there, and who can be called.
    pub calls: CallsFacts,
    /// The pages that the core doesn't know.
    pub features: crate::features::Pages,
}

/// The page of one Fonso.
pub struct Fonso {
    pub id: FonsoId,
    pub needs: Vec<NeedsRow>,
    pub lanes: Vec<LaneRow>,
    pub facts: FonsoFacts,
}

impl Pages {
    /// Takes in a batch. When it goes on from rows that aren't here, it gives back the page, which has to come whole then.
    pub fn take(&mut self, batch: Batch) -> Option<View> {
        let fits = match batch.content {
            Content::App(facts) => {
                self.app = Some(*facts);
                true
            }
            // The probe never opens it.
            Content::Permissions(..) => true,
            Content::Home(rows, facts) => put(&mut self.home, rows, facts),
            Content::Bell(rows, facts) => put(&mut self.bell, rows, facts),
            Content::Fonso(news) => {
                let View::Fonso(id) = &batch.view else {
                    return Some(batch.view);
                };
                let is_whole = matches!(news.lanes, ListChange::Fresh(_));
                match self.fonso.as_mut().filter(|page| page.id == *id) {
                    None if !is_whole => false,
                    None => {
                        self.fonso = Some(Fonso {
                            id: id.clone(),
                            needs: changed(Vec::new(), news.needs),
                            lanes: changed(Vec::new(), news.lanes),
                            facts: news.facts,
                        });
                        true
                    }
                    Some(page) => {
                        page.needs = changed(std::mem::take(&mut page.needs), news.needs);
                        page.lanes = changed(std::mem::take(&mut page.lanes), news.lanes);
                        page.facts = news.facts;
                        true
                    }
                }
            }
            // `Phone` hands them to their pages itself, because it wants to hear what is new.
            Content::Chat(..) | Content::Step(_) | Content::Search(_) => true,
            Content::Commands(number, page) => {
                self.commands = Some((number, *page));
                true
            }
            // No line names them.
            Content::Filter(_)
            | Content::Rooms { .. }
            | Content::Room(_)
            | Content::RoomLinks(_)
            | Content::Details(_)
            | Content::Notes(_)
            | Content::Version(_)
            | Content::Account(_)
            | Content::ChatPictures(..)
            | Content::ChatFaces(..)
            | Content::ChatLinks(..)
            | Content::Share(_)
            | Content::Record(_)
            | Content::Storage(_)
            | Content::Shortcuts(_) => true,
            Content::Feature {
                number,
                page,
                is_over,
            } => {
                if let View::Feature(name) = &batch.view {
                    self.features
                        .take(name, number, batch.revision, page, is_over);
                }
                true
            }
            Content::Document(news) => {
                let is_known = self.document.as_ref().map(|page| page.number);
                let fits = news.is_whole || is_known == Some(news.number);
                self.document = fits.then_some(*news);
                fits
            }
            Content::Fields(facts) => {
                self.fields = *facts;
                true
            }
            Content::Calls(facts) => {
                self.calls = *facts;
                true
            }
            Content::Question(number, page) => {
                self.question = Some((number, *page));
                true
            }
            Content::Approval {
                number, page, text, ..
            } => {
                let named = page.text.as_ref().map(|text| text.is);
                let is_named = |its: &Arc<OpenedText>| matches!(named, Some(TextIs::Here { text, .. }) if text == its.number);
                self.text = text.or(self.text.take()).filter(is_named);
                self.approval = Some((number, *page));
                true
            }
        };
        (!fits).then_some(batch.view)
    }

    /// Whether somebody who says this means this Fonso.
    pub fn names(&self, fonso: &FonsoId, named: &str) -> bool {
        let row = self.fonso_named(named);
        fonso.as_str() == named || row.is_some_and(|row| row.fonso == *fonso)
    }

    /// The open chat, if it's the one of the Fonso with this name or id and something of it is there.
    pub fn chat_of(&self, named: &str) -> Option<&Chat> {
        let chat = self.chat.as_ref().filter(|chat| chat.number.is_some())?;
        self.names(&chat.fonso, named).then_some(chat)
    }

    /// The field for messages to this Fonso, if it's on the screen.
    pub fn field_of(&self, fonso: &FonsoId) -> Option<&FieldFacts> {
        let field = WritingField::Message(Field::Fonso(fonso.clone()));
        self.fields.fields.iter().find(|its| its.field == field)
    }

    /// What stands beside the rows of this chat about commands. Before the first word about it that's nothing.
    pub fn commands_of(&self, named: &str) -> Option<Page> {
        let number = self.chat_of(named)?.number;
        let its = self.commands.as_ref();
        let its = its.filter(|(its, _)| Some(*its) == number);
        Some(its.map(|(_, page)| page.page.clone()).unwrap_or_default())
    }

    /// Whether the open chat is the one of the Fonso with this name or id.
    fn is_chat_of(&self, named: &str) -> bool {
        let chat = self.chat.as_ref();
        chat.is_some_and(|chat| self.names(&chat.fonso, named))
    }

    /// The step that is open over that chat.
    pub fn step_of(&self, named: &str) -> Option<&StepPage> {
        let is_it = self.step.is_there() && self.is_chat_of(named);
        is_it.then_some(&self.step)
    }

    /// The search that is open in that chat, over it or under it.
    pub fn search_of(&self, named: &str) -> Option<&SearchPage> {
        let is_it = self.search.is_there() && self.is_chat_of(named);
        is_it.then_some(&self.search)
    }

    /// The Fonso with this id, or else the first one with this name.
    pub fn fonso_named(&self, named: &str) -> Option<&HomeRow> {
        let (rows, _) = self.home.as_ref()?;
        let by_id = rows.iter().find(|row| row.fonso.as_str() == named);
        by_id.or_else(|| rows.iter().find(|row| row.name.as_deref() == Some(named)))
    }
}

fn put<R: Keyed, F>(page: &mut Option<(Vec<R>, F)>, rows: ListChange<R>, facts: F) -> bool {
    let before = match (page.take(), &rows) {
        (Some((before, _)), _) => before,
        (None, ListChange::Fresh(_)) => Vec::new(),
        (None, ListChange::Changes(_)) => return false,
    };
    *page = Some((changed(before, rows), facts));
    true
}

fn changed<R: Keyed>(mut rows: Vec<R>, change: ListChange<R>) -> Vec<R> {
    let steps = match change {
        ListChange::Fresh(rows) => return rows,
        ListChange::Changes(steps) => steps,
    };
    let place = |rows: &[R], key: &R::Key| rows.iter().position(|row| row.key() == key);
    for step in steps {
        match step {
            Change::Remove(key) => {
                if let Some(at) = place(&rows, &key) {
                    rows.remove(at);
                }
            }
            Change::Put { after, row } => {
                let at = after.and_then(|after| place(&rows, &after));
                rows.insert(at.map_or(0, |at| at + 1), row);
            }
            Change::Replace(row) => {
                if let Some(at) = place(&rows, row.key()) {
                    rows[at] = row;
                }
            }
        }
    }
    rows
}
