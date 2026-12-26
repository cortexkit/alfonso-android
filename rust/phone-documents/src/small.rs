//! The small pictures of a chat: which one comes next, and what stands in its place until then.

use std::collections::HashSet;
use std::sync::Arc;

use phone_merge::{ComputerKey, Millis};

use crate::events::{
    Answer, Chat, FileName, Opening, Own, Picture, PictureKey, Rank, RowId, Shape, Shows, Small,
    Source, Stored, Trouble, Within, WriteId,
};
use crate::folder::{At, Entry, Place, What, small_name};
use crate::kind::Kind;
use crate::limits::{
    AFTER_A_FAILURE, ASK_AGAIN, CALL, SMALL_AT_ONCE, VANISHED, WHOLE_IN_ITS_PLACE,
};
use crate::links::OpenChat;
use crate::machine::{About, Documents};
use crate::opening::{Load, LoadId};
use crate::reply::{self, Refusal, is_checksum};
use crate::turn::Turn;

/// How far a small picture is. Without one, it waits for its turn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SmallState {
    Asking,
    Writing(WriteId),
    There(Stored),
    /// The computer can't make it smaller, and the whole one waits for its turn.
    WantsWhole,
    LoadsWhole(LoadId),
    /// The whole one is too large to come by itself. It has so many bytes.
    Large(u64),
    /// The computer can't make one. It isn't asked again in this chat.
    NotThere,
    /// Nobody knows. It's asked again then, and as soon as the computer comes back.
    Unknown(Millis),
}

impl OpenChat {
    /// The form of the places on the screen is settled when they come there, and forgotten when they leave.
    pub fn keep_the_shapes(&mut self) {
        let mut shapes = std::collections::HashMap::new();
        for row in self.rows.iter().filter(|row| row.on_screen) {
            for picture in row.pictures.iter() {
                let place = (Arc::clone(&row.id), picture.key.clone());
                let shape = self.shapes.get(&place).copied();
                let shape = shape.unwrap_or_else(|| self.known_shape(picture));
                shapes.insert(place, shape);
            }
        }
        self.shapes = shapes;
    }

    fn known_shape(&self, picture: &Picture) -> Shape {
        let size = picture.size.or(self.sizes.get(&picture.key).copied());
        match size {
            Some((width, height)) if width > 0 && height > 0 => Shape::Of(width, height),
            _ => Shape::Square,
        }
    }

    /// The finished files that its rows show.
    pub fn holds(&self, held: &mut HashSet<FileName>) {
        for key in self.rows.iter().flat_map(|row| row.pictures.iter()) {
            if let Some(SmallState::There(Stored::Folder(file))) = self.small.get(&key.key) {
                held.insert(Arc::clone(file));
            }
        }
    }

    /// These files are gone, so what shows them has to be asked for again.
    pub fn files_are_gone(&mut self, names: &[FileName]) {
        let is_gone = |small: &SmallState| matches!(small, SmallState::There(Stored::Folder(file)) if names.contains(file));
        let gone: Vec<_> = (self.small.iter())
            .filter(|(_, small)| is_gone(small))
            .map(|(key, _)| key.clone())
            .collect();
        for key in gone {
            self.small.remove(&key);
            self.picture_changed(&key);
        }
    }

    /// Somebody wanted to show this file and couldn't. If that goes on, the storage is the reason, and loading it over and
    /// over helps nobody.
    pub fn file_has_vanished(&mut self, name: &FileName, turn: &mut Turn) {
        let times = self.vanished.entry(Arc::clone(name)).or_default();
        *times += 1;
        if *times <= VANISHED {
            return;
        }
        let until = turn.after(ASK_AGAIN);
        let shown = SmallState::There(Stored::Folder(Arc::clone(name)));
        let keys: Vec<_> = (self.small.iter())
            .filter(|(_, small)| **small == shown)
            .map(|(key, _)| key.clone())
            .collect();
        for key in keys {
            self.small.insert(key.clone(), SmallState::Unknown(until));
            self.picture_changed(&key);
        }
    }

    /// The pictures of the near rows, the nearest first, each with whether its row is on the screen.
    fn near_pictures(&self) -> Vec<(Picture, bool)> {
        let mut seen = HashSet::new();
        let mut near = Vec::new();
        for row in &self.rows {
            for picture in row.pictures.iter() {
                if seen.insert(&picture.key) {
                    near.push((picture.clone(), row.on_screen));
                }
            }
        }
        near
    }
}

