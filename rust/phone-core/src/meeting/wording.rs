//! Puts the page of the permissions into the person's language. `permission_words` has the sentences and says when each of them holds. Here
//! they only get the places that they have on this app's cards.

use std::sync::Arc;

use permission_words::permissions::{
    self as shared, Around, Command, LeftOutSays, Line, NoteSays, Role,
};
use phone_approval::NotHere;
use phone_feature::Facts;
use phone_permissions::{
    Asking, Effect, HolderPage, Kept, Mail, Page, Place, PlaceState, Row, Seen, StoppedBy,
};
use phone_views::Now;
use sentences::{Of, Piece, Sentence};

use super::endings::with_words;
use crate::permissions::{
    AskingWords, ChoiceWords, ConfirmAllWords, ConfirmWords, HolderPageWords, HolderWords,
    InsteadWords, ListWords, PartWords, PermissionLines, PermissionWords, PermissionsFound,
    PermissionsShown, PermissionsWords, ProblemWords, QuestionWords, SheetWords, StateWords,
    StoppedWords, WentBackWords,
};

/// All words of a page, and when the age of the list has other ones, on the steady clock.
pub(super) fn of_the_page(
    shown: &PermissionsShown,
    asking: Option<&Asking>,
    cannot_sign: Option<&NotHere>,
    facts: &Facts,
    now: Now,
) -> (PermissionsWords, Option<phone_views::Millis>) {
    with_words(facts, now.real, |around| {
        words(shown, asking, cannot_sign, around, now)
    })
}

/// The same without facts, for a test that has made the page itself.
#[doc(hidden)]
pub fn permissions_in_words(
    shown: &PermissionsShown,
    asking: Option<&Asking>,
    cannot_sign: Option<&NotHere>,
    around: &Around<'_>,
    now: Now,
) -> PermissionsWords {
    words(shown, asking, cannot_sign, around, now).0
}

fn words(
    shown: &PermissionsShown,
    asking: Option<&Asking>,
    cannot_sign: Option<&NotHere>,
    around: &Around<'_>,
    now: Now,
) -> (PermissionsWords, Option<phone_views::Millis>) {
    let app = around.app;
    let language = app.language;
    let (mut list, mut holder, mut changes_at) = (None, None, None);
    let (notes, said, rows) = match shown {
        PermissionsShown::Holders(page) => {
            let (words, at) = list_words(page, around, now);
            (list, changes_at) = (Some(words), at);
            (&page.notes[..], &page.said[..], Vec::new())
        }
        PermissionsShown::Search(found) => {
            let (words, at) = search_words(found, around, now);
            (list, changes_at) = (Some(words), at);
            let rows = found.found.iter().flat_map(|found| &found.rows);
            (&found.notes[..], &found.said[..], rows.collect())
        }
        PermissionsShown::Holder(page) => {
            holder = Some(holder_page_words(page, around));
            (&page.notes[..], &page.said[..], page.rows.iter().collect())
        }
        PermissionsShown::Question => (&[][..], &[][..], Vec::new()),
    };
    // Each computer keeps a row of its own, because its reason stands below it.
    let notes = notes.iter().map(|note| lines(shared::note(note, app)));
    let said = said.iter().map(|said| shared::said(said, language).0);
    let words = PermissionsWords {
        list,
        holder,
        notes: notes.collect(),
        said: said.collect(),
        rows: rows.iter().map(|row| row_words(row, around)).collect(),
        reading: reading(around),
        asking: asking.map(|asking| asking_words(asking, cannot_sign, around)),
    };
    (words, changes_at)
}

fn lines(says: NoteSays) -> PermissionLines {
    PermissionLines {
        title: says.title,
        text: says.text,
    }
}

/// The list has this sentence, too, but only while it's empty.
fn reading(around: &Around<'_>) -> Sentence {
    let says = shared::asking(&Asking::Reading, around.app).status;
    says.unwrap_or_else(|| Sentence {
        language: around.app.language,
        pieces: Vec::new(),
    })
}

