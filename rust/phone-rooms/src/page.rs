//! From the held events to the rows of the page. What was decided when an event came isn't decided again here; only names,
//! agreements and the ends of groups are looked up.

use std::sync::Arc;

use phone_merge::FonsoId;

use crate::{
    event::{Address, By, Event, Post, What},
    room::{Held, Room},
    rows::{
        Agreement, Answered, Answers, Author, Happened, Names, Page, PostRow, Row, RowKey, Shown,
        Who,
    },
    text::Words,
};

/// So many names of a line are given, and the others are counted. A room can have hundreds of members, and all of them come
/// in its first minute.
const NAMES: usize = 8;

/// The names that the phone has for the Fonsos.
type Phone<'a> = &'a dyn Fn(&FonsoId) -> Option<Arc<str>>;

impl Room {
    /// The page as it is now. `name` gives the phone's name for a Fonso, if it has one.
    ///
    /// It's cheap: nothing is read again, and no text of a post is copied. Make it once for everything that has come since
    /// the last one, and [`phone_merge::changes`] says what is new, changed and gone.
    pub fn page(&self, name: impl Fn(&FonsoId) -> Option<Arc<str>>) -> Page {
        let phone: Phone<'_> = &name;
        let rows = self.rows(phone);
        let newest = self.spans.newest().unwrap_or(0);
        let told = self.told.unwrap_or(0);
        let is_whole = told == 0 || (self.spans.begins_at_the_beginning() && told <= newest);
        Page {
            title: self.about.title.clone(),
            kind: self.about.kind,
            state: self.about.state,
            fault: self.about.fault,
            hub: self.hub,
            person: self.roster.person().cloned(),
            can_post: self.can_post,
            is_empty: self.was_read && rows.is_empty() && is_whole,
            is_behind: self.is_behind(),
            rows,
        }
    }

    fn rows(&self, phone: Phone<'_>) -> Vec<Row> {
        self.forget_posts();
        let mut rows: Vec<Row> = Vec::with_capacity(self.events.len() + 2);
        // The place of the line that the next event may join, with everybody whom it names.
        let mut open_line: Option<(usize, Vec<&By>)> = None;
        let mut gaps = self.spans.gaps().peekable();
        for held in self.events.values().filter(|held| held.event.has_row()) {
            let event = &held.event;
            // Of two gaps with nothing to see between them, the person sees one.
            let mut gap = None;
            while let Some(next) = gaps.next_if(|(_, above)| *above <= event.seq) {
                gap = Some(next);
            }
            rows.extend(gap.map(|gap| self.gap(gap)));
            let is_first_unread = self.new_above == Some(event.seq);
            if is_first_unread {
                rows.push(Row {
                    key: RowKey::New,
                    at: event.at,
                    seq: None,
                    what: Shown::New,
                });
            }
            let begins = held.begins || gap.is_some() || is_first_unread;
            if !begins
                && let Some(last) = rows.last_mut()
                && let Shown::Post(post) = &mut last.what
            {
                post.ends = false;
            }
            if !begins && let Some((index, named)) = &mut open_line {
                let (whom, label) = one_more(event);
                let row = &mut rows[*index];
                row.seq = Some(event.seq);
                if let Shown::Happened(happened) = &mut row.what
                    && let Some(names) = names_of(happened)
                    && !named.iter().any(|by| self.roster.same(by, whom))
                {
                    named.push(whom);
                    if names.first.len() < NAMES {
                        names.first.push(self.author(whom, label, phone));
                    } else {
                        names.others += 1;
                    }
                }
                continue;
            }
            rows.push(Row {
                key: held.key(),
                at: event.at,
                seq: Some(event.seq),
                what: self.shown(held, begins, phone),
            });
            open_line = matches!(
                event.what,
                What::Came | What::Invited { .. } | What::Left | What::Removed
            )
            .then(|| (rows.len() - 1, vec![one_more(event).0]));
        }
        // Below here there may only be events that have no row, and gaps that nobody can see around.
        if let Some(gap) = gaps.last() {
            rows.push(self.gap(gap));
        }
        rows
    }

    fn gap(&self, (below, above): (u64, u64)) -> Row {
        let mut wishes = self.wishes.iter();
        Row {
            key: RowKey::Gap(below),
            at: None,
            seq: None,
            what: Shown::Gap {
                is_coming: wishes.any(|wish| wish.after + 1 < above && below < wish.through),
            },
        }
    }

    fn shown(&self, held: &Held, begins: bool, phone: Phone<'_>) -> Shown {
        let event = &held.event;
        let author = self.author(&event.by, event.label.as_ref(), phone);
        let one = |by: &By, label: Option<&Arc<str>>| Names {
            first: vec![self.author(by, label, phone)],
            others: 0,
        };
        Shown::Happened(match &event.what {
            What::Post(post) => {
                return Shown::Post(Box::new(self.post(held, post, author, begins, phone)));
            }
            What::Came => Happened::Came(one(&event.by, event.label.as_ref())),
            What::Invited { whom, label } => Happened::Invited {
                by: author,
                whom: one(whom, label.as_ref()),
            },
            What::Left => Happened::Left(one(&event.by, event.label.as_ref())),
            What::Removed => Happened::Removed(one(&event.by, event.label.as_ref())),
            What::Began => Happened::Began,
            What::Ended => Happened::Ended(author),
            What::Cancelled => Happened::Cancelled(author),
            What::Agreed { note, .. } => Happened::Agreed(Agreement {
                author,
                note: note.clone(),
                at: event.at,
            }),
            // Events without a row don't come here.
            What::Unreadable { .. } | What::LeftOut => return Shown::Unreadable { author },
        })
    }

