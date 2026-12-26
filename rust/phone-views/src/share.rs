//! To whom something can be shared: the Fonsos and rooms that take a message, for the sheet that lies over another app.
//!
//! It's made of the same lists as the pages, also of those from the disk, so it's there without a network.

use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet},
    sync::Arc,
};

use phone_merge::{ComputerKey, FonsoId, FonsoRow, Location, RoomId};

use crate::{
    computers::{ComputerName, Computers},
    faces::{Face, FaceIn},
    facts::{Facts, MoveTo},
    input::Reach,
    said::Said,
    views::{Views, computers_of},
};

/// A Fonso that takes a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShareFonso {
    /// The Fonso.
    pub fonso: FonsoId,
    /// Its name.
    pub name: Arc<str>,
    /// The short word beside its name.
    pub tag: Option<Arc<str>>,
    /// Its picture, the one of the home page, and its color.
    pub face: Face,
    /// The computer it's on. `None` while only one is paired, because there is nothing to tell apart.
    pub computer: Option<Arc<ComputerName>>,
}

/// A room in which the person may post.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShareRoom {
    /// The room.
    pub room: RoomId,
    /// The computer through which it's read and written to.
    pub on: ComputerKey,
    /// Its title, if it has one.
    pub title: Option<Arc<str>>,
    /// The name of that computer. `None` while only one is paired.
    pub computer: Option<Arc<ComputerName>>,
}

/// Everybody to whom something can be shared, those to whom the person has last written first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShareTargets {
    /// The Fonsos.
    pub fonsos: Vec<ShareFonso>,
    /// The rooms. They take words only.
    pub rooms: Vec<ShareRoom>,
}

impl ShareTargets {
    /// Only those that show this text, whatever its case. White space around it doesn't count, and an empty text leaves all.
    pub fn found_by(&self, query: &str) -> Self {
        let query = query.trim().to_lowercase();
        let has = |text: &str| text.to_lowercase().contains(&query);
        let is_on = |computer: &Option<Arc<ComputerName>>| {
            computer.as_ref().is_some_and(|its| has(&its.name))
        };
        let fonsos = self.fonsos.iter();
        let rooms = self.rooms.iter();
        Self {
            fonsos: fonsos
                .filter(|its| has(&its.name) || is_on(&its.computer))
                .cloned()
                .collect(),
            rooms: rooms
                .filter(|its| has(its.title.as_deref().unwrap_or_default()) || is_on(&its.computer))
                .cloned()
                .collect(),
        }
    }
}

impl Views {
    /// Everybody to whom something can be shared now. The lists name those to whom the person has last written, the last one
    /// first. The other Fonsos follow in the order of the dock, and the other rooms with the newest activity first.
    pub fn share_targets(&self, fonsos: &[FonsoId], rooms: &[RoomId]) -> ShareTargets {
        let computers = computers_of(&self.said, &self.known, &self.quiet);
        ShareTargets {
            fonsos: self.share_fonsos(fonsos, &computers),
            rooms: self.share_rooms(rooms, &computers),
        }
    }

    fn share_fonsos(&self, written: &[FonsoId], computers: &Computers<'_>) -> Vec<ShareFonso> {
        let rows: HashMap<&FonsoId, &FonsoRow<Facts>> = (self.merged.fonsos.iter())
            .map(|row| (&row.fonso, row))
            .collect();
        // One that is new has no place in the dock before the dock has sorted.
        let others = self.merged.fonsos.iter().map(|row| &row.fonso);
        let order = written.iter().chain(self.dock_order()).chain(others);
        let mut seen = HashSet::new();
        let order = order.filter(|fonso| seen.insert(*fonso));
        order
            .filter_map(|fonso| {
                let row = rows.get(fonso)?;
                let on = takes_a_message(row, computers)?;
                let who = &row.name.who;
                Some(ShareFonso {
                    fonso: fonso.clone(),
                    name: who.name.clone()?,
                    tag: who.tag.clone(),
                    face: self.face(fonso, FaceIn::Home),
                    computer: name_of(on, computers),
                })
            })
            .collect()
    }

    fn share_rooms(&self, written: &[RoomId], computers: &Computers<'_>) -> Vec<ShareRoom> {
        let said: HashMap<&ComputerKey, &Said> = (self.said.iter())
            .map(|said| (&said.paired.key, said))
            .collect();
        let place = |room: &RoomId| written.iter().position(|its| its == room);
        let mut rows: Vec<_> = self.merged.rooms.iter().collect();
        // `None` is less than any moment, so a room without one comes last.
        rows.sort_by_key(|row| {
            let place = place(&row.room).unwrap_or(usize::MAX);
            (place, Reverse(row.last_activity))
        });
        let rows = rows.into_iter().filter_map(|row| {
            let listed = said.get(&row.computer)?.room(&row.room)?;
            let on = computers.find(&row.computer)?;
            let takes_posts = listed.can_post
                && !matches!(on.reach, Reach::Refused { .. } | Reach::NotPaired { .. });
            takes_posts.then(|| ShareRoom {
                room: row.room.clone(),
                on: row.computer.clone(),
                title: listed.title.as_deref().map(Into::into),
                computer: name_of(&row.computer, computers),
            })
        });
        rows.collect()
    }

    /// The paired computer through which a post in this room goes now.
    pub fn server_of(&self, room: &RoomId) -> Option<ComputerKey> {
        let row = self.merged.rooms.iter().find(|row| row.room == *room)?;
        Some(row.computer.clone())
    }

    /// Whether surely no paired computer has this Fonso any more: each has named its Fonsos, and this one isn't among them.
    pub fn is_gone(&self, fonso: &FonsoId) -> bool {
        self.all_names_are_read() && self.merged.fonsos.iter().all(|row| row.fonso != *fonso)
    }

    /// Whether what [`share_targets`](Self::share_targets) says is worth anything: some computer has said what runs there,
    /// since the app was started or before that. Without a paired computer it's right that there is nobody.
    pub fn share_targets_are_known(&self) -> bool {
        self.known.computers.is_empty()
            || (self.known.computers.iter()).any(|computer| computer.running.is_some())
    }
}

/// The computer of a Fonso, if the Fonso takes a message there. That it runs there counts as that computer has said it last,
/// however long ago. One that is just moving to another paired computer or to another program takes one, too: the message
/// waits for the end of the move.
fn takes_a_message<'a>(
    row: &'a FonsoRow<Facts>,
    computers: &Computers<'_>,
) -> Option<&'a ComputerKey> {
    let Location::On(on) = &row.location else {
        return None;
    };
    let holder = computers.find(on)?;
    if matches!(
        holder.reach,
        Reach::Refused { .. } | Reach::NotPaired { .. }
    ) {
        return None;
    }
    let run = row.run.as_ref()?;
    if let Some(Some(its)) = &row.place {
        let is_paired = match &its.to {
            MoveTo::ItsTeller(key) => computers.find(key).is_some(),
            MoveTo::Another { box_id, .. } => {
                let mut boxes = computers.0.iter().filter_map(|computer| computer.place_id);
                boxes.any(|its| its == box_id)
            }
        };
        return is_paired.then_some(on);
    }
    (run.running || run.carry.switch.is_some()).then_some(on)
}

fn name_of(computer: &ComputerKey, computers: &Computers<'_>) -> Option<Arc<ComputerName>> {
    let its = computers.find(computer)?;
    computers.are_several().then(|| its.name.clone())
}
