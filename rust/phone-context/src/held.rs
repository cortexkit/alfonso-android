//! The steps that are held: joined from the feed and the older ones, in order, with their numbers, and what has changed in them
//! since the screen has taken them.
//!
//! The two sources overlap, and the feed sends a step again whenever something about it changes. So a step is known by its id,
//! and the last word about it counts.

use std::{
    collections::{BTreeMap, HashMap, HashSet, VecDeque},
    sync::Arc,
};

use phone_merge::Change;

use crate::{
    rows::{Cache, Rebuilt, Rows, Share, StepKey, StepRow, Tokens},
    wire::{self, Back, History, LatestPrompt, ListNumber, Sent, Step},
};

/// So many stay when the tab is left, the newest ones.
const KEPT: usize = 1_000;

/// Going back ends at so many. They take 42 MB, which the test `how_much_memory_many_steps_need` prints. New steps still come on
/// top, because none may go while somebody reads.
const MOST: usize = 100_000;

/// Where a step stands: its moment, and for two in the same moment the order in which the computer has them.
type Place = (i64, i64);

/// How far back the list of the older steps was read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Way {
    /// Nobody knows whether there are older ones, because the list couldn't be read. There can also be holes then.
    #[default]
    Unknown,
    /// The first recorded step was reached.
    Start,
    /// There are older ones, and the next page is asked for from here.
    From(From),
    /// There are older ones, but no place to go back from.
    Lost,
}

/// The oldest step that has come from the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct From {
    pub before: Back,
    at: i64,
}

#[derive(Clone, Debug)]
struct Held {
    row: StepRow,
    came: i64,
    view: Option<u64>,
    prompt: Option<Tokens>,
    number: Option<ListNumber>,
    /// Which reading has last said something of it. See [`Steps::begin_anew`].
    reading: u32,
}

impl Held {
    fn place(&self) -> Place {
        (self.row.at, self.came)
    }

    /// What it adds to the share that came from the cache: read, sent, and whether one of them is an estimate.
    fn cached(&self) -> Option<(u64, u64, bool)> {
        let (read, prompt) = self.row.read.zip(self.prompt)?;
        Some((
            read.count,
            prompt.count,
            read.is_estimate || prompt.is_estimate,
        ))
    }
}

/// The numbers above the steps, kept up with each step, so that nobody adds up all of them for one that is new.
#[derive(Clone, Copy, Debug, Default)]
struct Sums {
    read: u128,
    sent: u128,
    estimates: usize,
    busts: usize,
}

impl Sums {
    fn add(&mut self, held: &Held) {
        if let Some((read, sent, is_estimate)) = held.cached() {
            self.read += u128::from(read);
            self.sent += u128::from(sent);
            self.estimates += usize::from(is_estimate);
        }
        self.busts += usize::from(held.row.verdict.is_bust());
    }

    fn take_off(&mut self, held: &Held) {
        if let Some((read, sent, is_estimate)) = held.cached() {
            self.read -= u128::from(read);
            self.sent -= u128::from(sent);
            self.estimates -= usize::from(is_estimate);
        }
        self.busts -= usize::from(held.row.verdict.is_bust());
    }
}

#[derive(Debug, Default)]
pub(crate) struct Steps {
    /// The oldest one first, because the new ones come at the end.
    rows: VecDeque<Held>,
    places: HashMap<StepKey, Place>,
    /// The highest and the lowest order that was given out. A step that is older than all of its moment gets a lower one.
    came: i64,
    went: i64,
    sums: Sums,
    /// Those that can't be read, by what they're known by.
    unreadable: HashSet<Arc<str>>,
    /// As the last answer about the older ones has said it.
    pub undated: u64,
    way: Way,
    /// The newest snapshot's way back can still be used after discarding pages loaded farther back.
    snapshot_start: Option<From>,
    /// A prompt outside the snapshot, which doesn't belong in the list or its totals.
    latest_prompt: Option<LatestPrompt>,
    /// The steps that the feed has told of since the page was asked for that is on its way. The page can have been made before that.
    told: Option<HashSet<StepKey>>,
    /// From this moment on nothing is missing. `None` if that is so for all.
    floor: Option<i64>,
    /// Goes up when the reading begins anew after steps may have been lost.
    reading: u32,
    /// The readings below this number have come to the end of the feed. Only what they have left here is known to have no hole.
    finished: u32,
    /// There are steps from before a break in which some may have been lost, and nobody knows yet whether the new ones join them.
    is_torn: bool,