fn list_words(
    page: &Page,
    around: &Around<'_>,
    now: Now,
) -> (ListWords, Option<phone_views::Millis>) {
    let language = around.app.language;
    let says = shared::page(page, around.app);
    let checked = page.checked_at;
    let checked = checked.map(|at| shared::checked(at, now.steady, language));
    let went_back = says.restored.into_iter();
    let holders = page.holders.iter();
    let words = ListWords {
        title: says.title,
        intro: says.intro,
        search: says.search,
        fonsos: says.fonsos,
        others: says.other,
        empty: says.empty,
        went_back: went_back
            .map(|(notice, dismiss)| WentBackWords { notice, dismiss })
            .collect(),
        holders: holders.map(|one| holder_words(one, around)).collect(),
        checked: checked.as_ref().map(|checked| checked.words.clone()),
    };
    (words, checked.and_then(|checked| checked.changes_at))
}

fn search_words(
    found: &PermissionsFound,
    around: &Around<'_>,
    now: Now,
) -> (ListWords, Option<phone_views::Millis>) {
    let page = Page {
        holders: found.found.iter().map(|one| one.holder.clone()).collect(),
        nothing: false,
        checked_at: found.checked_at,
        notes: Arc::new([]),
        said: Vec::new(),
        went_back: Vec::new(),
    };
    let (mut words, changes_at) = list_words(&page, around, now);
    let is_nobody = found.found.is_empty();
    words.empty = is_nobody.then(|| shared::no_match(&found.text, around.app.language));
    (words, changes_at)
}

fn holder_words(row: &phone_permissions::HolderRow, around: &Around<'_>) -> HolderWords {
    let says = shared::holder(row, around.app.language);
    HolderWords {
        title: says.title,
        count: says.count,
        note: says.note,
    }
}

fn holder_page_words(page: &HolderPage, around: &Around<'_>) -> HolderPageWords {
    let language = around.app.language;
    let confirm_all = page.confirm_all.iter().map(|all| {
        let (heading, button) = shared::confirm_all(all, language);
        ConfirmAllWords {
            title: heading.title,
            count: heading.text,
            button,
        }
    });
    HolderPageWords {
        holder: holder_words(&page.holder, around),
        empty: shared::empty_holder(page, language),
        confirm_all: confirm_all.collect(),
    }
}

// One permission

/// The app's own lines of a permission. The shared words give one list with those of the computer among them, always in the same order.
struct Lines {
    all: std::collections::VecDeque<Line>,
}

impl Lines {
    /// The next line, if it has this role.
    fn next(&mut self, role: Role) -> Option<Sentence> {
        self.next_line(role).and_then(sentence)
    }

    fn next_line(&mut self, role: Role) -> Option<Line> {
        let is_next = self.all.front().is_some_and(|line| line.role == role);
        is_next.then(|| self.all.pop_front()).flatten()
    }

    /// Leaves out what the computer has written. The screen has it already.
    fn skips(&mut self, role: Role, is_there: bool) {
        if is_there {
            self.next_line(role);
        }
    }

    /// So many lines of the end.
    fn last(&mut self, count: usize) -> Vec<Line> {
        let from = self.all.len().saturating_sub(count);
        self.all.split_off(from).into()
    }

    fn how_many(&self, role: Role) -> usize {
        self.all.iter().filter(|line| line.role == role).count()
    }
}

/// A line of the app is one sentence. `None` for what a computer has written.
fn sentence(line: Line) -> Option<Sentence> {
    let paragraphs = card_words::filed::paragraphs(&line.says.text)?;
    paragraphs.into_iter().flat_map(|one| one.lines).next()
}

/// The computers of whose removal elsewhere the shared words say something, one line for each.
fn removals(place: &Place) -> usize {
    match &place.state {
        PlaceState::Kept(Kept::Removing { on } | Kept::Everywhere { on }) => on.len(),
        PlaceState::Kept(Kept::Failed { on }) => on.len(),
        _ => 0,
    }
}

/// Whether a sentence has the name of this computer in it.
fn names(words: &Sentence, place: &Place) -> bool {
    let key = place.computer.key.as_str();
    words.pieces.iter().any(
        |piece| matches!(piece, Piece::Name { of: Of::Computer, id: Some(id), .. } if id == key),
    )
}

/// The same thing keeps it from counting on each of its computers, and that is said once.
fn is_stopped_alike(row: &Row) -> bool {
    let first = row.places.first().and_then(|one| one.stopped_by.as_ref());
    let is_over = |state: &_| matches!(state, PlaceState::Revoked { .. } | PlaceState::Kept(_));
    let is_alike = |place: &Place| {
        let is_new = place.seen == Seen::WithTheList && place.waiting.is_none();
        place.stopped_by.as_ref() == first && is_new && !is_over(&place.state)
    };
    first.is_some() && row.elsewhere.is_empty() && row.places.iter().all(is_alike)
}

