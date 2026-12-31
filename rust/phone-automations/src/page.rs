//! From the cards to the page that is looked at: groups, order, search, filter, and what has changed since the last time.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use phone_merge::{FonsoId, changes};
use phone_views::ListChange;

pub(crate) use crate::cards::Cards;
use crate::{
    answer::Template,
    automations::{Automations, InWorkspace},
    cards::Made,
    held::Held as HeldRow,
    lane::{Lane, Trouble},
    limits,
    rows::{
        AutomationKey, Card, Empty, Facts, Filter, GroupCard, GroupKey, Head, Heading, Line,
        LineKey, Makers, Mark, Marks, More, NamePart, News, Note, Reaches, RemovedOn, Shows,
        Standing, TemplateCard, TemplatePage, TheirWords, View, Which,
    },
    words::{folded, places},
};

/// What the screen has, and what it looks at.
#[derive(Clone, Debug)]
pub(crate) struct Screen {
    view: View,
    /// Something may be new.
    has_changed: bool,
    /// What was taken last. `None` if the screen has nothing it could go on from.
    taken: Option<Taken>,
}

#[derive(Clone, Debug)]
struct Taken {
    view: View,
    lines: Vec<Line>,
    facts: Facts,
}

impl Default for Screen {
    fn default() -> Self {
        Self {
            view: View::Groups {
                search: String::new(),
                filter: Filter::default(),
            },
            has_changed: true,
            taken: None,
        }
    }
}

impl Screen {
    pub(crate) fn view(&self) -> &View {
        &self.view
    }

    pub(crate) fn look(&mut self, view: View) {
        self.has_changed |= self.view != view;
        self.view = view;
    }

    pub(crate) fn changed(&mut self) {
        self.has_changed = true;
    }

    pub(crate) fn start_over(&mut self) {
        self.taken = None;
        self.has_changed = true;
    }
}

/// Whether it's the same page, perhaps with another search.
fn is_same_page(one: &View, other: &View) -> bool {
    match (one, other) {
        (View::Groups { .. }, View::Groups { .. })
        | (View::Templates { .. }, View::Templates { .. }) => true,
        _ => one == other,
    }
}

/// An automation with its place.
struct Item {
    /// The computer's place in the order of pairing.
    lane: usize,
    row: Arc<HeldRow>,
    made: Made,
}

impl Item {
    fn card(&self) -> &Card {
        &self.made.card
    }

    fn line(&self, words: &[&str], work: &crate::work::Counter) -> Line {
        Line {
            key: LineKey::Automation(self.card().key.clone()),
            shows: Shows::Automation(self.made.card.clone(), marks(self.card(), words, work)),
        }
    }
}

struct Group {
    key: GroupKey,
    /// In their order. There's at least one.
    items: Vec<Item>,
    title: TheirWords,
    order: String,
    template: Option<Arc<Template>>,
}

fn group_of(key: &AutomationKey, row: &HeldRow) -> GroupKey {
    if let Some(persona) = row.comes_with() {
        return GroupKey::Persona {
            id: persona.name.id.clone(),
            package: persona.package.clone(),
        };
    }
    match &row.template {
        Some(template) => GroupKey::Template(template.clone()),
        None => GroupKey::Single(key.clone()),
    }
}

fn count(number: usize) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}

/// Whether a card belongs to what is shown. It goes by the word on the card and by nothing else.
fn stands_so(card: &Card, which: Which) -> bool {
    let standing = &card.standing;
    match which {
        Which::All => true,
        Which::Running => *standing == Standing::Running,
        Which::Paused => matches!(
            standing,
            Standing::Paused { .. } | Standing::TurnedOff { .. } | Standing::AfterMove { .. }
        ),
        Which::Failed => card.has_failed,
    }
}

