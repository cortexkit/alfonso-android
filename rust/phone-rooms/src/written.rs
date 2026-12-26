//! The posts as they are drawn, and who is named in them.
//!
//! In a room only those can be called with an `@` who are in it. A post is made once, and again only when a name in it means somebody
//! else: the members can come after the post, and the phone can learn a name later.

use std::{cell::RefCell, collections::HashMap, sync::Arc};

use phone_merge::FonsoId;
use phone_words::{Around, Growing, Named, Tags, Written};

use crate::{room::Room, text::Words};

/// The name that reaches everybody in a room.
pub(crate) const EVERYBODY: &str = "all";

type Phone<'a> = &'a dyn Fn(&FonsoId) -> Option<Arc<str>>;

/// Everybody who was asked for in a text, and who it was.
type Asked = Vec<(String, Option<Named>)>;

#[derive(Debug)]
struct Made {
    words: Words,
    asked: Asked,
    written: Arc<Written>,
}

/// The posts that were made, by their numbers.
#[derive(Debug, Default)]
pub(crate) struct Posts(RefCell<HashMap<u64, Made>>);

struct Here<'a> {
    room: &'a Room,
    phone: Phone<'a>,
    asked: RefCell<Asked>,
}

impl Here<'_> {
    fn find(&self, name: &str) -> Option<Named> {
        let is_it = |its: &Arc<str>| its.to_lowercase() == name;
        if name == EVERYBODY {
            return Some(Named::Everybody);
        }
        let roster = &self.room.roster;
        if roster.person().is_some_and(is_it) {
            return Some(Named::You);
        }
        roster.members.iter().find_map(|member| {
            let fonso = member.address.fonso.as_ref()?;
            let is_called = member.name.as_ref().is_some_and(is_it)
                || (self.phone)(fonso).as_ref().is_some_and(is_it);
            is_called.then(|| Named::Fonso(fonso.as_str().to_owned()))
        })
    }
}

impl Around for Here<'_> {
    fn who(&self, name: &str) -> Option<Named> {
        let name = name.to_lowercase();
        let found = self.find(&name);
        let mut asked = self.asked.borrow_mut();
        if !asked.iter().any(|(its, _)| *its == name) {
            asked.push((name, found.clone()));
        }
        found
    }

    /// A room belongs to no project, so only an issue that names its repository is a link.
    fn repository(&self) -> Option<(&str, &str, &str)> {
        None
    }

    fn links_ids(&self) -> bool {
        true
    }
}

impl Room {
    /// Names that a copied block can resolve after it has left the room.
    pub fn names_for_copy(
        &self,
        phone: impl Fn(&FonsoId) -> Option<Arc<str>>,
    ) -> HashMap<String, Named> {
        let mut names = HashMap::from([(EVERYBODY.to_owned(), Named::Everybody)]);
        if let Some(person) = self.roster.person() {
            names.entry(person.to_lowercase()).or_insert(Named::You);
        }
        for member in self.roster.members.iter() {
            let Some(fonso) = &member.address.fonso else {
                continue;
            };
            let current = phone(fonso);
            for name in member.name.iter().chain(current.iter()) {
                names
                    .entry(name.to_lowercase())
                    .or_insert_with(|| Named::Fonso(fonso.as_str().to_owned()));
            }
        }
        names
    }

    /// The post with this number and these words.
    pub(crate) fn written(&self, seq: u64, words: &Words, phone: Phone<'_>) -> Arc<Written> {
        let here = Here {
            room: self,
            phone,
            asked: RefCell::default(),
        };
        let mut posts = self.posts.0.borrow_mut();
        if let Some(made) = posts.get(&seq)
            && made.words == *words
            && (made.asked.iter()).all(|(name, before)| here.find(name) == *before)
        {
            return made.written.clone();
        }
        let written = Growing::stored(words.as_str(), Tags::None, &here).into_written();
        let written = Arc::new(written);
        let made = Made {
            words: words.clone(),
            asked: here.asked.into_inner(),
            written: written.clone(),
        };
        posts.insert(seq, made);
        written
    }

    /// Forgets the posts that the room doesn't hold any more.
    pub(crate) fn forget_posts(&self) {
        let mut posts = self.posts.0.borrow_mut();
        if posts.len() > self.events.len() {
            posts.retain(|seq, _| self.events.contains_key(seq));
        }
    }

    /// A post of the person that the room doesn't have yet, as it will be drawn when it's there.
    pub fn as_drawn(
        &self,
        text: &str,
        name: impl Fn(&FonsoId) -> Option<Arc<str>>,
    ) -> Arc<Written> {
        let here = Here {
            room: self,
            phone: &name,
            asked: RefCell::default(),
        };
        Arc::new(Growing::stored(text, Tags::None, &here).into_written())
    }
}