fn row_words(row: &Row, around: &Around<'_>) -> PermissionWords {
    let says = shared::row(row, around);
    let mut lines = Lines {
        all: says.lines.into(),
    };

    // What it covers.
    let is_broad = row.effect == Effect::Allowed && row.broad;
    let mut mark = is_broad.then(|| lines.next(Role::Status)).flatten();
    lines.skips(Role::Status, row.held_by.is_some());
    let worker = row.through_worker.then(|| lines.next(Role::Status));
    let is_mail = matches!(row.mail, Some(Mail::Rule(_)));
    let has_scope = row.line.is_some() || !is_mail && row.sentence.is_some();
    lines.skips(Role::Scope, has_scope);
    let mail = std::iter::from_fn(|| lines.next(Role::Scope)).collect();
    let methods = lines.next(Role::Limits);
    if row.effect != Effect::Allowed {
        mark = lines.next(Role::Status);
    }

    // The end, whose lines can be counted.
    let mut problems = Vec::new();
    while lines
        .all
        .back()
        .is_some_and(|its| its.role == Role::Problem)
    {
        problems.extend(lines.all.pop_back());
    }
    problems.reverse();
    let to_confirm = |place: &&Place| place.can_confirm;
    let waiting_to_confirm = row.places.iter().filter(to_confirm);
    let waiting_to_confirm = waiting_to_confirm.filter(|place| place.waiting.is_some());
    let mut waits = lines.last(waiting_to_confirm.count()).into_iter();
    let stops = match is_stopped_alike(row) {
        true => 1,
        false => row
            .places
            .iter()
            .filter(|its| its.stopped_by.is_some())
            .count(),
    };
    let stopped = lines.last(stops);
    let is_on_computer = row.offer == phone_permissions::Offer::OnComputer;
    let on_computer = lines.last(usize::from(is_on_computer)).pop();
    let elsewhere = lines.last(row.elsewhere.len());

    // Where, and until when.
    let has_left = row.fonso_is_on.is_some() && !row.places.is_empty();
    let has_places = lines.how_many(Role::Places) > usize::from(has_left);
    let places = has_places.then(|| lines.next(Role::Places)).flatten();
    let ends = lines.next(Role::Ends);
    let left = lines.next(Role::Places);
    let doesnt_count = (!row.counts).then(|| lines.next(Role::Warning));
    let old = row
        .places
        .iter()
        .filter(|its| its.seen != Seen::WithTheList);
    let old = old.filter_map(|_| lines.next(Role::Warning)).collect();

    // What is going on, and behind it what else has to be known.
    let still_counts = match lines.all.back() {
        Some(last) if last.role == Role::Warning && !tells_of_a_place(last, row) => {
            lines.all.pop_back()
        }
        _ => None,
    };
    let waits_only = |place: &&Place| {
        !place.can_confirm
            && place.waiting.is_some()
            && !matches!(place.state, PlaceState::Signed { .. })
    };
    let waiting = lines.last(row.places.iter().filter(waits_only).count());
    let also = waiting.into_iter().chain(still_counts).chain(elsewhere);

    let with_problem = row.places.iter().filter(|place| place.problem.is_some());
    // The names of the computers are in front of all of their words, or of none.
    let is_named = problems.len() > with_problem.clone().count();
    let mut problems = problems.into_iter();
    let problems = with_problem.map(|_| {
        let from = is_named.then(|| problems.next()).flatten();
        problems.next();
        ProblemWords {
            from: from.and_then(sentence),
        }
    });
    let confirms = row.places.iter().filter(to_confirm).filter_map(|place| {
        let key = &place.computer.key;
        let is_its = |button: &&shared::Button| button.command == Command::Confirm(key.clone());
        Some(ConfirmWords {
            computer: key.clone(),
            waits: place
                .waiting
                .as_ref()
                .and_then(|_| waits.next())
                .and_then(sentence),
            button: says.buttons.iter().find(is_its)?.words.clone(),
        })
    });
    let is_main = |button: &&shared::Button| !matches!(button.command, Command::Confirm(_));
    PermissionWords {
        row: row.key.clone(),
        mark,
        worker: worker.flatten(),
        mail,
        methods,
        reach: places.into_iter().chain(ends).collect(),
        left,
        doesnt_count: doesnt_count.flatten(),
        old,
        states: states(lines, row),
        also: also.filter_map(sentence).collect(),
        on_computer: on_computer.and_then(sentence),
        stopped: stopped
            .into_iter()
            .filter_map(|line| stopped_words(line, row))
            .collect(),
        confirms: confirms.collect(),
        problems: problems.collect(),
        button: says
            .buttons
            .iter()
            .find(is_main)
            .map(|its| its.words.clone()),
    }
}

