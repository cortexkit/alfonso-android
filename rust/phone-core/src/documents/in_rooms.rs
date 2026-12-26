//! The links in the posts of a room: files, artifacts and questions that a post names.
//!
//! It goes as in a chat. The screen says which rows are near ([`OnRoom::Near`](crate::OnRoom::Near)), the documents ask whether what these
//! posts name is there, and until a computer has said so, a link is only words. A room can have hundreds of posts, and nobody is
//! asked about one that isn't near.
//!
//! **One thing is different: each post has its own author.** A path is a file only at the computer on which its author works, and two posts
//! that stand below each other can come from two computers. So the screen hears of the links by the row, and with each row where its links
//! stand ([`PostLinks::from`]).
//!
//! | The post | A file | An artifact |
//! |---|---|---|
//! | names the computer on which it was written, and that one is paired | is asked for there | is looked for there first, and then at the others |
//! | names one that isn't paired | is in [`PostLinks::not_paired`] | is looked for at the computer that the room is read from, and then at the others |
//! | names none, and is from a Fonso whose chat is on a paired computer now | is asked for there, as for a link on a board | as above, there first |
//! | is anybody else's: of a Fonso that is elsewhere, of the person, of the room | stays words | as in the second line |
//!
//! Where a file stays words, nothing says why: its name is in the post, and more isn't known.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use phone_documents::{Chat, Link, Opens, Row, RowId, Target};
use phone_rooms::RowKey;
use phone_views::{ChatOf, ComputerKey, FonsoId, PostNear, RoomId};

use super::{LinkIn, RowShows, links};
use crate::clock::Time;
use crate::kotlin::{Batch, Content, View};
use crate::meeting::Meeting;
use crate::work::Work;

/// What links in the posts of a room open now. Only posts of which that is new or different are in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoomLinks {
    /// The posts, each with all of its links that open something.
    pub posts: Vec<PostLinks>,
}

/// What the links of one post open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostLinks {
    /// The row of the post.
    pub row: RowKey,
    /// Where these links stand, for [`OpenDocument::Linked`](crate::OpenDocument::Linked) when one is tapped. Two posts of a room can
    /// have different ones.
    pub from: LinkIn,
    /// Each target with what a tap on it opens. **A link that isn't in it is only words.** It takes the place of what was said of this post
    /// before. A link to the web isn't in it either, and always opens.
    pub links: Vec<(Target, Opens)>,
    /// The files of this post that are on a computer with which this phone isn't paired. Nobody can be asked whether they're there, and the
    /// link says that its computer isn't paired. Empty when that isn't certain.
    pub not_paired: Vec<Target>,
}

impl PostLinks {
    fn is_empty(&self) -> bool {
        self.links.is_empty() && self.not_paired.is_empty()
    }
}

/// A post as the documents were asked about it.
struct Asked {
    row: RowKey,
    from: LinkIn,
    links: Arc<[Link]>,
    not_paired: Vec<Target>,
}

/// The links of the room that is shown.
#[derive(Default)]
pub(crate) struct InTheRoom {
    room: Option<RoomId>,
    /// The rows on the screen, and those up to a screen away, the nearest first.
    on_screen: Vec<RowKey>,
    beside: Vec<RowKey>,
    /// The rows or their authors may be others than when the documents were asked.
    is_due: bool,
    /// Under which names the documents have rows of this room, see [`place_of`].
    places: Vec<Chat>,
    /// Those of a room that was shown before. The documents haven't heard yet that nobody looks at them any more.
    left: Vec<Chat>,
    asked: BTreeMap<RowId, Asked>,
    /// What the screen has heard of each post.
    shown: BTreeMap<RowKey, PostLinks>,
    news: BTreeSet<RowKey>,
}

/// The name under which the documents have the posts of a room whose links are asked for at this computer.
///
/// It isn't the chat of the author. That one can be open at the same time with rows of its own, and one question to a computer is
/// enough for the posts of all Fonsos there. No program has an empty name, so it's never the name of a chat.
fn place_of(room: &RoomId, computer: &ComputerKey) -> Chat {
    Chat {
        computer: computer.clone(),
        harness: "".into(),
        session: room.as_str().into(),
    }
}

/// The chat in which this Fonso is now, by the phone's lists.
fn chat_now(meeting: &Meeting, fonso: &FonsoId) -> Option<Chat> {
    match meeting.chat_of(fonso).chat {
        ChatOf::At {
            computer,
            harness,
            session,
        } => Some(Chat {
            computer,
            harness: harness.into(),
            session: session.into(),
        }),
        ChatOf::Moving | ChatOf::OutOfReach | ChatOf::Archived | ChatOf::Unknown => None,
    }
}