    /// Goes up with each step that is new, with a new word about the newest one, and when the feed was read to its end after a
    /// break, in which a step can have been lost. What fills the context can be different then.
    pub news: u64,
    /// The steps that name a view of the history, by their places. They are few, and nobody looks through all others for them.
    views: BTreeMap<Place, u64>,
    /// The views that Magic Context has explained, or can't.
    explained: HashMap<u64, Option<Arc<Rebuilt>>>,
    /// Those that a step names and nobody was asked about yet.
    unexplained: HashSet<u64>,

    /// Leads from what the screen has to what is here. `None` if the screen needs all of it.
    changes: Option<Vec<Change<StepRow>>>,
    /// How many rows were made, changed or handed out.
    pub work: u64,
}

impl Steps {
    /* ------------------------------------------------------- what comes in */

    /// Takes in a page of the feed.
    pub fn take(&mut self, sent: Vec<Sent>) {
        for one in sent {
            if let (Sent::Step(step), Some(told)) = (&one, &mut self.told) {
                told.insert(step.row.key.clone());
            }
            self.take_one(one, false);
        }
    }

    fn take_one(&mut self, one: Sent, is_below: bool) {
        match one {
            Sent::Step(step) => self.put(*step, is_below),
            Sent::Unreadable(what) => self.cannot_read(what),
            Sent::Foreign => {}
        }
    }

    /// Takes in the newest of the older steps. Its answer has every step of the chat from its oldest one on.
    ///
    /// Says whether steps below have gone, because there may be a hole between them and the new ones.
    pub fn take_newest(&mut self, list: History) -> bool {
        self.take_newest_list(list, false)
    }

    pub fn take_snapshot(&mut self, list: History, latest_prompt: Option<LatestPrompt>) -> bool {
        self.latest_prompt = None;
        let has_dropped = self.take_newest_list(list, true);
        self.snapshot_start = match &self.way {
            Way::From(from) => Some(from.clone()),
            _ => None,
        };
        self.note_prompt(latest_prompt);
        has_dropped
    }

    fn take_newest_list(&mut self, list: History, is_snapshot: bool) -> bool {
        self.undated = list.undated;
        if self.numbers_are_others(&list.steps) {
            self.forget_numbers();
        }
        let oldest = steps_of(&list.steps).min_by_key(|step| step.row.at);
        let at = oldest.map_or(i64::MAX, |step| step.row.at);
        // A snapshot can cover the old list even when the oldest step is new, for example if a step arrived late.
        let joins = |step: &Step| {
            self.floor.is_none_or(|floor| floor <= step.row.at)
                && self
                    .find(&step.row.key)
                    .is_some_and(|index| self.rows[index].reading < self.finished)
        };
        let has_dropped = self.is_torn
            && if is_snapshot {
                !steps_of(&list.steps).any(joins)
            } else {
                list.has_earlier && !oldest.is_some_and(joins)
            };
        if has_dropped {
            self.drop_where(|held, reading| held.row.at < at && held.reading < reading);
        }
        if !list.has_earlier {
            // That is the whole chat. What the phone has beside it is only known from the feed yet.
            self.way = Way::Start;
            self.floor = None;
        } else {
            let from = list
                .before
                .map_or(Way::Lost, |before| Way::From(From { before, at }));
            if has_dropped || self.rows.is_empty() || self.way == Way::Unknown {
                self.floor = Some(at);
                self.way = from;
            } else {
                self.floor = if self.is_torn {
                    // A step that has come late during the break can belong between the rows below, and nobody would tell of it.
                    self.floor.max(Some(at))
                } else {
                    self.floor.min(Some(at))
                };
                if self.way == Way::Lost || is_snapshot {
                    // Across a break the old rows can stay, but only the new snapshot can fill gaps between them.
                    self.way = from;
                }
            }
        }
        self.is_torn = false;
        for one in list.steps {
            self.take_one(one, false);
        }
        has_dropped
    }