impl Documents {
    /// What the place of this picture shows in this row of a chat.
    pub fn small(&self, chat: &Chat, row: &RowId, picture: &Picture) -> Small {
        let open = self.chats.get(chat);
        let settled = open.and_then(|open| {
            let place = (Arc::clone(row), picture.key.clone());
            open.shapes.get(&place).copied()
        });
        let shape = settled.unwrap_or_else(|| match open {
            Some(open) => open.known_shape(picture),
            None => OpenChat::default().known_shape(picture),
        });
        let state = open.and_then(|open| open.small.get(&picture.key));
        let shows = match state {
            Some(SmallState::There(file)) => Shows::Picture(file.clone()),
            Some(SmallState::Large(bytes)) => Shows::Large(*bytes),
            Some(SmallState::NotThere) => Shows::NotThere,
            _ => Shows::Nothing,
        };
        Small {
            shape,
            shows,
            video: open.and_then(|open| open.videos.get(&picture.key).cloned()),
        }
    }

    /// Whatever is on the phone already is shown at once, without a question to anybody.
    pub(crate) fn show_what_is_there(&mut self) {
        for chat in self.chats.keys().cloned().collect::<Vec<_>>() {
            for (picture, _) in self.chats[&chat].near_pictures() {
                let key = &picture.key;
                let state = self.chats[&chat].small.get(key);
                let is_open = matches!(
                    state,
                    None | Some(
                        SmallState::Unknown(_)
                            | SmallState::Large(_)
                            | SmallState::WantsWhole
                            | SmallState::NotThere
                    )
                );
                if is_open && let Some(file) = self.on_the_phone(&chat, key) {
                    self.small_is(&chat, key, SmallState::There(file));
                }
                let shown = self.chats[&chat].small.get(key);
                if let Some(SmallState::There(Stored::Folder(file))) = shown {
                    self.shown_in_a_row(&Arc::clone(file));
                }
            }
        }
    }

    fn on_the_phone(&mut self, chat: &Chat, key: &PictureKey) -> Option<Stored> {
        if let PictureKey::Checksum(sha256) = key
            && let Some(own) = self.own.get(sha256)
        {
            return Some(Stored::Own(Arc::clone(&own.path)));
        }
        let name = small_name(key);
        if let Some(What::Small { size, video }) = self.folder.get(&name).map(|entry| &entry.what) {
            if let Some(open) = self.chats.get_mut(chat) {
                open.sizes.insert(key.clone(), *size);
                open.videos
                    .extend(video.clone().map(|video| (key.clone(), video)));
            }
            return Some(Stored::Folder(name));
        }
        // One that a tap or its place has loaded as a whole.
        let PictureKey::Sent { artifact, .. } = key else {
            return None;
        };
        let (name, _) = self.folder.of_artifact(artifact)?;
        let (file, facts) = self.has(&name)?;
        match facts.kind("", None, false) {
            Kind::Picture { width, height, .. } => {
                let open = self.chats.get_mut(chat)?;
                open.sizes.entry(key.clone()).or_insert((width, height));
                Some(file)
            }
            _ => None,
        }
    }

    pub(crate) fn own_are(&mut self, own: Vec<Own>) {
        let own = own.into_iter().filter(|own| is_checksum(&own.sha256));
        self.own = own.map(|own| (Arc::clone(&own.sha256), own)).collect();
        let is_gone = |file: &Stored| match file {
            Stored::Own(path) => !self.own.values().any(|own| own.path == *path),
            Stored::Folder(_) | Stored::Memory => false,
        };
        for open in self.chats.values_mut() {
            let gone: Vec<_> = (open.small.iter())
                .filter(|(_, small)| matches!(small, SmallState::There(file) if is_gone(file)))
                .map(|(key, _)| key.clone())
                .collect();
            for key in gone {
                open.small.remove(&key);
                open.picture_changed(&key);
            }
        }
        let pages: Vec<_> = (self.loads.iter())
            .filter(|(_, load)| {
                load.end()
                    .is_some_and(|end| end.is_ok_and(|(file, _)| is_gone(&file)))
            })
            .map(|(id, _)| *id)
            .collect();
        for id in pages {
            self.with_load(id, |documents, load| documents.has_vanished(id, load));
        }
        self.show_what_is_there();
    }