/// The chat whose computer has the files that a post names, and whose session may read them.
///
/// Where the post says on which computer it was written, only that one counts, also when its author has moved since. Otherwise it's the
/// computer that has the author now. A Fonso that has moved then has the same path asked for at another computer, where it mostly isn't.
fn chat_of_the_author(meeting: &Meeting, post: &PostNear) -> Option<Chat> {
    let now = post.author.and_then(|fonso| chat_now(meeting, fonso));
    let Some(then) = post.written_in else {
        return now;
    };
    let computer = meeting.computer_with_machine(then.machine)?;
    // While the author is still there, its session of today may read what an earlier one could, and that one may be gone.
    let still_there = now.filter(|now| now.computer == computer);
    Some(still_there.unwrap_or_else(|| Chat {
        computer,
        harness: then.harness.into(),
        session: then.session.into(),
    }))
}

impl InTheRoom {
    /// These rows of the room are near now, always the whole lists.
    pub fn are(&mut self, on_screen: Vec<RowKey>, beside: Vec<RowKey>) {
        (self.on_screen, self.beside) = (on_screen, beside);
        self.is_due = true;
    }

    /// The screen gets rows of the room. With all of them (`is_whole`) it has forgotten what it has heard of the links.
    pub fn takes_a_batch(&mut self, is_whole: bool) {
        self.is_due = true;
        if is_whole {
            self.shown.clear();
            self.news.clear();
        }
    }

    /// The rows for the documents, by the place at which they are asked for.
    fn finds(&mut self, meeting: &Meeting) -> Vec<(Chat, Vec<Row>)> {
        self.is_due = false;
        self.asked.clear();
        let mut found: Vec<(Chat, Vec<Row>)> = Vec::new();
        let Some(room) = &self.room else {
            return found;
        };
        let mut nobody_to_ask = Vec::new();
        for (keys, on_screen) in [(&self.on_screen, true), (&self.beside, false)] {
            for post in meeting.posts_in(room, keys) {
                let (key, words) = (post.row, post.words);
                let chat = chat_of_the_author(meeting, &post);
                let computer = match &chat {
                    Some(chat) => Some(&chat.computer),
                    None => meeting.computer_of_room(room),
                };
                let targets = words.targets().into_iter();
                let (files, others): (Vec<_>, Vec<_>) =
                    targets.partition(|its| matches!(its, Target::File { .. }));
                let is_elsewhere = (post.written_in)
                    .is_some_and(|its| meeting.is_machine_paired(its.machine) == Some(false));
                let not_paired: Vec<Target> = match is_elsewhere {
                    true => links::to_ask(files.iter().copied(), &[])
                        .into_iter()
                        .map(|link| link.target)
                        .collect(),
                    false => Vec::new(),
                };
                let files = files.into_iter().filter(|_| chat.is_some());
                let links: Arc<[Link]> = links::to_ask(others.into_iter().chain(files), &[]).into();
                let Some(computer) = computer.filter(|_| !links.is_empty()) else {
                    // Its Fonso can have gone where nobody can be asked, and what the screen has heard of the post is over then.
                    nobody_to_ask.push(PostLinks {
                        row: key.clone(),
                        from: LinkIn::Elsewhere,
                        links: Vec::new(),
                        not_paired,
                    });
                    continue;
                };
                let id: RowId = format!("{key:?}").into();
                // A post can name its author without the session. Then the file is there, and nobody can say who may read it as a page.
                let has_session =
                    |chat: &Chat| !(chat.harness.is_empty() || chat.session.is_empty());
                let within = chat.clone().filter(has_session);
                let asked = Asked {
                    row: key.clone(),
                    from: within.map_or(LinkIn::Elsewhere, LinkIn::Chat),
                    links: links.clone(),
                    not_paired,
                };
                let row = Row {
                    id: id.clone(),
                    on_screen,
                    links,
                    pictures: Arc::default(),
                };
                self.asked.insert(id, asked);
                let place = place_of(room, computer);
                match found.iter_mut().find(|(its, _)| *its == place) {
                    Some((_, rows)) => rows.push(row),
                    None => found.push((place, vec![row])),
                }
            }
        }
        for now in nobody_to_ask {
            self.is_now(now);
        }
        found
    }