fn marks(card: &Card, words: &[&str], work: &crate::work::Counter) -> Arc<Marks> {
    if words.is_empty() {
        return Arc::default();
    }
    work.count(|work| work.marked += 1);
    let name = card.name.parts.iter().map(|part| match part {
        NamePart::Text(text) => Some(text),
        NamePart::At { .. } => None,
    });
    Arc::new(Marks {
        name: in_texts(name, words),
        does: in_texts([card.does.as_ref()].into_iter(), words),
        words: in_texts(card.words.iter().map(Some), words),
    })
}

fn in_texts<'a>(
    texts: impl Iterator<Item = Option<&'a TheirWords>>,
    words: &[&str],
) -> Arc<[Mark]> {
    let of = |(index, text): (usize, Option<&'a TheirWords>)| {
        let found = text.map(|text| places(text.as_str(), words));
        (found.unwrap_or_default().into_iter()).map(move |place| Mark {
            text: count(index),
            from: place.start,
            to: place.end,
        })
    };
    texts.enumerate().flat_map(of).collect()
}

/// The words of a search, folded.
fn search_words(search: &str) -> String {
    let text: String = search.chars().take(limits::SEARCH).collect();
    folded(&text)
}

fn split(search: &str) -> Vec<&str> {
    search
        .split_whitespace()
        .take(limits::SEARCH_WORDS)
        .collect()
}

/// What waits for a restore review, regardless of the open page, the search and the filter.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Held {
    /// Each automation with what its computer said about the review.
    pub rows: Vec<(AutomationKey, automation_review::Row)>,
    /// The groups of copies that wait as a whole, each with one of its rows. See [`Automations::held_for_review`].
    pub groups: Vec<(GroupKey, AutomationKey, automation_review::Row)>,
}

/// Whether something reaches a Fonso.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fits {
    Yes,
    No,
    /// Nobody can tell.
    Perhaps,
}

impl Automations {
    pub(crate) fn make_news(&mut self) -> Option<News> {
        if !std::mem::take(&mut self.screen.has_changed) {
            return None;
        }
        let view = self.screen.view.clone();
        let (lines, facts) = self.page(&view);
        let is_same = |taken: &&Taken| is_same_page(&taken.view, &view);
        let steps = match self.screen.taken.as_ref().filter(is_same) {
            None => ListChange::Fresh(lines.clone()),
            Some(taken) => {
                let steps = changes(&taken.lines, &lines);
                if steps.is_empty() && taken.facts == facts {
                    return None;
                }
                ListChange::Changes(steps)
            }
        };
        self.screen.taken = Some(Taken {
            view,
            lines,
            facts: facts.clone(),
        });
        let lines = steps;
        Some(News { lines, facts })
    }

    fn page(&mut self, view: &View) -> (Vec<Line>, Facts) {
        let mut may_reach = 0;
        let mut is_narrowed = false;
        let (lines, head) = match view {
            View::Groups { search, filter } => {
                let removed = (self.lanes.iter())
                    .filter_map(|lane| lane.list.as_ref()?.removed)
                    .fold(0, u32::saturating_add);
                let search = search_words(search);
                let words = split(&search);
                is_narrowed = !words.is_empty() || *filter != Filter::default();
                let groups = self.groups();
                let lines = if is_narrowed {
                    self.found(&groups, &words, filter, &mut may_reach)
                } else {
                    groups.iter().map(|group| self.whole(group)).collect()
                };
                (lines, Head::Groups { removed })
            }
            View::Group(key) => {
                let groups = self.groups();
                let group = groups.iter().find(|group| group.key == *key);
                let items = group.map(|group| &group.items[..]).unwrap_or_default();
                let lines = items
                    .iter()
                    .map(|item| item.line(&[], &self.work))
                    .collect();
                let card = group.map(|group| Arc::new(self.group_card(group)));
                (lines, Head::Group(card))
            }
            View::Templates { search } => {
                let search = search_words(search);
                let words = split(&search);
                is_narrowed = !words.is_empty();
                (self.found_templates(&words), Head::Templates)
            }
            View::Template(name) => self.template_page(name),
            View::Removed => (self.removed(), Head::Removed),
        };
        let notes = self.notes(view, may_reach);
        let empty = lines.is_empty().then(|| self.why_empty(view, is_narrowed));
        let facts = Facts {
            head,
            checked_at: self.checked_at(),
            notes: notes.into(),
            empty,
        };
        (lines, facts)
    }

