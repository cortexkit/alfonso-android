//! The person shares from other apps: words, links and files, to one or to eight, Fonsos and rooms. They cancel, search, and
//! tap "Send" once more when the sheet has come back.
//!
//! What a Fonso gets is an ordinary letter, so [`writer`](crate::writer) looks after it: it arrives once, with exactly its
//! files, or it stays with the person. Here is what happens before that, and the posts.

use std::collections::{BTreeMap, BTreeSet};

use phone_core::chat_outbox::{FileId, FileTrouble};
use phone_core::{
    Became, CommandId, End, InShare, Kind, Millis, Refused, ShareNumber, ShareTo, Shared, ToShare,
    View,
};

use crate::support::{HOUR, SECOND};
use crate::world::World;
use crate::writer::Form;

/// The sheet over another app.
struct Sheet {
    staged: ShareNumber,
    /// When the first file was staged.
    since: Millis,
    given: Shared,
    note: String,
    /// The words of the message as they have to arrive.
    text: String,
    /// The files with the commands that have told of them, and their names in the folder.
    files: Vec<(FileId, CommandId, String)>,
    to: Vec<ShareTo>,
    /// The last "Send".
    sent_with: Option<CommandId>,
}

/// A post that a share became.
struct Post {
    words: String,
    sent_with: CommandId,
}

#[derive(Default)]
pub struct Sharer {
    sheet: Option<Sheet>,
    posts: BTreeMap<String, Post>,
    last: u64,
}

/// The id of the message to the target in this place.
pub fn id_in(staged: ShareNumber, place: usize) -> String {
    format!("{staged:016x}-s{place}")
}

impl World {
    fn is_done(&self, command: CommandId) -> bool {
        self.screens.ends.get(&command) == Some(&End::Done)
    }

    /// The person does the next thing with the sheet, or shares something new.
    pub fn shares_something(&mut self) {
        let Some(sheet) = &self.sharer.sheet else {
            return self.opens_a_sheet();
        };
        let Some(sent_with) = sheet.sent_with else {
            return match self.random.below(8) {
                0 => {
                    let words = ["", "Name", "1", "studio", "nobody"];
                    let query = self.random.one_of(&words).to_owned();
                    self.show(View::Share { query });
                }
                1 => self.cancels(),
                _ => self.taps_send(false),
            };
        };
        match self.screens.ends.get(&sent_with) {
            Some(End::Done) if self.random.once_in(4) => {
                self.saw("sent twice");
                self.taps_send(true);
            }
            Some(End::Done) => {
                self.sharer.sheet = None;
                self.show(View::Home);
            }
            // Its files have lain there for more than a day.
            Some(End::Refused(Refused::Files(FileTrouble::NotOnThisDevice))) => self.cancels(),
            Some(End::Refused(_)) => {
                self.saw("a share that was refused");
                self.taps_send(false);
            }
            // The answer is on its way.
            _ => {}
        }
    }

    fn opens_a_sheet(&mut self) {
        // The number is random in the app. Here it only has to be another one than those of the commands.
        self.sharer.last += 1;
        let staged = 0xabcd_0000_0000_0000 + self.sharer.last;
        self.show(View::Share {
            query: String::new(),
        });
        let mut given = Shared::default();
        let mut parts = Vec::new();
        let note = if self.random.once_in(2) {
            let note = self.new_words("Note");
            parts.push(note.clone());
            note
        } else {
            String::new()
        };
        if self.random.once_in(3) {
            let title = self.new_words("Page [1]");
            let address = format!("https://example.org/{}", self.sharer.last);
            parts.push(format!(
                "[{}]({address})",
                title.replace('[', "\\[").replace(']', "\\]")
            ));
            given.texts = vec![title.clone(), address];
            given.title = Some(title);
        }
        if self.random.once_in(2) {
            let text = self.new_words("Quote");
            parts.push(text.clone());
            given.texts.push(text);
        }
        let mut files = Vec::new();
        if parts.is_empty() || self.random.once_in(2) {
            for _ in 0..1 + self.random.below(4) {
                let (size, is_photo) = (self.random.below(200 * 1024), self.random.once_in(2));
                let file = self.copies(size as u64, is_photo);
                given.files.push(file.id.clone());
                let (id, name) = (file.id.clone(), file.stored_as.clone());
                let command = self.command(Kind::Stage { staged, file });
                files.push((id, command, name));
            }
        }
        self.sharer.sheet = Some(Sheet {
            staged,
            since: self.real(),
            given,
            note,
            text: parts.join("\n\n"),
            files,
            to: Vec::new(),
            sent_with: None,
        });
    }

    /// "Cancel", a tap beside the sheet or the back gesture. Now and then Android takes the window away, and nobody says so.
    pub fn cancels(&mut self) {
        let Some(sheet) = self.sharer.sheet.take() else {
            return;
        };
        if self.random.once_in(3) {
            self.saw("a sheet that just went away");
        } else {
            let staged = sheet.staged;
            self.command(Kind::Unstage { staged });
            self.saw("cancelled");
        }
        self.show(View::Home);
    }