    /// The links of these posts open this now.
    fn look(&mut self, rows: Vec<RowShows>) {
        for RowShows {
            id, links: said, ..
        } in rows
        {
            let Some(asked) = self.asked.get(&id) else {
                continue;
            };
            let links = links::opened(&asked.links, said);
            let now = PostLinks {
                row: asked.row.clone(),
                from: asked.from.clone(),
                links: links.filter(|(_, opens)| *opens != Opens::Not).collect(),
                not_paired: asked.not_paired.clone(),
            };
            self.is_now(now);
        }
    }

    /// The screen hears of this post if it's something new.
    fn is_now(&mut self, now: PostLinks) {
        let is_news = match self.shown.get(&now.row) {
            Some(before) => *before != now && !(before.is_empty() && now.is_empty()),
            None => !now.is_empty(),
        };
        if is_news {
            self.news.insert(now.row.clone());
            self.shown.insert(now.row.clone(), now);
        }
    }

    fn take_news(&mut self) -> Option<RoomLinks> {
        let news = std::mem::take(&mut self.news).into_iter();
        let posts: Vec<PostLinks> = news
            .filter_map(|row| self.shown.get(&row).cloned())
            .collect();
        (!posts.is_empty()).then_some(RoomLinks { posts })
    }
}

impl Work {
    /// The person sees these posts of a room. If another page is shown by now, they have gone on.
    pub(crate) fn posts_are_near(
        &mut self,
        room: &RoomId,
        on_screen: Vec<RowKey>,
        beside: Vec<RowKey>,
    ) {
        if matches!(&self.view, View::Room(shown) if shown == room) {
            self.follows_the_shown_room();
            self.papers.in_the_room.are(on_screen, beside);
        }
    }

    /// Begins anew when another room is shown than before, or none.
    fn follows_the_shown_room(&mut self) {
        let shown = match &self.view {
            View::Room(room) => Some(room),
            _ => None,
        };
        let its = &mut self.papers.in_the_room;
        if its.room.as_ref() == shown {
            return;
        }
        let mut left = std::mem::take(&mut its.left);
        left.append(&mut its.places);
        *its = InTheRoom {
            room: shown.cloned(),
            left,
            ..InTheRoom::default()
        };
    }

    /// Tells the documents which links of the shown room are near, if that has changed, and takes what they open. Says whether the
    /// documents have heard something.
    pub(crate) fn links_of_the_room_follow(&mut self, now: Time) -> bool {
        self.follows_the_shown_room();
        let its = &mut self.papers.in_the_room;
        let mut left = std::mem::take(&mut its.left);
        let lists_differ = (self.meeting.as_mut()).is_some_and(Meeting::links_may_differ);
        let has_rows = !(its.on_screen.is_empty() && its.beside.is_empty());
        let mut found = Vec::new();
        if let Some(meeting) = &self.meeting
            && its.room.is_some()
            && (its.is_due || lists_differ && has_rows)
        {
            found = its.finds(meeting);
            let places = found.iter().map(|(place, _)| place.clone()).collect();
            let before = std::mem::replace(&mut its.places, places);
            let is_left = |place: &Chat| !its.places.contains(place);
            left.extend(before.into_iter().filter(is_left));
        }
        let has_said = !(left.is_empty() && found.is_empty());
        for place in left {
            self.papers.documenting.chat_is_left(&place, now.now());
        }
        for (place, rows) in found {
            let shows = self.rows_are_near(place, rows, now);
            self.papers.in_the_room.look(shows);
        }
        for place in self.papers.in_the_room.places.clone() {
            let later = self.papers.documenting.take_rows_of(&place);
            self.papers.in_the_room.look(later);
        }
        has_said
    }

    /// What the links of the shown room open now. They come after the rows in which they stand.
    pub(crate) fn hand_out_the_links_of_the_room(&mut self) {
        // The batches of this turn can have brought posts with links.
        if self.links_of_the_room_follow(self.ran) {
            self.look_at_documents(self.ran);
            self.links_of_the_room_follow(self.ran);
        }
        let its = &mut self.papers.in_the_room;
        if let Some(meeting) = &mut self.meeting
            && let Some(room) = &its.room
            && !its.news.is_empty()
            && let view = View::Room(room.clone())
            && self.shared.has_room(&view)
            && let Some(links) = its.take_news()
        {
            self.shared.tell(Batch {
                view,
                revision: meeting.next_revision_of_a_room(),
                content: Content::RoomLinks(Box::new(links)),
            });
        }
    }
}