    /// What waits for a restore review. No card is made for it.
    ///
    /// A group waits only when every copy of it is on the same computer and belongs to the same run and revision of its review.
    /// A row that can't be read could be one more copy, so none of the groups on that computer counts then.
    pub fn held_for_review(&self) -> Held {
        let all = || {
            self.lanes.iter().flat_map(|lane| {
                let rows = lane.list.iter().flat_map(|list| list.rows.values());
                rows.map(move |row| {
                    let key = AutomationKey {
                        computer: lane.computer.key.clone(),
                        id: row.id.clone(),
                    };
                    (lane, key, row)
                })
            })
        };
        let rows: Vec<_> = (all())
            .filter_map(|(_, key, row)| Some((key, row.restore.clone()?)))
            .collect();
        if rows.is_empty() {
            return Held::default();
        }
        // The first copy of each group, and nothing once another copy differs from it.
        let mut groups: HashMap<GroupKey, Option<(AutomationKey, automation_review::Row)>> =
            HashMap::new();
        for (lane, key, row) in all() {
            let group = group_of(&key, row);
            if matches!(group, GroupKey::Single(_)) {
                continue;
            }
            let is_whole = lane
                .list
                .as_ref()
                .is_some_and(|list| list.unreadable() == 0);
            let its = (row.restore.as_ref()).filter(|its| is_whole && its.run.is_some());
            groups
                .entry(group)
                .and_modify(|first| {
                    let is_same = first.as_ref().zip(its).is_some_and(|((first, one), its)| {
                        first.computer == key.computer
                            && (&one.run, &one.review_id) == (&its.run, &its.review_id)
                    });
                    if !is_same {
                        *first = None;
                    }
                })
                .or_insert_with(|| Some((key.clone(), its?.clone())));
        }
        let mut groups: Vec<_> = (groups.into_iter())
            .filter_map(|(group, first)| first.map(|(key, row)| (group, key, row)))
            .collect();
        groups.sort_by(|(one, ..), (other, ..)| one.cmp(other));
        Held { rows, groups }
    }

    /// All automations in their groups. Only the cards that have changed are made.
    fn groups(&mut self) -> Vec<Group> {
        let mut rows: Vec<(usize, AutomationKey, Arc<HeldRow>)> = Vec::new();
        for (lane, held) in self.lanes.iter().enumerate() {
            for row in held.list.iter().flat_map(|list| list.rows.values()) {
                let key = AutomationKey {
                    computer: held.computer.key.clone(),
                    id: row.id.clone(),
                };
                rows.push((lane, key, row.clone()));
            }
        }
        let mut places: HashMap<GroupKey, usize> = HashMap::new();
        let mut groups: Vec<(GroupKey, Vec<Item>)> = Vec::new();
        let count = rows.len();
        for (lane, key, row) in rows {
            let Some(made) = self.made(&key, &row) else {
                continue;
            };
            let group = group_of(&key, &row);
            let place = *places.entry(group.clone()).or_insert_with(|| {
                groups.push((group, Vec::new()));
                groups.len() - 1
            });
            groups[place].1.push(Item { lane, row, made });
        }
        if self.has_cards() > count {
            let used: HashSet<AutomationKey> = (groups.iter())
                .flat_map(|(_, items)| items.iter().map(|item| item.card().key.clone()))
                .collect();
            self.keep_cards(|key| used.contains(key));
        }
        let mut groups: Vec<Group> = (groups.into_iter())
            .map(|(key, items)| self.group(key, items))
            .collect();
        groups.sort_by(|one, other| {
            let kind = |group: &Group| match group.key {
                GroupKey::Persona { .. } => 0,
                GroupKey::Template(_) => 1,
                GroupKey::Single(_) => 2,
            };
            (kind(one).cmp(&kind(other)))
                .then_with(|| other.items.len().cmp(&one.items.len()))
                .then_with(|| one.order.cmp(&other.order))
                .then_with(|| one.key.cmp(&other.key))
        });
        groups
    }

