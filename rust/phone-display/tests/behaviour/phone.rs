//! A phone with its store and its screen, and the computers that it asks. After every single event it looks at the promises.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use phone_display::*;
use phone_merge::ComputerKey;
use phone_views::Now;
use serde_json::{Value, json};

use crate::support::{REAL, Set};

/// What a computer can say.
#[derive(Clone, Debug, Default)]
pub struct Computer {
    /// The answer about each pin. One that isn't here is `"unavailable"`.
    pub views: BTreeMap<String, Value>,
    /// The answers with the templates, by their digests.
    pub templates: BTreeMap<String, Vec<u8>>,
}

/// How a question ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    Good,
    /// It's refused, or lost.
    Nothing,
    /// Something else than an answer.
    Nonsense,
}

/// What lies in the phone's store.
#[derive(Clone, Debug, Default)]
pub struct Store {
    /// In the order of their last use.
    pub views: Vec<KeptView>,
    pub templates: BTreeMap<String, Vec<u8>>,
    /// Nothing can be written.
    pub is_full: bool,
}

impl Store {
    pub fn found(&self) -> Found {
        let views = self.views.iter().map(|view| FoundView {
            pin: view.pin.clone(),
            revision: view.revision,
            row: view.row.clone(),
            page: view.page.clone(),
        });
        Found {
            views: views.collect(),
            templates: (self.templates.keys())
                .map(|digest| digest.as_str().into())
                .collect(),
        }
    }

    fn read(&mut self, pins: &[Pin], digests: &[Digest]) -> Stored {
        let mut stored = Stored::default();
        for pin in pins {
            if let Some(place) = self.views.iter().position(|view| view.pin == *pin) {
                let view = self.views.remove(place);
                stored.views.push((pin.clone(), view.body.clone()));
                self.views.push(view);
            }
        }
        for digest in digests {
            if let Some(bytes) = self.templates.get(&**digest) {
                stored.templates.push((digest.clone(), bytes.clone()));
            }
        }
        stored
    }
}

/// A chat on the screen.
#[derive(Clone, Debug, Default)]
pub struct Screen {
    /// What is shown for each call, also for those that nobody sees now.
    pub rows: BTreeMap<String, Row>,
    /// The height of each row since it came on the screen.
    heights: BTreeMap<String, Form>,
    /// The calls that the phone was told of last.
    pub wants: Vec<Want>,
    pub page: Option<Page>,
    /// What the call of that page calls the Fonsos on it.
    pub names: BTreeMap<String, String>,
    /// What was said of the open pages, each time.
    pub needs: Vec<Needs>,
    pub is_ready: bool,
}

pub struct Phone {
    pub cards: Cards,
    pub now: Now,
    pub store: Store,
    pub computers: BTreeMap<ComputerKey, Computer>,
    pub screens: BTreeMap<ChatId, Screen>,
    /// Questions without an answer.
    pub away: Vec<(QuestionId, ComputerKey, Ask)>,
    /// Until when each question is answered.
    until: BTreeMap<QuestionId, i64>,
    /// What the store is asked for.
    pub reading: Option<(Vec<Pin>, Vec<Digest>)>,
    /// All questions so far.
    pub asked: Vec<Ask>,
    /// How many rows were told to the screens.
    pub shows: u64,
    /// The most cards that were made in one turn.
    pub most_in_a_turn: u64,
    pub deleted: Vec<String>,
}

pub fn studio() -> ComputerKey {
    ComputerKey::from("key-of-studio")
}

pub fn chat() -> ChatId {
    ChatId("chat".into())
}

pub fn want(name: &str, pin: Option<&str>, call: Call, on_screen: bool) -> Want {
    Want {
        name: name.into(),
        pin: pin.map(Pin::from),
        call: Arc::new(call),
        on_screen,
    }
}

impl Phone {
    pub fn new(computers: BTreeMap<ComputerKey, Computer>, store: Store) -> Self {
        let now = Now {
            steady: 1_000,
            real: REAL,
        };
        let (cards, actions) = Cards::start(store.found(), now);
        let mut phone = Self {
            cards,
            now,
            store,
            computers,
            screens: BTreeMap::new(),
            away: Vec::new(),
            until: BTreeMap::new(),
            reading: None,
            asked: Vec::new(),
            shows: 0,
            most_in_a_turn: 0,
            deleted: Vec::new(),
        };
        phone.does(actions);
        phone
    }

    /// One computer that answers, with these cards.
    pub fn with(views: BTreeMap<String, Value>, templates: BTreeMap<String, Vec<u8>>) -> Self {
        let computer = Computer { views, templates };
        let mut phone = Self::new([(studio(), computer)].into(), Store::default());
        phone.event(Event::Answers(studio()));
        phone
    }

    pub fn of(set: &Set) -> Self {
        Self::with(set.views.clone(), set.templates.clone())
    }

    /// The same phone after the app was started again.
    pub fn starts_again(&mut self) {
        let store = std::mem::take(&mut self.store);
        let computers = std::mem::take(&mut self.computers);
        let now = self.now;
        *self = Self::new(computers, store);
        self.now = now;
    }

