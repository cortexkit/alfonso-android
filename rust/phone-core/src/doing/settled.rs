//! What was settled from here. A list that was asked for before the answer brings it back once more, however late it comes,
//! and no page may show it then.
//!
//! **It hides by revision and round, never by time and never by the id alone.** A Fonso adds a round to a form by opening
//! the same question again, and that has to show at once.

use phone_views::{ComputerKey, Input, NeedsKey, Now, Settled};

use super::{Do, Doing, SettledThing};

#[derive(Default)]
pub(super) struct SettledHere(Vec<SettledThing>);

impl SettledHere {
    pub fn list(&self) -> &[SettledThing] {
        &self.0
    }

    /// As the pages want it.
    fn for_the_pages(&self) -> Settled {
        let mut settled = Settled::default();
        for thing in &self.0 {
            match &thing.key {
                NeedsKey::Question(id) => settled.questions.insert(id.clone(), thing.version),
                NeedsKey::Approval(key) => settled.approvals.insert(key.clone(), thing.version),
                // Nobody answers it here. It goes when its feature says so.
                NeedsKey::Feature(_) => None,
            };
        }
        settled
    }
}

impl Doing {
    /// An answer from here was recorded.
    pub(super) fn was_settled(
        &mut self,
        key: NeedsKey,
        computer: ComputerKey,
        version: i64,
        now: Now,
    ) {
        let list = &mut self.settled.0;
        let older = list.iter().position(|thing| thing.key == key);
        let before = older.map(|place| list.remove(place).version);
        list.push(SettledThing {
            key,
            computer,
            // An answer to an earlier round can have its end after one to a later round.
            version: before.map_or(version, |before| before.max(version)),
            ended: now.steady,
        });
        self.show_what_was_settled();
    }

    /// An entry goes when a list that was asked for after the end doesn't have the thing any more.
    pub(super) fn forget_what_no_list_has(&mut self) {
        let forgotten = std::mem::take(&mut self.seen.forgotten);
        let before = self.settled.0.len();
        (self.settled.0).retain(|thing| !forgotten.contains(&thing.key));
        if self.settled.0.len() != before {
            self.show_what_was_settled();
        }
    }

    /// The computer isn't paired any more, and its lists are gone.
    pub(super) fn settled_nothing_on(&mut self, computer: &ComputerKey) {
        let before = self.settled.0.len();
        self.settled.0.retain(|thing| thing.computer != *computer);
        if self.settled.0.len() != before {
            self.show_what_was_settled();
        }
    }

    fn show_what_was_settled(&mut self) {
        let settled = self.settled.for_the_pages();
        self.act(Do::Show(Input::Settled(settled)));
        self.app.settled = self.settled.0.iter().map(|it| it.key.clone()).collect();
        self.app.has_news = true;
    }
}