    /// `again` is a second tap on something that is sent for all the person knows, or that may be: it's the same share.
    fn taps_send(&mut self, again: bool) {
        let Some(mut sheet) = self.sharer.sheet.take() else {
            return;
        };
        let commands = sheet.files.iter().map(|(_, command, _)| *command);
        let ends: Vec<_> = commands
            .map(|command| self.screens.ends.get(&command))
            .collect();
        if ends.iter().any(Option::is_none) && !again {
            // It's still being copied.
            self.sharer.sheet = Some(sheet);
            return;
        }
        if ends.iter().any(|end| matches!(end, Some(End::Refused(_)))) {
            // "A shared photo couldn't be read."
            self.sharer.sheet = Some(sheet);
            return self.cancels();
        }
        if !again {
            let Some(facts) = self.screens.share.clone() else {
                self.sharer.sheet = Some(sheet);
                return;
            };
            let mut all: Vec<ShareTo> = facts
                .fonsos
                .into_iter()
                .map(|its| ShareTo::Fonso(its.fonso))
                .collect();
            if sheet.files.is_empty() {
                let rooms = facts.rooms.into_iter();
                all.extend(rooms.map(|its| ShareTo::Room {
                    room: its.room,
                    on: its.on,
                }));
            }
            let count = 1 + self.random.below(8);
            sheet.to.clear();
            while sheet.to.len() < count && !all.is_empty() {
                let place = self.random.below(all.len());
                sheet.to.push(all.swap_remove(place));
            }
            if sheet.to.is_empty() {
                self.sharer.sheet = Some(sheet);
                return self.show(View::Share {
                    query: String::new(),
                });
            }
            match sheet.to.len() {
                8 => self.saw("a share for eight"),
                1 => self.saw("a share for one"),
                _ => {}
            }
        }
        let share = ToShare {
            staged: sheet.staged,
            note: sheet.note.clone(),
            given: sheet.given.clone(),
            to: sheet.to.clone(),
        };
        let command = self.command(Kind::Share(Box::new(share)));
        for (place, to) in sheet.to.clone().into_iter().enumerate() {
            let id = id_in(sheet.staged, place);
            // What an earlier tap may have named in this place and nothing has kept.
            self.sharer.posts.remove(&id);
            match to {
                ShareTo::Fonso(fonso) => {
                    let fonsos = &self.writer.fonsos;
                    let to = fonsos.iter().position(|its| its == fonso.as_str());
                    let to = to.expect("the person writes to all of them");
                    let files = sheet
                        .files
                        .iter()
                        .map(|(file, ..)| (file.clone(), FileId::new(format!("{file}-s{place}"))));
                    self.expects(id, (to, sheet.text.clone()), files.collect(), command);
                }
                ShareTo::Room { .. } => {
                    self.saw("a share for a room");
                    let words = sheet.text.clone();
                    let sent_with = command;
                    self.sharer.posts.insert(id, Post { words, sent_with });
                }
            }
        }
        sheet.sent_with = Some(command);
        self.sharer.sheet = Some(sheet);
    }

    /// Android has ended the whole app, and with it everything that Kotlin remembered beside the state of the window. To be said
    /// after the end and before the next core.
    pub fn forgets_the_commands_of_the_sheet(&mut self) {
        let is_of_the_sheet = |kind: &Kind| {
            matches!(
                kind,
                Kind::Stage { .. }
                    | Kind::Unstage { .. }
                    | Kind::Share(_)
                    | Kind::ReadStaged { .. }
            )
        };
        let open = &mut self.screens.open;
        open.retain(|_, command| !is_of_the_sheet(&command.kind));
    }

    /// Only the core is a new one, and Kotlin still has the sheet. The core knows of no window until somebody tells it.
    pub fn asks_a_new_core_about_the_sheet(&mut self) {
        if let Some(Sheet { staged, .. }) = self.sharer.sheet {
            self.command(Kind::ReadStaged { staged });
        }
    }

    /// The window comes back with the number of the share, the note and the chosen targets, and asks what is there.
    pub fn the_sheet_comes_back(&mut self) {
        let Some(sheet) = &self.sharer.sheet else {
            return;
        };
        let staged = sheet.staged;
        self.show(View::Share {
            query: String::new(),
        });
        let read = self.command(Kind::ReadStaged { staged });
        self.run(SECOND);
        let Some(End::Staged(its)) = self.screens.ends.get(&read).cloned() else {
            // The storage refuses everything just now. The person gives up.
            return self.cancels();
        };
        self.saw("the sheet came back");
        let InShare { files, was_sent } = *its;
        let Some(sheet) = &mut self.sharer.sheet else {
            return;
        };
        if was_sent {
            self.saw("the sheet came back and was sent");
            // The person has heard nothing of it, and taps once more.
            return self.taps_send(true);
        }
        sheet.sent_with = None;
        let is_there = |id: &FileId| files.iter().any(|file| file.id == *id);
        let has_all = sheet.files.iter().all(|(id, ..)| is_there(id));
        if has_all {
            // Each has come before the end, also those whose reply hasn't.
            for (_, command, _) in &sheet.files {
                self.screens.ends.entry(*command).or_insert(End::Done);
            }
        } else {
            // One was still being copied, or a day has passed.
            self.cancels();
        }
    }