    pub fn event(&mut self, event: Event) {
        if let Event::Answers(computer) = &event {
            // A new session. Nothing of the old one is answered any more.
            self.away.retain(|(_, its, _)| its != computer);
        }
        let before = self.cards.made();
        let actions = self.cards.handle(event, self.now);
        self.most_in_a_turn = self.most_in_a_turn.max(self.cards.made() - before);
        self.does(actions);
        self.keeps_its_promises();
    }

    fn does(&mut self, actions: Vec<Action>) {
        for action in actions {
            match action {
                Action::Show { chat, call, row } => {
                    self.shows += 1;
                    let screen = self.screens.entry(chat).or_default();
                    screen.rows.insert(call.to_string(), row);
                }
                Action::ShowPage { chat, page, names } => {
                    let screen = self.screens.entry(chat).or_default();
                    (screen.page, screen.names) = (Some(page), names);
                }
                Action::PageNeeds { chat, needs } => {
                    self.screens.entry(chat).or_default().needs.push(needs);
                }
                Action::Ready(chat) => {
                    let screen = self.screens.get_mut(&chat).expect("an open chat");
                    assert!(!screen.is_ready, "it's said once");
                    screen.is_ready = true;
                }
                Action::Ask {
                    question,
                    computer,
                    ask,
                    time,
                } => {
                    assert_eq!(ask.service, "occipital");
                    let wants = asks_for(&ask);
                    assert!((1..=64).contains(&wants.len()), "{ask:?}");
                    for (_, _, away) in &self.away {
                        let twice = asks_for(away).intersection(&wants).count();
                        assert_eq!(twice, 0, "asked twice: {ask:?}, {away:?}");
                    }
                    self.asked.push(ask.clone());
                    self.until.insert(question, self.now.steady + time);
                    self.away.push((question, computer, ask));
                }
                Action::Read { views, templates } => {
                    assert_eq!(self.reading, None, "one after the other");
                    self.reading = Some((views, templates));
                }
                Action::KeepTemplate(digest, bytes) => {
                    assert_eq!(*occipital_registry::sha256_digest(&bytes), *digest);
                    if !self.store.is_full {
                        let digest = digest.to_string();
                        self.store.templates.insert(digest, bytes.to_vec());
                    }
                }
                Action::KeepView(view) => {
                    if !self.store.is_full {
                        self.store.views.retain(|held| held.pin != view.pin);
                        self.store.views.push(view);
                    }
                }
                Action::Delete { views, templates } => {
                    for pin in views {
                        self.store.views.retain(|view| view.pin != pin);
                        self.deleted.push(pin.to_string());
                    }
                    for digest in templates {
                        self.store.templates.remove(&*digest);
                        self.deleted.push(digest.to_string());
                    }
                }
            }
        }
    }

    /// What has to be true at any time.
    fn keeps_its_promises(&mut self) {
        let wake = self.cards.wake_at();
        let is_at_rest = wake.is_none_or(|at| at > self.now.steady);
        for (chat, screen) in &mut self.screens {
            let seen = |want: &Want| want.on_screen;
            let first = screen.wants.iter().position(seen);
            let last = screen.wants.iter().rposition(seen);
            for (place, want) in screen.wants.iter().enumerate() {
                let Some(row) = screen.rows.get(&*want.name) else {
                    let is_late = want.on_screen && screen.is_ready;
                    assert!(!is_late, "{chat:?} has nothing for {}", want.name);
                    continue;
                };
                if want.on_screen {
                    let height = screen.heights.entry(want.name.to_string());
                    let height = *height.or_insert(row.form);
                    assert_eq!(row.form, height, "{} has another height", want.name);
                }
                // One beside the screen may wait for its turn, which comes at once. One far away is made when it comes back.
                let is_near = (first.zip(last))
                    .is_some_and(|(first, last)| place + 20 >= first && place <= last + 20);
                if want.on_screen || is_at_rest && is_near {
                    says_no_less_than_the_plain_row(want, row);
                }
            }
        }
        assert!(self.cards.bytes_in_memory() <= 5 * 1024 * 1024);
    }

    pub fn screen(&self) -> &Screen {
        &self.screens[&chat()]
    }

    pub fn row(&self, call: &str) -> &Row {
        let rows = &self.screen().rows;
        rows.get(call).unwrap_or_else(|| panic!("no row {call}"))
    }

    pub fn card(&self, call: &str) -> &RowCard {
        match &self.row(call).card {
            Some(card) => card,
            other => panic!("{call}: {other:?}"),
        }
    }

    pub fn opens(&mut self, pins: &[&str]) {
        self.opens_at(chat(), studio(), pins);
    }

    pub fn opens_at(&mut self, chat: ChatId, computer: ComputerKey, pins: &[&str]) {
        self.screens.insert(chat.clone(), Screen::default());
        self.event(Event::Opened(Opening {
            chat,
            computer: Some(computer),
            pins: pins.iter().map(|pin| Pin::from(*pin)).collect(),
            previews: true,
        }));
    }