    /// A page of the older steps is asked for now.
    pub fn listens(&mut self) {
        self.told = Some(HashSet::new());
    }

    /// The page won't come any more, or has come. Gives what the feed has told of meanwhile.
    pub fn listens_no_more(&mut self) -> HashSet<StepKey> {
        self.told.take().unwrap_or_default()
    }

    /// Takes in the page that was asked for from the last place of the [way](Self::way). It has every step from its oldest one up
    /// to that place.
    ///
    /// Says `false` and takes nothing if it's from another place. That happens when the service's store was made anew and the
    /// number is that of another step now.
    pub fn take_earlier(&mut self, list: History, told: &HashSet<StepKey>) -> bool {
        let Way::From(from) = &self.way else {
            return true;
        };
        let moments = || steps_of(&list.steps).map(|step| step.row.at);
        if moments().any(|at| at > from.at) {
            return false;
        }
        self.undated = list.undated;
        let at = moments().min().unwrap_or(from.at);
        // With a line further up, something can still be missing there.
        if self.floor.is_some_and(|floor| floor <= from.at) {
            self.floor = self.floor.min(Some(at)).filter(|_| list.has_earlier);
        }
        self.way = match list.before {
            _ if !list.has_earlier => Way::Start,
            // The same place once more would be asked for ever.
            Some(before) if before != from.before => Way::From(From { before, at }),
            _ => Way::Lost,
        };
        // What fills the context now has nothing to do with old steps.
        let news = self.news;
        // The newest one first, so that two in the same moment keep the order of the list.
        for one in list.steps.into_iter().rev() {
            if let Sent::Step(step) = &one
                && told.contains(&step.row.key)
                && let Some(index) = self.find(&step.row.key)
            {
                self.rows[index].number = step.number;
                continue;
            }
            self.take_one(one, true);
        }
        self.news = news;
        true
    }

    /// The numbers of the list don't mean the same steps any more.
    pub fn forget_numbers(&mut self) {
        self.snapshot_start = None;
        for held in &mut self.rows {
            held.number = None;
        }
        if matches!(self.way, Way::From(_)) {
            self.way = Way::Lost;
        }
    }

    /// Whether the list has another number for each step whose number is known.
    fn numbers_are_others(&self, sent: &[Sent]) -> bool {
        let mut known = steps_of(sent).filter_map(|step| {
            let held = &self.rows[self.find(&step.row.key)?];
            Some(held.number? == step.number?)
        });
        // One that differs isn't enough. A service could give a step a new number when something about it changes.
        known.next().is_some_and(|is_same| !is_same) && known.all(|is_same| !is_same)
    }

    pub fn way(&self) -> &Way {
        &self.way
    }

    /// Whether another page has room.
    pub fn has_room(&self) -> bool {
        self.rows.len() + wire::EARLIER <= MOST
    }

    /// The tab was left. Only the newest steps stay, with a way back that doesn't skip anything no longer held.
    pub fn keep_newest(&mut self, uses_snapshot: bool) {
        self.changes = None;
        let Some(gone) = self.rows.len().checked_sub(KEPT) else {
            return;
        };
        let newest = self.rows.split_off(gone);
        let older = std::mem::replace(&mut self.rows, newest);
        let Some(last) = older.back() else {
            return;
        };
        let last = last.row.at;
        self.sums = Sums::default();
        self.places = HashMap::with_capacity(KEPT);
        for held in &self.rows {
            self.sums.add(held);
            self.places.insert(held.row.key.clone(), held.place());
        }
        self.views = (self.rows.iter())
            .filter_map(|held| Some((held.place(), held.view?)))
            .collect();
        if self.way == Way::Unknown {
            return;
        }
        self.floor = self.floor.max(Some(last));
        if !matches!(&self.way, Way::From(from) if from.at > last) {
            if uses_snapshot {
                self.way = self
                    .snapshot_start
                    .clone()
                    .filter(|from| from.at > last)
                    .map_or(Way::Lost, Way::From);
                return;
            }
            // Not one of the same moment: a step that has gone could come behind it in the list.
            let numbered = (self.rows.iter()).filter(|held| held.row.at > last);
            let from = numbered.filter_map(|held| {
                Some(Way::From(From {
                    before: Back::Number(held.number?),
                    at: held.row.at,
                }))
            });
            self.way = from.into_iter().next().unwrap_or(Way::Lost);
        }
    }