    fn group(&self, key: GroupKey, mut items: Vec<Item>) -> Group {
        items.sort_by(|one, other| {
            let place = |item: &Item| (item.lane, item.row.id.clone());
            (one.made.order.cmp(&other.made.order)).then_with(|| place(one).cmp(&place(other)))
        });
        let name = match &key {
            GroupKey::Persona { package, .. } => Some(package),
            GroupKey::Template(name) => Some(name),
            GroupKey::Single(_) => None,
        };
        // The one of the first computer that has a copy, so that the title doesn't depend on who answers first.
        let first = items.iter().map(|item| item.lane).min().unwrap_or_default();
        let template = name.and_then(|name| self.template(&self.lanes[first], name));
        let title = match name {
            Some(name) => template
                .and_then(|template| template.title.clone())
                .unwrap_or_else(|| TheirWords(name.clone())),
            // It has no heading: its card stands for itself.
            None => TheirWords("".into()),
        };
        let order = match name {
            Some(_) => folded(title.as_str()),
            None => items[0].made.order.name.clone(),
        };
        Group {
            template: template.cloned(),
            key,
            items,
            title,
            order,
        }
    }

    /// The line of a group with nothing narrowed.
    fn whole(&self, group: &Group) -> Line {
        if let GroupKey::Single(_) = group.key {
            return group.items[0].line(&[], &self.work);
        }
        Line {
            key: LineKey::Group(group.key.clone()),
            shows: Shows::Group(Arc::new(self.group_card(group))),
        }
    }

    fn group_card(&self, group: &Group) -> GroupCard {
        let items = &group.items;
        let fonsos: HashSet<&FonsoId> = (items.iter())
            .filter_map(|item| item.row.owner.as_ref().or_else(|| item.row.fonso()))
            .collect();
        let template = group.template.as_deref();
        let row = &items[0].row;
        let lane = items[0].lane;
        let is_together = items.iter().all(|item| item.lane == lane);
        GroupCard {
            key: group.key.clone(),
            title: if let GroupKey::Single(_) = group.key {
                (row.title.clone()).unwrap_or_else(|| TheirWords(row.id.clone()))
            } else {
                group.title.clone()
            },
            persona: match group.key {
                GroupKey::Persona { .. } => {
                    (items.iter()).find_map(|item| item.row.comes_with()?.name.title.clone())
                }
                _ => None,
            },
            icon: (template.and_then(|template| template.icon.clone()))
                .or_else(|| row.icon.clone()),
            does: (template.and_then(|template| template.purpose.clone()))
                .or_else(|| row.purpose.clone()),
            fonsos: count(fonsos.len()),
            copies: count(items.len()),
            failed: count(items.iter().filter(|item| item.card().has_failed).count()),
            computer: (is_together && self.lanes.len() > 1).then(|| self.lanes[lane].name.clone()),
        }
    }

