//! Who can be called with an `@` in a post, and whom the words in a field call.
//!
//! The computer that takes a post finds the mentions in it by itself, and wakes those whom it finds. So what is said here before a post
//! goes has to follow the computer's rule sign for sign, or somebody would be promised to be woken who isn't.

use std::{collections::BTreeSet, sync::Arc};

use phone_merge::FonsoId;
use unicode_normalization::char::is_combining_mark;

use crate::{answer::Member, room::Room, written::EVERYBODY};

type Phone<'a> = &'a dyn Fn(&FonsoId) -> Option<Arc<str>>;

/// Somebody whom a post in the room can call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mentionable {
    /// The name that stands behind the `@`. Another one wouldn't reach them.
    pub name: Arc<str>,
    /// The Fonso, if the room says which one it is.
    pub fonso: Option<FonsoId>,
}

/// Whom the words in the field of a room address.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Addresses {
    /// Nobody. They read it when they next look.
    #[default]
    Nobody,
    /// One or several of the members.
    Members,
    /// Everybody, by `@all`.
    Everybody,
}

/// Neither a letter outside of the first 65,536 signs nor half of one counts. The computer looks at a text in units of 16 bits, and there
/// it's two of them, neither of which is a letter.
fn is_in_one_unit(sign: char) -> bool {
    sign.len_utf16() == 1
}

/// A letter, a digit or `_`. An `@` right behind one belongs to a word, as in an address of email.
fn is_of_a_word(sign: char) -> bool {
    // Rust takes letters in a circle for letters, unlike the Unicode category that the rule names.
    let is_circled = ('\u{24B6}'..='\u{24E9}').contains(&sign);
    let is_letter = sign.is_alphanumeric() && !is_circled && !is_combining_mark(sign);
    is_in_one_unit(sign) && (is_letter || sign == '_')
}

/// What would make another name of a name that it stands behind.
fn goes_on(sign: char) -> bool {
    is_of_a_word(sign) || sign == '-' || (is_in_one_unit(sign) && is_combining_mark(sign))
}

fn is_one_word(name: &str) -> bool {
    !name.is_empty() && name.chars().all(goes_on)
}

/// Whether the text calls this name. `places` is where each `@` stands.
fn calls(text: &str, places: &[usize], name: &str) -> bool {
    !name.is_empty()
        && places.iter().any(|at| {
            let behind = &text.as_bytes()[at + 1..];
            // The end of a name that is there letter by letter is the end of a letter in the text, too.
            behind.len() >= name.len()
                && behind[..name.len()].eq_ignore_ascii_case(name.as_bytes())
                && !text[at + 1 + name.len()..].starts_with(goes_on)
                && !text[..*at].ends_with(is_of_a_word)
        })
}

impl Room {
    /// The name by which a post calls this member. `None` for the person, who needs no word from themselves, and for somebody without a
    /// name that could be found in a text.
    ///
    /// The computer knows a Fonso by the name that its own list has. A room can still have an older one, and that would reach nobody. So
    /// the room's name counts only for somebody whom no list names.
    fn called(&self, member: &Member, phone: Phone<'_>) -> Option<Arc<str>> {
        let address = &member.address;
        if address.is_the_persons() {
            return None;
        }
        let listed = address.fonso.as_ref().and_then(phone);
        listed.filter(|name| !name.is_empty()).or_else(|| {
            let name = member.name.as_ref()?;
            is_one_word(name).then(|| name.clone())
        })
    }

    /// Whom a post can call, each name once and in the order of the alphabet. `name` gives the phone's name for a Fonso, if it has one.
    ///
    /// Until the room was read, they are those whom the kept copy knows.
    pub fn mentionable(&self, name: impl Fn(&FonsoId) -> Option<Arc<str>>) -> Vec<Mentionable> {
        let mut all: Vec<(String, Mentionable)> = (self.roster.members.iter())
            .filter_map(|member| {
                let name = self.called(member, &name)?;
                let fonso = member.address.fonso.clone();
                Some((name.to_lowercase(), Mentionable { name, fonso }))
            })
            // It would be read as everybody.
            .filter(|(key, _)| key != EVERYBODY)
            .collect();
        all.sort_by(|(one, _), (other, _)| one.cmp(other));
        let mut seen = BTreeSet::new();
        all.retain(|(key, _)| seen.insert(key.clone()));
        all.into_iter().map(|(_, one)| one).collect()
    }

    /// Whom these words address. An `@` in front of a name does, with the same letters, large or small. What stands around it decides whether
    /// it's this name: `@all,` calls everybody, and `x@all`, `@all-hands` and `@allison` don't.
    ///
    /// It costs nothing worth counting for a text without an `@`.
    pub fn addresses(&self, text: &str, name: impl Fn(&FonsoId) -> Option<Arc<str>>) -> Addresses {
        let places: Vec<usize> = text.match_indices('@').map(|(at, _)| at).collect();
        if places.is_empty() {
            return Addresses::Nobody;
        }
        if calls(text, &places, EVERYBODY) {
            return Addresses::Everybody;
        }
        let mut names = (self.roster.members.iter()).filter_map(|one| self.called(one, &name));
        if names.any(|name| calls(text, &places, &name)) {
            Addresses::Members
        } else {
            Addresses::Nobody
        }
    }
}