    // What is looked at

    /// Whatever has just happened: no file is missing that a message or the sheet needs, and "sent" is said only of what is
    /// there.
    pub fn check_the_shares(&mut self) {
        let there = self.outgoing_files();
        for its in self.unarrived() {
            for file in its.files {
                let id = &its.message.id;
                assert!(there.contains(&file.stored_as), "{id} needs {file:?}");
            }
        }
        let Some(sheet) = &self.sharer.sheet else {
            return;
        };
        let Some(sent_with) = sheet.sent_with else {
            let is_young = self.real() - sheet.since < 24 * HOUR;
            for (file, command, name) in &sheet.files {
                let is_there = there.contains(name);
                assert!(
                    is_there || !is_young || !self.is_done(*command),
                    "{file} is gone"
                );
            }
            return;
        };
        let facts = self.screens.share.as_ref();
        let sent = facts.and_then(|facts| facts.sent.as_ref());
        if !self.is_done(sent_with) || !matches!(self.view, View::Share { .. }) {
            return;
        }
        let sent = sent.expect("the sheet says what became of it");
        assert_eq!(sent.staged, sheet.staged);
        let to: Vec<_> = sent.to.iter().map(|(to, _)| to).collect();
        let is_same = |(one, other): (&&ShareTo, &ShareTo)| match (one, other) {
            (ShareTo::Room { room, .. }, ShareTo::Room { room: its, .. }) => room == its,
            (one, other) => **one == *other,
        };
        assert_eq!(to.len(), sheet.to.len());
        assert!(
            to.iter().zip(&sheet.to).all(is_same),
            "{to:?}, {:?}",
            sheet.to
        );
        for (place, (to, became)) in sent.to.iter().enumerate() {
            let id = id_in(sheet.staged, place);
            let has_arrived = match to {
                ShareTo::Fonso(_) => self.has_arrived(&id),
                ShareTo::Room { .. } => self.is_in_a_room(&id),
            };
            assert!(has_arrived || *became != Became::Sent, "{id} isn't sent");
        }
    }

    fn is_in_a_room(&self, id: &str) -> bool {
        let mut posts = self.truth.asked.posts.iter();
        posts.any(|(_, _, its, _)| its == id)
    }

    /// The world has been well for a while: each post of a share that was kept is in its room once, or the person sees it.
    pub fn check_the_posts_of_shares(&self) {
        for (_, _, id, words) in &self.truth.asked.posts {
            let post = &self.sharer.posts[id];
            assert_eq!(*words, post.words);
            let same = |its: &&(usize, String, String, String)| its.2 == *id;
            let count = self.truth.asked.posts.iter().filter(same).count();
            assert_eq!(count, 1, "{id} is there twice");
            let end = self.screens.ends.get(&post.sent_with);
            assert!(!matches!(end, Some(End::Refused(_))), "{id}: {end:?}");
        }
        for (id, post) in &self.sharer.posts {
            let waits = &self.screens.rooms.posts;
            let is_known = self.is_in_a_room(id) || waits.iter().any(|its| its.id.as_str() == id);
            assert!(is_known || !self.is_done(post.sent_with), "{id} is lost");
        }
    }

    /// Notes which files have come to two targets of one share in different forms. Both messages begin
    /// with the same stored bytes, and making the photo smaller for one of them must leave the other as it is.
    pub fn notes_the_forms_of_shared_files(&mut self) {
        let mut shared = BTreeMap::<String, BTreeSet<Form>>::new();
        for (file, form) in self.forms_of_files() {
            if let Some((staged, _)) = file.as_str().split_once("-s") {
                shared.entry(staged.to_owned()).or_default().insert(form);
            }
        }
        for forms in shared.values() {
            if forms.contains(&Form::Whole) && forms.contains(&Form::Smaller) {
                self.saw("a file whole for one and smaller for another");
            }
            if forms.contains(&Form::Whole) && forms.contains(&Form::Path) {
                self.saw("a file whole for one and in the project of another");
            }
        }
    }

    /// The sheet that is open, if there is one, stays as it is, and nobody comes back to it.
    pub fn forgets_the_sheet(&mut self) {
        self.sharer.sheet = None;
    }
}