    fn post(
        &self,
        held: &Held,
        post: &Post,
        author: Author,
        begins: bool,
        phone: Phone<'_>,
    ) -> PostRow {
        let event = &held.event;
        let (agreed, you_agreed) = self.agreements(event.seq, phone);
        let words = self.words(event, post, phone);
        PostRow {
            seq: event.seq,
            event_id: event.id.clone(),
            send_id: (post.send_id.clone()).filter(|_| event.by == By::Person),
            author,
            begins,
            ends: true,
            written: self.written(event.seq, &words, phone),
            words,
            is_cut: post.is_cut,
            names_you: post.names_person,
            is_urgent: post.is_urgent,
            answers: (post.answers)
                .filter(|_| held.names_answered)
                .map(|seq| Answers {
                    seq,
                    post: self.answered(seq, phone),
                }),
            quotes: post.quotes.clone(),
            unreadable_quotes: post.unreadable_quotes,
            agreed,
            you_agreed,
        }
    }

    /// What a post says that answers this one, and what stands above the field while the person writes it. `name` is as for
    /// [`page`](Self::page).
    pub fn answers(&self, seq: u64, name: impl Fn(&FonsoId) -> Option<Arc<str>>) -> Answers {
        let post = self.answered(seq, &name);
        Answers { seq, post }
    }

    fn answered(&self, seq: u64, phone: Phone<'_>) -> Answered {
        match self.events.get(&seq).map(|held| &held.event) {
            Some(event) => match event.post() {
                Some(post) => Answered::Here {
                    author: self.author(&event.by, event.label.as_ref(), phone),
                    beginning: self.words(event, post, phone).beginning(),
                },
                None => Answered::Gone,
            },
            None if self.spans.gap_around(seq).is_some() => Answered::NotHere,
            None => Answered::Gone,
        }
    }

    fn agreements(&self, post: u64, phone: Phone<'_>) -> (Vec<Agreement>, bool) {
        let numbers = self.agreed.get(&post).into_iter().flatten();
        let mut seen: Vec<&By> = Vec::new();
        let mut all: Vec<Agreement> = Vec::new();
        for event in numbers.filter_map(|seq| Some(&self.events.get(seq)?.event)) {
            let What::Agreed { note, .. } = &event.what else {
                continue;
            };
            match seen.iter().position(|by| self.roster.same(by, &event.by)) {
                // Who agrees once more has perhaps something to add.
                Some(place) => all[place].note = note.clone().or(all[place].note.take()),
                None => {
                    seen.push(&event.by);
                    all.push(Agreement {
                        author: self.author(&event.by, event.label.as_ref(), phone),
                        note: note.clone(),
                        at: event.at,
                    });
                }
            }
        }
        let you_agreed = seen.contains(&&By::Person);
        (all, you_agreed)
    }

    fn words(&self, event: &Event, post: &Post, phone: Phone<'_>) -> Words {
        let By::Member(address) = &event.by else {
            return Words::without_name(&post.words, None);
        };
        let of_phone = self.phones_name(address, phone);
        let names = [
            event.label.as_ref(),
            of_phone.as_ref(),
            self.roster.name(address),
        ];
        Words::without_name(&post.words, names.into_iter().flatten())
    }

    fn phones_name(&self, address: &Address, phone: Phone<'_>) -> Option<Arc<str>> {
        self.roster.fonso(address).and_then(phone)
    }

    /// The name that was written with the event comes first: it stays when its author has left the room or the phone doesn't
    /// know them any more.
    fn author(&self, by: &By, label: Option<&Arc<str>>, phone: Phone<'_>) -> Author {
        let (who, name) = match by {
            By::Person => (Who::You, self.roster.person().cloned()),
            By::Member(address) => (
                Who::Member {
                    fonso: self.roster.fonso(address).cloned(),
                },
                (label.cloned())
                    .or_else(|| self.phones_name(address, phone))
                    .or_else(|| self.roster.name(address).cloned()),
            ),
            By::Room => (Who::Room, None),
            By::Unknown => (Who::Unknown, label.cloned()),
        };
        Author { who, name }
    }
}

/// Whom an event adds to a line that it joins.
fn one_more(event: &Event) -> (&By, Option<&Arc<str>>) {
    match &event.what {
        What::Invited { whom, label } => (whom, label.as_ref()),
        _ => (&event.by, event.label.as_ref()),
    }
}

fn names_of(line: &mut Happened) -> Option<&mut Names> {
    match line {
        Happened::Came(names)
        | Happened::Invited { whom: names, .. }
        | Happened::Left(names)
        | Happened::Removed(names) => Some(names),
        _ => None,
    }
}