    /// What fits the search and the filter, under the names of the groups.
    fn found(
        &self,
        groups: &[Group],
        words: &[&str],
        filter: &Filter,
        may_reach: &mut u32,
    ) -> Vec<Line> {
        let mut lines = Vec::new();
        for group in groups {
            // A word that stands in the name of the group is found in each copy.
            let template = group.template.as_deref();
            let does = template.and_then(|template| template.purpose.as_ref());
            let of_group = format!(
                "{}\n{}",
                folded(group.title.as_str()),
                folded(does.map_or("", TheirWords::as_str))
            );
            let left: Vec<&str> = (words.iter().copied())
                .filter(|word| !of_group.contains(word))
                .collect();
            let mut found = Vec::new();
            for item in &group.items {
                self.work.count(|work| work.searched += 1);
                let is_hit = stands_so(item.card(), filter.which)
                    && left.iter().all(|word| item.made.search.contains(word));
                if !is_hit {
                    continue;
                }
                match filter
                    .fonso
                    .as_ref()
                    .map_or(Fits::Yes, |fonso| self.reaches(item, fonso))
                {
                    Fits::Yes => found.push(item.line(words, &self.work)),
                    Fits::Perhaps => *may_reach += 1,
                    Fits::No => {}
                }
            }
            let is_single = matches!(group.key, GroupKey::Single(_));
            if !found.is_empty() && !is_single {
                let heading = Heading {
                    group: group.key.clone(),
                    title: group.title.clone(),
                    found: count(found.len()),
                    copies: count(group.items.len()),
                };
                lines.push(Line {
                    key: LineKey::Group(group.key.clone()),
                    shows: Shows::Heading(Arc::new(heading)),
                });
            }
            lines.append(&mut found);
        }
        lines
    }

    /// Whether an automation reaches a Fonso, by what its card says.
    fn reaches(&self, item: &Item, fonso: &FonsoId) -> Fits {
        let known = self.fonsos.get(fonso);
        let fits = |fits: bool| if fits { Fits::Yes } else { Fits::No };
        match &item.row.reaches {
            // Every Fonso of its computer. One on another computer isn't among them.
            Reaches::EveryFonso => {
                let on = known.and_then(|known| known.on.as_ref());
                fits(on.is_none_or(|on| *on == self.lanes[item.lane].computer.key))
            }
            Reaches::Fonso(id) => fits(id == fonso),
            Reaches::Workspace { id, .. } => match (id, known.map(|known| &known.workspace)) {
                (None, _) | (_, None | Some(InWorkspace::NotKnown)) => Fits::Perhaps,
                (Some(_), Some(InWorkspace::None)) => Fits::No,
                (Some(id), Some(InWorkspace::One(its))) => fits(id == its),
            },
            Reaches::Nobody => Fits::No,
            Reaches::Unknown => Fits::Perhaps,
        }
    }

    /// The templates of all computers, each once, with everything that has its name.
    fn templates(&self) -> Vec<(TemplateCard, Arc<Template>)> {
        let mut names: HashMap<&Arc<str>, Vec<(usize, &Arc<Template>)>> = HashMap::new();
        for (index, lane) in self.lanes.iter().enumerate() {
            for (name, template) in lane.templates.list.iter().flatten() {
                names.entry(name).or_default().push((index, template));
            }
        }
        let card = |all: Vec<(usize, &Arc<Template>)>| {
            // The newest version says what it's about, and of the same version the first computer's.
            let newest = (all.iter())
                .max_by_key(|(lane, template)| (template.version, std::cmp::Reverse(*lane)))?
                .1;
            let is_on_one = all.len() == 1 && self.lanes.len() > 1;
            let card = TemplateCard {
                key: newest.name.clone(),
                title: (newest.title.clone()).unwrap_or_else(|| TheirWords(newest.name.clone())),
                icon: newest.icon.clone(),
                does: newest.purpose.clone(),
                makers: newest.makers.clone(),
                made: (all.iter()).fold(0, |sum, (_, one)| sum.saturating_add(one.copies)),
                version: newest.version,
                computer: is_on_one.then(|| self.lanes[all[0].0].name.clone()),
            };
            Some((card, newest.clone()))
        };
        let mut all: Vec<_> = names.into_values().filter_map(card).collect();
        all.sort_by_cached_key(|(card, _)| (folded(card.title.as_str()), card.key.clone()));
        all
    }

