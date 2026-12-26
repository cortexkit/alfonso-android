//! The small pictures and the links in the rows of a chat, and the pictures that an open step has returned.
//!
//! The screen says which rows are near ([`OnChat::Near`](crate::OnChat::Near)), and here it's known which of them have pictures and
//! links. Everything else is up to the documents: what is loaded, in which order, what stands in a place until then, and whether what a
//! link names is there.
//!
//! The screen hears of a link by what it leads to and not by its place, because the places of words move while a reply grows. What it
//! hasn't heard of is only words.
//!
//! | From | To | In |
//! |---|---|---|
//! | the screen: the rows that are near | documents, with the pictures of each | [`Work::pictures_follow`] |
//! | batches of the chat and of the step, which bring rows with pictures or links | the same once more | [`Near::takes_a_batch`], [`Near::step_is`] |
//! | the chat is somewhere else, or left | documents: the old one is left | [`Near::take`] |
//! | documents: how a place looks now, and what a link opens | the screen | [`Near::look`] |

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use phone_chat::{Batch as Rows, Change, FileKey, FileOpens, Key, Row as ChatRow, Says};
use phone_documents::{Chat, Link, Opens, Picture, PictureKey, Row, RowId, Target};

use crate::clock::Time;
use crate::documents::{PictureShows, RowShows, links};
use crate::work::Work;

use super::Chatting;

/// The pictures of a row, and how each looks now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowPictures {
    /// The row.
    pub row: Key,
    /// Its pictures and videos in their order: the ones among [`Person::files`](phone_chat::Person::files), the files of a message
    /// that hasn't arrived, or [`Says::Pictures`]. Files of other kinds aren't among them.
    pub pictures: Vec<PictureShows>,
}

/// What links in the rows of a chat open now, by what they lead to.
///
/// Only what is new or different is in it. **A link that was never named is only words,** and so is one with [`Opens::Not`]. A link to the
/// web isn't named, because it always opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatLinks {
    /// The chat, for [`LinkIn::Chat`](crate::LinkIn::Chat) when one is tapped. When it's another one than before, nothing counts any more
    /// that was said before.
    pub chat: Chat,
    /// Each target with what a tap on it opens.
    pub links: Vec<(Target, Opens)>,
}

#[derive(Default)]
pub(super) struct Near {
    /// The rows on the screen, and those up to a screen away, the nearest first.
    on_screen: Vec<Key>,
    beside: Vec<Key>,
    /// The rows with pictures that the screen has, whether or not they're near.
    rows: BTreeMap<Key, Arc<[Picture]>>,
    /// The same for rows with links that somebody has to ask about, each target once.
    links: BTreeMap<Key, Arc<[Link]>>,
    /// The links of the rows that are near, as the documents were told. They answer in the same order.
    asked: BTreeMap<RowId, Arc<[Link]>>,
    /// What the screen has heard, but for links that are only words.
    opens: HashMap<Target, Opens>,
    links_news: Vec<Target>,
    /// The chat is somewhere else, so the screen has to forget what it has heard, even if nothing new is there.
    has_moved: bool,
    /// The open step as a row, if its call has returned pictures.
    step: Option<(RowId, Arc<[Picture]>)>,
    /// The chat that the documents were told.
    told: Option<Chat>,
    /// They have to hear it anew.
    is_due: bool,
    left: Option<Chat>,
    /// How the pictures looked when the screen last heard of them.
    shown: BTreeMap<RowId, Vec<PictureShows>>,
    news: BTreeSet<RowId>,
}

/// Whether this type is one of which a small picture can be made, and whether it's a video.
fn picture(
    opens: Option<&FileOpens>,
    size: Option<(u32, u32)>,
    bytes: Option<u64>,
) -> Option<Picture> {
    let FileOpens { by, mime, .. } = opens?;
    let kind = mime.as_ref()?.split('/').next()?;
    let is_video = kind == "video";
    if kind != "image" && !is_video {
        return None;
    }
    Some(Picture {
        key: match by {
            FileKey::Checksum(sha256) => PictureKey::Checksum(sha256.as_str().into()),
            FileKey::Artifact { id, message } => PictureKey::Sent {
                artifact: id.as_str().into(),
                message: message.as_deref()?.into(),
            },
        },
        size,
        bytes,
        is_video,
    })
}

/// The pictures of a row.
fn pictures(row: &ChatRow) -> Vec<Picture> {
    let files = match &row.says {
        Says::Person(person) => &person.files,
        Says::Own(own) => &own.files,
        Says::Pictures(sent) => {
            let sent = sent.iter();
            return sent
                .filter_map(|its| picture(its.opens.as_deref(), its.size, its.bytes))
                .collect();
        }
        _ => return Vec::new(),
    };
    let files = files.iter();
    files
        .filter_map(|its| picture(its.opens.as_deref(), its.size, its.bytes))
        .collect()
}