    /// Steps may have been lost, and all that the computer has is read once more. What is here stays until it's known whether it
    /// joins the new ones.
    pub fn begin_anew(&mut self) {
        if !self.rows.is_empty() {
            self.reading += 1;
            self.is_torn = true;
        }
    }

    /// The feed was read to its end, for the first time after a break or at all.
    pub fn is_finished(&mut self) {
        self.news += 1;
        self.finished = self.reading + 1;
    }

    /// The feed was read anew to its end, and the older steps can't be read. So nobody knows what is missing between the steps
    /// from before and these, and only these stay.
    pub fn is_alone(&mut self) {
        if std::mem::take(&mut self.is_torn) {
            self.drop_where(|held, reading| held.reading < reading);
            self.way = Way::Unknown;
            self.floor = None;
        }
    }

    /// `is_below` says that the step, if it's new, stands below all others of its moment.
    fn put(&mut self, step: Step, is_below: bool) {
        self.unreadable.remove(&step.row.key.0);
        let mut row = step.row;
        if let Some(view) = step.view {
            match self.explained.get(&view) {
                Some(rebuilt) => row.rebuilt.clone_from(rebuilt),
                None => {
                    self.unexplained.insert(view);
                }
            }
        }
        let index = self.find(&row.key);
        let came = match index {
            Some(index) => self.rows[index].came,
            None if is_below => {
                self.went -= 1;
                self.went
            }
            None => {
                self.came += 1;
                self.came
            }
        };
        let known = index.and_then(|index| self.rows[index].number);
        let held = Held {
            row,
            came,
            view: step.view,
            prompt: step.prompt,
            // The feed doesn't know it.
            number: step.number.or(known),
            reading: self.reading,
        };
        if let Way::From(from) = &mut self.way
            && let Back::Number(number) = from.before
            && held.number == Some(number)
        {
            from.at = held.row.at;
        }
        if held.prompt.is_some_and(|prompt| prompt.count > 0)
            && self
                .latest_prompt
                .is_some_and(|prompt| prompt.at <= held.row.at)
        {
            self.latest_prompt = None;
        }
        match index {
            Some(index) if self.rows[index].row.at == held.row.at => self.replace(index, held),
            Some(index) => {
                // Its moment is another one, so it stands elsewhere now.
                self.remove(index);
                self.insert(held);
            }
            None => self.insert(held),
        }
    }

    fn cannot_read(&mut self, what: Arc<str>) {
        // One that was read before is better than none.
        let is_here = self.places.contains_key(&StepKey(what.clone()));
        if !is_here && self.unreadable.len() < KEPT {
            self.news += u64::from(self.unreadable.insert(what));
        }
    }

    fn find(&self, key: &StepKey) -> Option<usize> {
        let place = self.places.get(key)?;
        self.rows.binary_search_by_key(place, Held::place).ok()
    }

    fn replace(&mut self, index: usize, new: Held) {
        let is_newest = index + 1 == self.rows.len();
        let old = std::mem::replace(&mut self.rows[index], new);
        let new = &self.rows[index];
        self.sums.take_off(&old);
        self.sums.add(new);
        match new.view {
            Some(view) => self.views.insert(new.place(), view),
            None => self.views.remove(&new.place()),
        };
        if old.row != new.row || old.prompt != new.prompt {
            self.news += u64::from(is_newest);
        }
        if old.row != new.row {
            self.change(Change::Replace(self.rows[index].row.clone()));
        }
    }

    fn insert(&mut self, held: Held) {
        let place = held.place();
        let index = self.rows.partition_point(|other| other.place() < place);
        let above = self.rows.get(index).map(|above| above.row.key.clone());
        self.news += 1;
        self.change(Change::Put {
            after: above,
            row: held.row.clone(),
        });
        self.sums.add(&held);
        self.places.insert(held.row.key.clone(), place);
        if let Some(view) = held.view {
            self.views.insert(place, view);
        }
        self.rows.insert(index, held);
    }