/// Whether a warning is about what is going on at one of the computers, and not about all that it still counts on.
fn tells_of_a_place(line: &Line, row: &Row) -> bool {
    let is_doubtful = |place: &&Place| {
        matches!(
            place.state,
            PlaceState::NotReached | PlaceState::Kept(Kept::Failed { .. } | Kept::Unreadable)
        )
    };
    // As long as something is under way, or nobody knows how it ended, the line about where it still counts comes last.
    let is_open = |place: &Place| {
        matches!(
            place.state,
            PlaceState::Revoking { .. }
                | PlaceState::Pending { .. }
                | PlaceState::NotKnown
                | PlaceState::Signed { .. }
                | PlaceState::Kept(Kept::Removing { .. })
        )
    };
    let doubtful = row.places.iter().rfind(is_doubtful);
    let Some(words) = sentence(line.clone()) else {
        return false;
    };
    doubtful.is_some_and(|place| names(&words, place)) || !row.places.iter().any(is_open)
}

/// What is left is what goes on, computer by computer, and what a computer has written about it. That is among the rows.
fn states(lines: Lines, row: &Row) -> Vec<StateWords> {
    let mut places = row.places.iter();
    let mut removals_left = 0;
    let mut states = Vec::new();
    for words in lines.all.into_iter().filter_map(sentence) {
        let computer = if removals_left > 0 {
            removals_left -= 1;
            None
        } else if let Some(place) = places.clone().find(|place| names(&words, place)) {
            let is_later = |one: &&Place| one.computer.key != place.computer.key;
            places.by_ref().take_while(is_later).for_each(drop);
            removals_left = removals(place);
            Some(place.computer.key.clone())
        } else {
            // Without a name it's the same on all of them.
            row.places.first().map(|first| first.computer.key.clone())
        };
        states.push(StateWords { words, computer });
    }
    states
}

fn stopped_words(line: Line, row: &Row) -> Option<StoppedWords> {
    let leads_to = line.leads_to.as_ref().and_then(|key| {
        let by = row.places.iter().filter_map(|its| its.stopped_by.as_ref());
        let mut refusals = by.filter_map(|by| match by {
            StoppedBy::Refusal(other) => Some(other),
            StoppedBy::Another => None,
        });
        refusals.find(|other| other.row == *key).cloned()
    });
    Some(StoppedWords {
        words: sentence(line)?,
        leads_to,
    })
}

// What is asked

fn asking_words(
    asking: &Asking,
    cannot_sign: Option<&NotHere>,
    around: &Around<'_>,
) -> AskingWords {
    let app = around.app;
    match asking {
        Asking::Ask(question) => {
            let says = shared::question(question, app);
            let ours = says.paragraphs.into_iter();
            let ours = ours.filter_map(|one| card_words::filed::paragraphs(&one.text));
            let after = says.afterwards.into_iter().chain(says.silent);
            let choices = says.choices.into_iter();
            AskingWords::Question(QuestionWords {
                title: says.title,
                whom: says.whom,
                mail: ours.flatten().flat_map(|one| one.lines).collect(),
                afterwards: after.chain(says.elsewhere).collect(),
                choices: choices
                    .map(|one| ChoiceWords {
                        title: one.label.title,
                        text: one.label.text,
                        button: one.button,
                    })
                    .collect(),
            })
        }
        Asking::Sign(sheet) => {
            let says = shared::sheet(sheet, cannot_sign, app);
            let parts = says.parts.into_iter();
            AskingWords::Sheet(SheetWords {
                title: says.title,
                some: says.some,
                parts: parts
                    .map(|part| PartWords {
                        reach: part.where_.into_iter().chain(part.ends).collect(),
                    })
                    .collect(),
                left_out: reasons(says.left_out),
                afterwards: says.afterwards,
                button: says.button,
                scroll: says.scroll,
                blocked: says.blocked,
                not_signed: says.not_signed,
            })
        }
        _ => {
            let says = shared::asking(asking, app);
            AskingWords::Instead(InsteadWords {
                title: says.status,
                left_out: reasons(says.left_out),
            })
        }
    }
}