    fn found_templates(&self, words: &[&str]) -> Vec<Line> {
        let line = |(card, _): (TemplateCard, Arc<Template>)| {
            let mut search = folded(card.title.as_str());
            let mut add = |text: &str| {
                search.push('\n');
                search.push_str(&folded(text));
            };
            add(&card.key);
            (card.does.iter()).for_each(|does| add(does.as_str()));
            if let Makers::Personas(personas) = &card.makers {
                for persona in personas.iter() {
                    add((persona.title.as_ref()).map_or(&*persona.id, TheirWords::as_str));
                }
            }
            let marks = Marks {
                name: in_texts([Some(&card.title)].into_iter(), words),
                does: in_texts([card.does.as_ref()].into_iter(), words),
                words: Arc::default(),
            };
            (words.iter())
                .all(|word| search.contains(word))
                .then(|| Line {
                    key: LineKey::Template(card.key.clone()),
                    shows: Shows::Template(Arc::new(card), Arc::new(marks)),
                })
        };
        self.templates().into_iter().filter_map(line).collect()
    }

    fn template_page(&mut self, name: &Arc<str>) -> (Vec<Line>, Head) {
        let is_of_it = |item: &Item| {
            let package = item.row.persona.as_ref().map(|persona| &persona.package);
            item.row.template.as_ref().or(package) == Some(name)
        };
        let groups = self.groups();
        let mut with: Vec<&Group> = (groups.iter())
            .filter(|group| group.items.iter().any(is_of_it))
            .collect();
        with.sort_by_key(|group| std::cmp::Reverse(group.items.len()));
        let mut copies: Vec<&Item> = (with.iter())
            .flat_map(|group| &group.items)
            .filter(|item| is_of_it(item) && item.card().standing != Standing::Removed)
            .collect();
        // No computer says when a copy was made. The last run comes nearest, and before the first run the next moment.
        copies.sort_by_key(|item| {
            let ran = item.row.last_run.as_ref().map(|run| run.at);
            let next = item.row.once.flatten().filter(|_| ran.is_none());
            (
                std::cmp::Reverse(ran),
                next.is_none(),
                next,
                item.row.id.clone(),
                item.lane,
            )
        });
        let newest = copies.iter().take(limits::NEWEST);
        let lines = newest.map(|item| item.line(&[], &self.work)).collect();
        let mut templates = self.templates().into_iter();
        let page = templates
            .find(|(card, _)| card.key == *name)
            .map(|(card, template)| {
                Arc::new(TemplatePage {
                    card: Arc::new(card),
                    asks_for: template.asks_for.clone(),
                    groups: with.iter().map(|group| group.key.clone()).collect(),
                })
            });
        (lines, Head::Template(page))
    }

    fn removed(&mut self) -> Vec<Line> {
        let mut lines = Vec::new();
        for index in 0..self.lanes.len() {
            let lane = &self.lanes[index];
            let count_there = lane.list.as_ref().and_then(|list| list.removed);
            let (total, more) = lane.removed.shown(count_there);
            let rows = lane.removed.rows.clone();
            // What isn't known has a note.
            let is_silent = lane.list.is_none() && rows.is_empty();
            let has_none = total.unwrap_or(0) == 0 && rows.is_empty() && more != More::NotRead;
            if is_silent || has_none {
                continue;
            }
            let on = RemovedOn {
                computer: lane.name.clone(),
                total,
                here: count(rows.len()),
                more,
            };
            let computer = lane.computer.key.clone();
            lines.push(Line {
                key: LineKey::Computer(computer.clone()),
                shows: Shows::Removed(Arc::new(on)),
            });
            for row in &rows {
                let key = AutomationKey {
                    computer: computer.clone(),
                    id: row.id.clone(),
                };
                if let Some(card) = self.card(&key, row) {
                    lines.push(Line {
                        key: LineKey::Automation(key),
                        shows: Shows::Automation(card, Arc::default()),
                    });
                }
            }
        }
        lines
    }