    fn remove(&mut self, index: usize) {
        if let Some(held) = self.rows.remove(index) {
            self.is_gone(held);
        }
    }

    fn is_gone(&mut self, held: Held) {
        self.sums.take_off(&held);
        self.places.remove(&held.row.key);
        self.views.remove(&held.place());
        self.change(Change::Remove(held.row.key));
    }

    /// Everything is moved once, however many go. Taking each out alone would move thousands for each of thousands.
    fn drop_where(&mut self, goes: impl Fn(&Held, u32) -> bool) {
        let reading = self.reading;
        let rows = std::mem::take(&mut self.rows);
        let (gone, stay): (VecDeque<Held>, _) =
            rows.into_iter().partition(|held| goes(held, reading));
        self.rows = stay;
        gone.into_iter().for_each(|held| self.is_gone(held));
        self.places.shrink_to_fit();
    }

    fn change(&mut self, change: Change<StepRow>) {
        self.work += 1;
        // Nobody has taken anything for long. All rows are less than that many changes then.
        let rows = self.rows.len().max(KEPT);
        self.changes.take_if(|changes| changes.len() >= rows);
        if let Some(changes) = &mut self.changes {
            changes.push(change);
        }
    }

    /* ------------------------------------------------------- why histories were rebuilt */

    /// The views to ask about next, those of the newest steps first.
    pub fn views_to_explain(&mut self, most: usize) -> Vec<u64> {
        if self.unexplained.is_empty() {
            return Vec::new();
        }
        // Nobody needs the reason for a step that has gone or says something else by now.
        let mut named: Vec<u64> = self.views.values().rev().copied().collect();
        let mut seen = HashSet::new();
        named.retain(|view| self.unexplained.contains(view) && seen.insert(*view));
        self.unexplained = seen;
        named.truncate(most);
        named
    }

    /// Takes the reasons for the views that were asked about. A view that isn't among them has none, and isn't asked about again.
    pub fn explain(&mut self, asked: &[u64], reasons: Vec<(u64, Rebuilt)>) {
        let mut reasons: HashMap<u64, Rebuilt> = reasons.into_iter().collect();
        if self.explained.len() > 2 * self.rows.len().max(KEPT) {
            let named: HashSet<u64> = self.views.values().copied().collect();
            self.explained.retain(|view, _| named.contains(view));
        }
        for view in asked {
            self.unexplained.remove(view);
            let rebuilt = reasons.remove(view).map(Arc::new);
            self.explained.insert(*view, rebuilt);
        }
        let theirs = self.views.iter().filter(|(_, view)| asked.contains(view));
        let theirs: Vec<(Place, u64)> = theirs.map(|(place, view)| (*place, *view)).collect();
        for (place, view) in theirs {
            let Ok(index) = self.rows.binary_search_by_key(&place, Held::place) else {
                continue;
            };
            let held = &mut self.rows[index];
            let rebuilt = self.explained.get(&view).cloned().flatten();
            if held.row.rebuilt != rebuilt {
                held.row.rebuilt = rebuilt;
                let row = held.row.clone();
                self.change(Change::Replace(row));
            }
        }
    }

    /* ------------------------------------------------------- what the page says */

    pub fn unreadable(&self) -> u32 {
        small(self.unreadable.len())
    }

    /// The last row above which nothing is missing, if some may be missing below it.
    pub fn whole_down_to(&self) -> Option<StepKey> {
        let floor = self.floor?;
        let index = self.rows.partition_point(|held| held.row.at < floor);
        let row = self.rows.get(index).filter(|_| index > 0)?;
        Some(row.row.key.clone())
    }

    pub fn cache(&self) -> Cache {
        let Sums {
            read,
            sent,
            estimates,
            busts,
        } = self.sums;
        Cache {
            read: (sent > 0).then(|| Share {
                part: read as f64 / sent as f64,
                is_estimate: estimates > 0,
            }),
            busts: small(busts),
            steps: small(self.rows.len()),
        }
    }