impl Near {
    /// The chat is left, or opened anew.
    pub fn forget(&mut self) {
        let left = self.told.take().or(self.left.take());
        *self = Self {
            left,
            ..Self::default()
        };
    }

    pub fn are(&mut self, on_screen: Vec<Key>, beside: Vec<Key>) {
        self.is_due = true;
        (self.on_screen, self.beside) = (on_screen, beside);
    }

    /// The chat may be somewhere else now.
    pub fn chat_has_moved(&mut self) {
        self.is_due = true;
    }

    /// The screen gets these rows.
    pub fn takes_a_batch(&mut self, batch: &Rows) {
        if batch.is_new {
            self.rows.clear();
            self.links.clear();
            self.shown.clear();
            self.opens.clear();
            self.links_news.clear();
            self.is_due = true;
        }
        for change in &batch.changes {
            let row = match change {
                // Such a row has no pictures. A link that has gone from it again is no reason to look through all of its words.
                Change::Words { key, changes, .. } => {
                    let known = self.links.get(key).cloned().unwrap_or_default();
                    let now = links::to_ask(changes.iter().flat_map(|its| its.targets()), &known);
                    if now.len() > known.len() {
                        self.has_links(key, now);
                    }
                    continue;
                }
                Change::Typed { .. } | Change::Beside { .. } => continue,
                Change::Remove { key } => {
                    self.is_due |= self.rows.remove(key).is_some();
                    self.is_due |= self.links.remove(key).is_some();
                    continue;
                }
                Change::Put { row, was, .. } => {
                    if let Some(was) = was {
                        self.is_due |= self.rows.remove(was).is_some();
                        self.is_due |= self.links.remove(was).is_some();
                        // It's the same row on the screen, so it's as near as it was.
                        let keys = self.on_screen.iter_mut().chain(&mut self.beside);
                        keys.filter(|key| *key == was)
                            .for_each(|key| *key = row.key.clone());
                    }
                    row
                }
                Change::Replace { row } => row,
            };
            let words = row.all_words().into_iter();
            let links = links::to_ask(words.flat_map(|its| its.targets()), &[]);
            self.has_links(&row.key, links);
            let pictures = pictures(row);
            let before = self.rows.get(&row.key);
            if pictures.is_empty() {
                self.is_due |= self.rows.remove(&row.key).is_some();
            } else if before.is_none_or(|before| **before != *pictures) {
                self.rows.insert(row.key.clone(), pictures.into());
                self.is_due = true;
            }
        }
    }

    fn has_links(&mut self, row: &Key, links: Vec<Link>) {
        let before = self.links.get(row);
        if links.is_empty() {
            self.is_due |= self.links.remove(row).is_some();
        } else if before.is_none_or(|before| **before != *links) {
            self.links.insert(row.clone(), links.into());
            self.is_due = true;
        }
    }

    /// The open step has returned these pictures. None when no step is open.
    pub fn step_is(&mut self, step: Option<(&str, &[Picture])>) {
        let step = step.filter(|(_, pictures)| !pictures.is_empty());
        let is_same = match (&self.step, step) {
            (None, None) => true,
            (Some((id, its)), Some((call, pictures))) => {
                id.strip_prefix("step:") == Some(call) && **its == *pictures
            }
            _ => false,
        };
        if !is_same {
            self.step =
                step.map(|(call, pictures)| (format!("step:{call}").into(), pictures.into()));
            self.is_due = true;
        }
    }

    pub fn is_due(&self) -> bool {
        self.is_due || self.left.is_some()
    }

    /// The chat that is left, and the rows of the one that is open, for the documents. `chat` is none while nobody can say where
    /// it is.
    fn take(&mut self, chat: Option<Chat>) -> (Option<Chat>, Option<(Chat, Vec<Row>)>) {
        let before_that = self.left.take();
        let Some(chat) = chat.filter(|_| self.is_due) else {
            return (before_that, None);
        };
        self.is_due = false;
        let before = self.told.replace(chat.clone());
        let left = before.filter(|before| *before != chat);
        if left.is_some() {
            // A path is another file at another computer.
            self.has_moved |= !self.opens.is_empty();
            self.opens.clear();
            self.links_news.clear();
        }
        let left = left.or(before_that);
        let mut rows: Vec<Row> = Vec::new();
        rows.extend(self.step.iter().map(|(id, its)| Row {
            id: id.clone(),
            on_screen: true,
            links: Arc::default(),
            pictures: its.clone(),
        }));
        for (keys, on_screen) in [(&self.on_screen, true), (&self.beside, false)] {
            rows.extend(keys.iter().filter_map(|key| {
                let (links, pictures) = (self.links.get(key), self.rows.get(key));
                (links.is_some() || pictures.is_some()).then(|| Row {
                    id: key.clone(),
                    on_screen,
                    links: links.cloned().unwrap_or_default(),
                    pictures: pictures.cloned().unwrap_or_default(),
                })
            }));
        }
        let asked = rows.iter().filter(|row| !row.links.is_empty());
        self.asked = asked
            .map(|row| (row.id.clone(), row.links.clone()))
            .collect();
        let is_near = |id: &RowId| rows.iter().any(|row| row.id == *id);
        self.shown.retain(|id, _| is_near(id));
        self.news.retain(is_near);
        (left, Some((chat, rows)))
    }

