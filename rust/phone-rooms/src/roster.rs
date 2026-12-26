//! Who is in a room, and which of two addresses mean the same one.

use std::{
    collections::{BTreeSet, HashMap},
    sync::Arc,
};

use phone_merge::FonsoId;

use crate::{
    answer::Member,
    event::{Address, By, Event, What},
};

/// The members as a computer named them last, found by how events address them.
#[derive(Clone, Debug, Default)]
pub(crate) struct Roster {
    pub members: Arc<[Member]>,
    by_session: HashMap<(Arc<str>, Arc<str>), usize>,
    by_fonso: HashMap<FonsoId, usize>,
}

impl Roster {
    pub(crate) fn new(members: Arc<[Member]>) -> Self {
        let mut roster = Self::default();
        for (index, member) in members.iter().enumerate() {
            let address = &member.address;
            (roster.by_session)
                .entry((address.harness.clone(), address.session.clone()))
                .or_insert(index);
            if let Some(fonso) = &address.fonso {
                roster.by_fonso.entry(fonso.clone()).or_insert(index);
            }
        }
        roster.members = members;
        roster
    }

    /// Those of the members whom these events name, and the person.
    pub(crate) fn named_by<'a>(&self, events: impl Iterator<Item = &'a Event>) -> Arc<[Member]> {
        let named = events.flat_map(|event| match &event.what {
            What::Invited { whom, .. } => [Some(&event.by), Some(whom)],
            _ => [Some(&event.by), None],
        });
        let places: BTreeSet<usize> = (named.flatten())
            .filter_map(|by| match by {
                By::Member(address) => self.place(address),
                _ => None,
            })
            .chain(self.persons_place())
            .collect();
        (places.into_iter())
            .filter_map(|place| self.members.get(place).cloned())
            .collect()
    }

    fn place(&self, address: &Address) -> Option<usize> {
        let by_fonso = (address.fonso.as_ref()).and_then(|fonso| self.by_fonso.get(fonso));
        by_fonso
            .or_else(|| {
                let session = (address.harness.clone(), address.session.clone());
                self.by_session.get(&session)
            })
            .copied()
    }

    fn find(&self, address: &Address) -> Option<&Member> {
        self.members.get(self.place(address)?)
    }

    pub(crate) fn has(&self, address: &Address) -> bool {
        self.find(address).is_some()
    }

    pub(crate) fn name(&self, address: &Address) -> Option<&Arc<str>> {
        self.find(address)?.name.as_ref()
    }

    pub(crate) fn fonso<'a>(&'a self, address: &'a Address) -> Option<&'a FonsoId> {
        (address.fonso.as_ref()).or_else(|| self.find(address)?.address.fonso.as_ref())
    }

    fn persons_place(&self) -> Option<usize> {
        (self.members.iter()).position(|member| member.address.is_the_persons())
    }

    /// The person's name in this room.
    pub(crate) fn person(&self) -> Option<&Arc<str>> {
        self.members.get(self.persons_place()?)?.name.as_ref()
    }

    /// Whether both are surely the same one.
    pub(crate) fn same(&self, one: &By, other: &By) -> bool {
        match (one, other) {
            (By::Member(one), By::Member(other)) => {
                one == other || {
                    let fonso = self.fonso(one);
                    fonso.is_some() && fonso == self.fonso(other)
                }
            }
            (By::Unknown, By::Unknown) => false,
            _ => one == other,
        }
    }
}