    /// The size of the last prompt that has one. A request that has failed can report none, which says nothing of the context.
    pub fn last_prompt(&self) -> Option<Tokens> {
        self.latest_prompt
            .map(|prompt| prompt.tokens)
            .or_else(|| self.last_row_prompt().map(|(_, tokens)| tokens))
    }

    fn last_row_prompt(&self) -> Option<(i64, Tokens)> {
        self.rows
            .iter()
            .rev()
            .find_map(|held| Some((held.row.at, held.prompt.filter(|tokens| tokens.count > 0)?)))
    }

    pub fn note_prompt(&mut self, latest: Option<LatestPrompt>) {
        if let Some(latest) = latest
            && self
                .latest_prompt
                .is_none_or(|before| before.at <= latest.at)
            && self.last_row_prompt().is_none_or(|(at, _)| at < latest.at)
        {
            self.latest_prompt = Some(latest);
        }
    }

    pub fn forget_prompt(&mut self) {
        self.latest_prompt = None;
    }

    /// The newest step, by which a new one is noticed.
    pub fn newest(&self) -> Option<&StepKey> {
        self.rows.back().map(|held| &held.row.key)
    }

    pub fn has_changes(&self) -> bool {
        self.changes
            .as_ref()
            .is_none_or(|changes| !changes.is_empty())
    }

    /// Gives what has changed since the last time.
    pub fn take_changes(&mut self) -> Rows {
        match self.changes.replace(Vec::new()) {
            Some(changes) => {
                self.work += changes.len() as u64;
                Rows::Changes(changes)
            }
            None => {
                self.work += self.rows.len() as u64;
                Rows::Fresh(
                    self.rows
                        .iter()
                        .rev()
                        .map(|held| held.row.clone())
                        .collect(),
                )
            }
        }
    }

    /// The screen has nothing that it could go on from.
    pub fn is_lost(&mut self) {
        self.changes = None;
    }
}

fn steps_of(sent: &[Sent]) -> impl Iterator<Item = &Step> {
    sent.iter().filter_map(|one| match one {
        Sent::Step(step) => Some(&**step),
        _ => None,
    })
}

fn small(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(id: usize, at: i64) -> Step {
        let row = serde_json::json!({"step_ref": format!("s{id}"), "occurred_at_ms": at, "prompt": 10, "cache_read": 5,
            "verdict": if id.is_multiple_of(3) { "bust" } else { "stable" }, "prompt_dropped": false});
        let address = crate::Address {
            computer: phone_link::ComputerId(1),
            harness: "pi".into(),
            session: "s".into(),
        };
        let body = serde_json::json!({"rows": [row], "next": null, "through": "c"}).to_string();
        let mut page = crate::wire::feed_page(body.as_bytes(), &address).expect("a page");
        match page.steps.remove(0) {
            Sent::Step(step) => *step,
            other => panic!("not a step: {other:?}"),
        }
    }

    /// The running sums are those that adding everything up gives, whatever has come and gone.
    #[test]
    fn the_sums_are_those_of_the_rows() {
        let mut steps = Steps::default();
        let check = |steps: &Steps| {
            let mut sums = Sums::default();
            steps.rows.iter().for_each(|held| sums.add(held));
            let all = |sums: &Sums| (sums.read, sums.sent, sums.busts, sums.estimates);
            assert_eq!(all(&sums), all(&steps.sums));
            assert_eq!(steps.places.len(), steps.rows.len());
            let places: Vec<Place> = steps.rows.iter().map(Held::place).collect();
            assert!(places.is_sorted());
            let is_found = |held: &Held| steps.find(&held.row.key).is_some();
            assert!(steps.rows.iter().all(is_found));
        };
        for nth in 0..3 * KEPT {
            // Each third one comes again with another moment.
            let id = if nth.is_multiple_of(3) { nth / 2 } else { nth };
            let is_below = nth.is_multiple_of(5);
            steps.put(step(id, (nth * 7_919 % 5_000) as i64), is_below);
        }
        check(&steps);
        assert!(steps.rows.len() > 2 * KEPT);
        steps.drop_where(|held, _| held.row.at < 500);
        check(&steps);
        steps.keep_newest(false);
        assert_eq!(steps.rows.len(), KEPT);
        check(&steps);
    }
}