    fn small_is(&mut self, chat: &Chat, key: &PictureKey, state: SmallState) {
        if let Some(open) = self.chats.get_mut(chat) {
            let is_seen = matches!(
                state,
                SmallState::There(_) | SmallState::NotThere | SmallState::Large(_)
            );
            open.small.insert(key.clone(), state);
            if is_seen {
                open.picture_changed(key);
            }
        }
    }

    /// Gives the free places at each computer to the pictures that wait, the nearest first. The list is looked through
    /// anew each time, so one whose row has gone away doesn't wait any more.
    pub(crate) fn ask_for_small(&mut self) {
        // A whole one that is on the phone already has its end as soon as it's asked for. Nothing else would ever say so.
        loop {
            self.take_the_whole_ones();
            if !self.ask_for_the_next() {
                return;
            }
        }
    }

    /// Says whether a load has begun that is at its end already.
    fn ask_for_the_next(&mut self) -> bool {
        let mut has_ended = false;
        for chat in self.chats.keys().cloned().collect::<Vec<_>>() {
            for (picture, on_screen) in self.chats[&chat].near_pictures() {
                let key = &picture.key;
                let state = self.chats[&chat].small.get(key).cloned();
                let is_due = match &state {
                    None | Some(SmallState::WantsWhole) => true,
                    Some(SmallState::Unknown(until)) => on_screen && self.turn.has_come(*until),
                    _ => false,
                };
                if !is_due || self.is_being_kept(&small_name(key)) {
                    continue;
                }
                if let Some(file) = self.on_the_phone(&chat, key) {
                    self.small_is(&chat, key, SmallState::There(file));
                    continue;
                }
                if !is_good(key) {
                    self.small_is(&chat, key, SmallState::NotThere);
                    continue;
                }
                if !self.answers(&chat.computer) || self.small_at(&chat.computer) >= SMALL_AT_ONCE {
                    continue;
                }
                match (state, key) {
                    (Some(SmallState::WantsWhole), PictureKey::Sent { artifact, .. }) => {
                        let id = LoadId::Small(self.turn.number());
                        let opening = Opening {
                            source: Source::Artifact {
                                computer: chat.computer.clone(),
                                id: Arc::clone(artifact),
                            },
                            name: None,
                            mime: None,
                            line: None,
                            within: Within::Elsewhere,
                            artifact_is_page: None,
                        };
                        let load = Load::for_a_place(opening, WHOLE_IN_ITS_PLACE);
                        self.loads.insert(id, load);
                        self.small_is(&chat, key, SmallState::LoadsWhole(id));
                        self.drive_loads();
                        has_ended |= self.loads.get(&id).is_some_and(|load| load.end().is_some());
                    }
                    _ => {
                        let call = reply::small(&chat, key);
                        let about = About::Small(chat.clone(), key.clone());
                        self.ask(&chat.computer, call, CALL, Rank::Small, about);
                        self.small_is(&chat, key, SmallState::Asking);
                    }
                }
            }
        }
        has_ended
    }

    /// How many small pictures are coming from this computer.
    fn small_at(&self, computer: &ComputerKey) -> usize {
        let whole = (self.chats.iter())
            .filter(|(chat, _)| chat.computer == *computer)
            .flat_map(|(_, open)| open.small.values())
            .filter(|small| matches!(small, SmallState::LoadsWhole(_)))
            .count();
        whole + self.asks_at(computer, |about| matches!(about, About::Small(..)))
    }

    /// Puts whole pictures that have come into their places.
    fn take_the_whole_ones(&mut self) {
        let ended: Vec<_> = (self.loads.iter())
            .filter(|(id, _)| matches!(id, LoadId::Small(_)))
            .filter_map(|(id, load)| Some((*id, load.end()?)))
            .collect();
        for (id, end) in ended {
            let state = match end {
                Ok((file, Kind::Picture { .. })) => SmallState::There(file),
                Ok(_) => SmallState::NotThere,
                Err((Trouble::TooLarge, Some(bytes))) => SmallState::Large(bytes),
                Err((Trouble::NotReachable, _)) => {
                    SmallState::Unknown(self.turn.after(AFTER_A_FAILURE))
                }
                Err((Trouble::NotStored, _)) => SmallState::Unknown(self.turn.after(ASK_AGAIN)),
                Err(_) => SmallState::NotThere,
            };
            // One that still grows has no name that lasts, and its file goes with the load.
            let is_kept = match &state {
                SmallState::There(Stored::Folder(file)) => self.folder.get(file).is_some(),
                _ => true,
            };
            let places: Vec<_> = (self.chats.iter())
                .flat_map(|(chat, open)| {
                    let small = open.small.iter();
                    let here = small.filter(|(_, small)| **small == SmallState::LoadsWhole(id));
                    here.map(|(key, _)| (chat.clone(), key.clone()))
                })
                .collect();
            for (chat, key) in places {
                if is_kept {
                    self.small_is(&chat, &key, state.clone());
                    // Its size comes from there.
                    let _ = self.on_the_phone(&chat, &key);
                } else {
                    self.small_is(&chat, &key, SmallState::NotThere);
                }
            }
            self.close_load(id);
        }
    }