fn reasons(left_out: Vec<LeftOutSays>) -> Vec<Sentence> {
    left_out.into_iter().map(|one| one.reason).collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use phone_permissions::{
        ComputerName, Elsewhere, Ends, EndsWith, HolderKey, MailRule, MailTo, Module, NotRevoked,
        OtherRow, RemovalOn, RemovalState, SignedChange, SignedState, TheirWords, Waiting,
        WhichComputer,
    };

    use super::*;

    fn written(text: &str) -> TheirWords {
        TheirWords::of(text, 200).expect("something to read")
    }

    fn computer(name: &str) -> Arc<ComputerName> {
        Arc::new(ComputerName {
            key: format!("key of {name}").as_str().into(),
            name: name.into(),
            mark: None,
        })
    }

    fn elsewhere(name: &str) -> WhichComputer {
        WhichComputer {
            paired: None,
            name: Some(name.into()),
            short_id: "5c0e91ab".into(),
        }
    }

    fn states() -> Vec<PlaceState> {
        let removal = |state| RemovalOn {
            computer: elsewhere("attic"),
            state,
        };
        let refused = NotRevoked::Refused { code: None };
        let signed = |change, state| PlaceState::Signed { change, state };
        vec![
            PlaceState::Allowed,
            PlaceState::Revoking {
                asks_the_person: false,
            },
            PlaceState::Revoked {
                stopping: true,
                why: None,
            },
            PlaceState::Pending {
                since: None,
                message: Some(written("It ends when the print is done.")),
                why: None,
            },
            PlaceState::NotKnown,
            PlaceState::NotReached,
            PlaceState::NotRevoked(refused, None),
            PlaceState::Kept(Kept::Here),
            PlaceState::Kept(Kept::Removing {
                on: [
                    removal(RemovalState::Removed),
                    removal(RemovalState::Queued),
                ]
                .into(),
            }),
            PlaceState::Kept(Kept::Everywhere {
                on: [removal(RemovalState::Removed)].into(),
            }),
            PlaceState::Kept(Kept::Unreadable),
            signed(SignedChange::AllowAgain, SignedState::Telling),
            signed(SignedChange::Confirm, SignedState::Refused),
        ]
    }

    fn row(places: Vec<Place>) -> Row {
        Row {
            key: "mail".into(),
            parent: None,
            holder: HolderKey::Fonso("juniper".into()),
            held_by: Some(written("held by a program")),
            through_worker: true,
            subject: written("Send mail"),
            sentence: Some(written("the computer's sentence")),
            line: Some(written("the computer's line")),
            read: None,
            module: Arc::new(Module {
                id: "plexus".into(),
                name: "Gmail".into(),
            }),
            identity: None,
            broad: true,
            effect: Effect::Allowed,
            everywhere: false,
            counts: false,
            methods: ["GET".into()].into(),
            mail: Some(Mail::Rule(MailRule {
                account: "mila@harbour.example".into(),
                from: ["walks@harbour.example".into()].into(),
                to: MailTo::Anyone,
                connection: None,
                sent_from: None,
                reads_like_another: false,
            })),
            ends: Ends {
                at: Some(5_000),
                over: false,
                with: Some(EndsWith::Itself),
            },
            fonso_is_on: Some(computer("laptop")),
            places,
            elsewhere: Vec::new(),
            revoked: false,
            offer: phone_permissions::Offer::Revoke,
        }
    }

    fn place(name: &str, state: PlaceState) -> Place {
        Place {
            computer: computer(name),
            seen: Seen::WithTheList,
            state,
            stopped_by: None,
            waiting: None,
            can_confirm: false,
            problem: None,
            read_problem: None,
        }
    }

    fn refusal() -> StoppedBy {
        StoppedBy::Refusal(OtherRow {
            row: "no".into(),
            holder: HolderKey::AnyFonso,
            words: written("Never"),
            mail: None,
        })
    }

    /// How often each sentence is there.
    fn counted(words: impl IntoIterator<Item = Sentence>) -> BTreeMap<String, usize> {
        let mut all = BTreeMap::new();
        for one in words {
            *all.entry(sentences::text(&one)).or_default() += 1;
        }
        all
    }

    fn all_of(words: PermissionWords) -> impl Iterator<Item = Sentence> {
        let confirms = words.confirms.into_iter().filter_map(|one| one.waits);
        let first = words.mark.into_iter().chain(words.worker);
        let first = first.chain(words.mail).chain(words.methods);
        let where_ = words.reach.into_iter().chain(words.left);
        let how = words.doesnt_count.into_iter().chain(words.old);
        let how = how.chain(words.states.into_iter().map(|one| one.words));
        let more = words.also.into_iter().chain(words.on_computer);
        let more = more.chain(words.stopped.into_iter().map(|one| one.words));
        let more = more.chain(confirms);
        let more = more.chain(words.problems.into_iter().filter_map(|one| one.from));
        first.chain(where_).chain(how).chain(more)
    }

    /// Two computers in each pair of states, and what can stand around that.
    fn rows() -> impl Iterator<Item = Row> {
        let pairs = states().into_iter().flat_map(|first| {
            let second = states().into_iter().map(Some).chain([None]);
            second.map(move |second| (first.clone(), second))
        });
        pairs.flat_map(|(first, second)| {
            (0..32).map(move |around: u32| {
                let is = |bit: u32| around & (1 << bit) != 0;
                let mut places = vec![place("studio", first.clone())];
                places.extend(second.clone().map(|state| place("home-pc", state)));
                if is(0) {
                    places[0].seen = Seen::NotSince(None);
                }
                if is(1) {
                    let last = places.last_mut().expect("one at least");
                    last.waiting = Some(Waiting::NeedsCheck);
                    last.can_confirm = is(2);
                }
                if is(2) {
                    places[0].stopped_by = Some(refusal());
                }
                if is(3) {
                    places[0].problem = Some(written("It doesn't work."));
                }
                let mut row = row(places);
                if is(4) {
                    row.elsewhere.push(Elsewhere {
                        computer: elsewhere("work-mac"),
                        state: phone_permissions::AllowedState::Active,
                        why: phone_permissions::NotHere::NotPaired,
                    });
                    row.offer = phone_permissions::Offer::OnComputer;
                    (row.broad, row.counts, row.through_worker) = (false, true, false);
                    (row.held_by, row.line, row.fonso_is_on) = (None, None, None);
                }
                if is(3) {
                    row.effect = Effect::Refused;
                }
                row
            })
        })
    }

    fn with_rows(mut looks: impl FnMut(&Row, &Around<'_>)) {
        with_words(&Facts::default(), 1_000, |around| {
            for row in rows() {
                looks(&row, around);
            }
        });
    }

    /// The card shows what the computer has written from the row itself. Everything else has to come through here, each once.
    #[test]
    fn every_sentence_of_the_shared_words_gets_a_place_on_the_card() {
        with_rows(|row, around| {
            let shared = shared::row(row, around).lines;
            let theirs = |line: &Line| line.says.as_written.is_some();
            let shared = shared.into_iter().filter(|line| !theirs(line));
            let shared = counted(shared.filter_map(sentence));
            let ours = counted(all_of(row_words(row, around)));
            assert_eq!(ours, shared, "{:?}", row.places);
        });
    }

    /// A color says how it stands on one computer, so each line has to know of which computer it speaks.
    #[test]
    fn what_goes_on_at_a_computer_is_said_of_that_computer() {
        with_rows(|row, around| {
            let words = row_words(row, around);
            for state in &words.states {
                let named: Vec<_> = row
                    .places
                    .iter()
                    .filter(|place| names(&state.words, place))
                    .collect();
                if let ([only], Some(computer)) = (&named[..], &state.computer) {
                    assert_eq!(only.computer.key, *computer, "{:?}", row.places);
                }
            }
            for (confirm, place) in words
                .confirms
                .iter()
                .zip(row.places.iter().filter(|place| place.can_confirm))
            {
                let waits = confirm.waits.as_ref().expect("it says what it waits for");
                assert!(names(waits, place));
            }
            assert_eq!(
                words.mark.is_some(),
                row.broad || row.effect != Effect::Allowed
            );
            assert_eq!(words.worker.is_some(), row.through_worker);
            assert_eq!(words.left.is_some(), row.fonso_is_on.is_some());
            for stopped in &words.stopped {
                assert_eq!(
                    stopped.leads_to.as_ref().map(|to| &to.row),
                    Some(&"no".into())
                );
            }
        });
    }
}