    pub fn shows_rows(&mut self, wants: Vec<Want>) {
        self.shows_rows_of(chat(), wants);
    }

    pub fn shows_rows_of(&mut self, chat: ChatId, wants: Vec<Want>) {
        let screen = self.screens.get_mut(&chat).expect("an open chat");
        let seen = wants.iter().filter(|want| want.on_screen);
        let seen: BTreeSet<&str> = seen.map(|want| &*want.name).collect();
        // A row that leaves the screen may come back with another height.
        screen
            .heights
            .retain(|name, _| seen.contains(name.as_str()));
        screen.wants.clone_from(&wants);
        self.event(Event::Rows(chat, wants));
    }

    /// Ends the question with this place.
    pub fn answer(&mut self, place: usize, fate: Fate) {
        let (question, computer, ask) = self.away.remove(place);
        let body = match fate {
            Fate::Good => self.computers[&computer].says(&ask),
            Fate::Nothing => None,
            Fate::Nonsense => Some(b"{\"result\":{\"views\":7,\"template\":[]}}".to_vec()),
        };
        self.event(Event::Answered(question, body.map(Body)));
    }

    /// The store has read what it was asked for.
    pub fn reads(&mut self) {
        if let Some((views, templates)) = self.reading.take() {
            let stored = self.store.read(&views, &templates);
            self.event(Event::Read(stored.into()));
        }
    }

    pub fn waits(&mut self, time: i64) {
        self.now.steady += time;
        self.now.real += time;
        while let Some(place) =
            (self.away.iter()).position(|(question, ..)| self.until[question] <= self.now.steady)
        {
            self.answer(place, Fate::Nothing);
        }
        if self.cards.wake_at().is_some_and(|at| at <= self.now.steady) {
            self.event(Event::Tick);
        }
    }

    /// Everything that can happen by itself has happened, and all of it was good.
    pub fn comes_to_rest(&mut self) {
        for _ in 0..10_000 {
            if self.reading.is_some() {
                self.reads();
            } else if !self.away.is_empty() {
                self.answer(0, Fate::Good);
            } else if self.cards.wake_at().is_some_and(|at| at <= self.now.steady) {
                self.event(Event::Tick);
            } else {
                return;
            }
        }
        panic!("it never comes to rest");
    }
}

impl Computer {
    fn says(&self, ask: &Ask) -> Option<Vec<u8>> {
        let params: Value = serde_json::from_str(&ask.params).expect("JSON");
        if ask.operation == "display.template" {
            let digest = params["digest"].as_str().expect("a digest");
            return self.templates.get(digest).cloned();
        }
        assert_eq!(ask.operation, "display.views");
        let mut views = serde_json::Map::new();
        for pin in params["pins"].as_array().expect("pins") {
            let pin = pin.as_str().expect("a pin");
            let view = self.views.get(pin);
            let view = view.cloned().unwrap_or_else(|| json!("unavailable"));
            let held = params["held"][pin].as_u64();
            let is_better = |revision: u64| held.is_none_or(|held| held < revision);
            if view["templateRevision"].as_u64().is_none_or(is_better) {
                views.insert(pin.into(), view);
            }
        }
        let body = json!({ "result": { "views": views } });
        Some(serde_json::to_vec(&body).expect("JSON"))
    }
}

/// The pins and the digest that a question names.
pub fn asks_for(ask: &Ask) -> BTreeSet<String> {
    let params: Value = serde_json::from_str(&ask.params).expect("JSON");
    let pins = params["pins"].as_array().cloned().unwrap_or_default();
    let digest = params.get("digest").cloned();
    let names = pins.into_iter().chain(digest);
    names
        .map(|name| name.as_str().unwrap().to_owned())
        .collect()
}

/// A card never says less than the plain row, and never that a call is done that has no result.
pub fn says_no_less_than_the_plain_row(want: &Want, row: &Row) {
    let Some(card) = &row.card else {
        return;
    };
    let call = &want.call;
    assert!(!card.title.trim().is_empty(), "{}", want.name);
    if call.end == Some(End::Answered { failed: true }) {
        assert!(card.failed, "{} has failed", want.name);
    }
    let is_held = (call.record.as_ref()).is_some_and(|record| record["outcome"] == "held");
    if !call.is_notice && !matches!(call.end, Some(End::Answered { .. })) && !is_held {
        assert_eq!(card.end, None, "{} has no result", want.name);
        let all = format!("{card:?}");
        for word in ["Done", "Saved", "Exit 0"] {
            assert!(!all.contains(word), "{} says {word}: {all}", want.name);
        }
    }
    // The box below has parts only if there is a box.
    if row.form.below == Below::Nothing {
        assert!(card.below.as_ref().is_none_or(Vec::is_empty), "{card:?}");
    }
}

/// The maker's card in this row.
pub fn makers(row: &Row) -> RowCard {
    match &row.card {
        Some(card) => (**card).clone(),
        other => panic!("{other:?}"),
    }
}