    pub(crate) fn small_answered(
        &mut self,
        chat: &Chat,
        key: PictureKey,
        answer: Option<Answer>,
        session_is_over: bool,
    ) {
        if session_is_over {
            if let Some(open) = self.chats.get_mut(chat) {
                open.small.remove(&key);
            }
            return;
        }
        let made = match answer {
            Some(Answer::Body(body)) => reply::read_small(&body),
            Some(Answer::Refused(code)) => {
                let state = match reply::refusal(&code) {
                    Refusal::NotNow => SmallState::Unknown(self.turn.after(AFTER_A_FAILURE)),
                    // Not every computer makes pictures smaller that a Fonso has sent. Then it's the picture itself,
                    // because most of them are small enough.
                    _ if code == "media_not_image" => self.whole_instead(chat, &key),
                    _ => SmallState::NotThere,
                };
                return self.small_is(chat, &key, state);
            }
            None => None,
        };
        let Some(made) = made else {
            let state = SmallState::Unknown(self.turn.after(AFTER_A_FAILURE));
            return self.small_is(chat, &key, state);
        };
        if let Some(open) = self.chats.get_mut(chat) {
            open.sizes.insert(key.clone(), made.size);
            open.videos
                .extend(made.video.clone().map(|video| (key.clone(), video)));
        }
        let Some(bytes) = made.bytes else {
            return self.small_is(chat, &key, SmallState::NotThere);
        };
        let place = Place {
            computer: chat.computer.as_str().to_owned(),
            at: At::Chat,
        };
        let what = What::Small {
            size: made.size,
            video: made.video,
        };
        let entry = Entry::new(bytes.len() as u64, place, what);
        self.make_room(entry.bytes);
        let file = self.unfinished();
        let write = self.write(&file, 0, bytes, Some((small_name(&key), entry)));
        self.small_is(chat, &key, SmallState::Writing(write));
    }

    /// What comes in place of a small one that can't be made.
    fn whole_instead(&self, chat: &Chat, key: &PictureKey) -> SmallState {
        let near = self.chats.get(chat).map(OpenChat::near_pictures);
        let picture = near.into_iter().flatten().find(|(one, _)| one.key == *key);
        match (key, picture) {
            (PictureKey::Sent { .. }, Some((picture, _))) if !picture.is_video => {
                match picture.bytes {
                    Some(bytes) if bytes > WHOLE_IN_ITS_PLACE => SmallState::Large(bytes),
                    _ => SmallState::WantsWhole,
                }
            }
            // Its row has gone away. Should it come back, the computer says the same once more.
            (PictureKey::Sent { .. }, None) => SmallState::Unknown(self.turn.now.steady),
            _ => SmallState::NotThere,
        }
    }

    pub(crate) fn small_stored(&mut self, write: WriteId, is_there: bool) {
        let places: Vec<_> = (self.chats.iter())
            .flat_map(|(chat, open)| {
                let small = open.small.iter();
                let here = small.filter(|(_, small)| **small == SmallState::Writing(write));
                here.map(|(key, _)| (chat.clone(), key.clone()))
            })
            .collect();
        for (chat, key) in places {
            let state = if is_there {
                SmallState::There(Stored::Folder(small_name(&key)))
            } else {
                SmallState::Unknown(self.turn.after(ASK_AGAIN))
            };
            self.small_is(&chat, &key, state);
        }
    }
}

/// Whether a computer can know it at all.
fn is_good(key: &PictureKey) -> bool {
    match key {
        PictureKey::Checksum(sha256) => is_checksum(sha256),
        PictureKey::Sent { artifact, .. } => phone_words::is_id(artifact, "art_"),
    }
}