    /// The oldest moment on the steady clock of those that answer and that no watch keeps right.
    fn checked_at(&self) -> Option<phone_merge::Millis> {
        let is_old =
            |lane: &&Lane| lane.trouble.is_none() && !lane.is_watched() && !is_silent(lane);
        let old = self.lanes.iter().filter(is_old);
        old.filter_map(|lane| lane.checked_at.map(|at| at.steady))
            .min()
    }

    fn notes(&self, view: &View, may_reach: u32) -> Vec<Note> {
        let is_about_templates = matches!(view, View::Templates { .. } | View::Template(_));
        let mut notes = Vec::new();
        for lane in &self.lanes {
            let computer = || lane.name.clone();
            match &lane.trouble {
                Some(Trouble::NotAllowed(why)) => {
                    notes.push(Note::NotAllowed {
                        computer: computer(),
                        why: why.clone(),
                    });
                }
                _ if lane.offers_no_list() => notes.push(Note::NotOffered {
                    computer: computer(),
                }),
                trouble if trouble.is_some() || is_silent(lane) => {
                    let since = lane
                        .checked_at
                        .filter(|_| lane.list.is_some())
                        .map(|at| at.real);
                    notes.push(Note::Silent {
                        computer: computer(),
                        since,
                    });
                }
                _ if lane.list.is_none() => notes.push(Note::NotYetRead {
                    computer: computer(),
                }),
                _ => {}
            }
            let unreadable = lane.list.as_ref().map_or(0, |list| list.unreadable());
            if unreadable > 0 && !is_about_templates {
                notes.push(Note::Unreadable {
                    computer: computer(),
                    count: unreadable,
                });
            }
            if is_about_templates {
                let has_none = lane.templates.is_refused
                    || lane.templates.cant_be_read()
                    || lane.is_here() && !lane.offers().templates && !lane.offers_no_list();
                if has_none && !lane.is_refused() {
                    notes.push(Note::NoTemplates {
                        computer: computer(),
                    });
                }
                if lane.templates.unreadable > 0 {
                    notes.push(Note::TemplatesUnreadable {
                        computer: computer(),
                        count: lane.templates.unreadable,
                    });
                }
            }
        }
        if may_reach > 0 {
            notes.push(Note::MayReach { count: may_reach });
        }
        notes
    }

    fn why_empty(&self, view: &View, is_narrowed: bool) -> Empty {
        let is_about_templates = matches!(view, View::Templates { .. } | View::Template(_));
        let has_something = |lane: &Lane| {
            if is_about_templates {
                (lane.templates.list.as_ref()).is_some_and(|list| !list.is_empty())
            } else {
                (lane.list.as_ref()).is_some_and(|list| !list.rows.is_empty())
            }
        };
        // Whether this computer has told everything.
        let is_read = |lane: &Lane| {
            let is_right = lane.trouble.is_none() && !is_silent(lane);
            let is_whole = if is_about_templates {
                lane.templates.list.is_some() && lane.templates.unreadable == 0
            } else {
                (lane.list.as_ref()).is_some_and(|list| list.unreadable() == 0)
            };
            is_right && is_whole
        };
        let may_come = |lane: &Lane| {
            let is_missing = if is_about_templates {
                lane.templates.list.is_none()
                    && !lane.templates.is_refused
                    && !lane.templates.cant_be_read()
                    && (!lane.is_here() || lane.offers().templates)
            } else {
                lane.list.is_none() && !lane.offers_no_list()
            };
            is_missing && lane.trouble.is_none() && !is_silent(lane)
        };
        if self.lanes.iter().any(may_come) {
            Empty::Reading
        } else if is_narrowed && self.lanes.iter().any(has_something) {
            Empty::NoHits
        } else if self.lanes.iter().all(is_read) {
            Empty::Nothing
        } else {
            Empty::NotKnown
        }
    }
}

pub(crate) fn is_silent(lane: &Lane) -> bool {
    lane.reach == crate::automations::Reach::Silent
}