    /// The pictures of these rows look like this now, and their links open this.
    fn look(&mut self, rows: Vec<RowShows>) {
        for RowShows {
            id,
            links: said,
            pictures,
        } in rows
        {
            let asked = self.asked.get(&id).cloned().unwrap_or_default();
            for (target, opens) in links::opened(&asked, said) {
                let known = self.opens.get(&target).unwrap_or(&Opens::Not);
                if *known == opens {
                    continue;
                }
                if !self.links_news.contains(&target) {
                    self.links_news.push(target.clone());
                }
                self.opens.insert(target, opens);
            }
            // A row that has never had pictures has no news of any.
            if pictures.is_empty() && !self.shown.contains_key(&id) {
                continue;
            }
            if self.shown.get(&id) != Some(&pictures) {
                self.news.insert(id.clone());
                self.shown.insert(id, pictures);
            }
        }
    }

    pub fn has_news_of_links(&self) -> bool {
        self.told.is_some() && (self.has_moved || !self.links_news.is_empty())
    }

    pub fn take_news_of_links(&mut self) -> Option<ChatLinks> {
        let chat = self.told.clone()?;
        self.has_moved = false;
        let news = std::mem::take(&mut self.links_news).into_iter();
        let links = news.map(|target| {
            let opens = self.opens.get(&target).cloned().unwrap_or(Opens::Not);
            (target, opens)
        });
        Some(ChatLinks {
            chat,
            links: links.collect(),
        })
    }

    fn is_of_the_step(&self, id: &RowId) -> bool {
        self.step.as_ref().is_some_and(|(step, _)| step == id)
    }

    pub fn has_news_of_rows(&self) -> bool {
        self.news.iter().any(|id| !self.is_of_the_step(id))
    }

    pub fn has_news_of_the_step(&self) -> bool {
        self.news.iter().any(|id| self.is_of_the_step(id))
    }

    pub fn take_news_of_rows(&mut self) -> Vec<RowPictures> {
        let news = std::mem::take(&mut self.news).into_iter();
        let (step, rows): (Vec<RowId>, Vec<RowId>) = news.partition(|id| self.is_of_the_step(id));
        self.news.extend(step);
        let rows = rows.into_iter().filter_map(|row| {
            let pictures = self.shown.get(&row)?.clone();
            Some(RowPictures { row, pictures })
        });
        rows.collect()
    }

    /// How the pictures of the open step look.
    pub fn take_step(&mut self) -> Vec<PictureShows> {
        let Some((id, _)) = &self.step else {
            return Vec::new();
        };
        self.news.remove(id);
        self.shown.get(id).cloned().unwrap_or_default()
    }
}

impl Chatting {
    fn rows_for_the_documents(&mut self) -> (Option<Chat>, Option<(Chat, Vec<Row>)>) {
        if !self.near.is_due() {
            return (None, None);
        }
        let number = self.open.as_ref().map(|(_, number)| *number);
        let chat = number.and_then(|number| self.chat_with_files(number));
        self.near.take(chat)
    }
}

impl Work {
    /// Tells the documents which pictures and links are near, if that has changed, and the chat how they look. Says whether the documents
    /// have heard something.
    pub(crate) fn pictures_follow(&mut self, now: Time) -> bool {
        let Some(chatting) = &mut self.chats.chatting else {
            return false;
        };
        let (left, near) = chatting.rows_for_the_documents();
        let has_said = left.is_some() || near.is_some();
        if let Some(left) = left {
            self.papers.documenting.chat_is_left(&left, now.now());
        }
        let shows = near.map(|(chat, rows)| self.rows_are_near(chat, rows, now));
        let Some(chatting) = &mut self.chats.chatting else {
            return has_said;
        };
        if let Some(chat) = &chatting.near.told {
            let later = self.papers.documenting.take_rows_of(chat);
            chatting.near.look(shows.unwrap_or_default());
            chatting.near.look(later);
        }
        has_said
    }
}
