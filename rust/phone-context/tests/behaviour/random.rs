//! A chat that makes steps while a phone reads them. Notices overtake the reading, watches break, cursors expire, answers get
//! lost, and the person comes and goes. After each step no step is there twice, none is missing without the page saying so, the
//! order is right, and every number is one that has come. Once everything is quiet, the page has what the computer has.
//!
//! Some chats have thousands of steps, and the person scrolls down to the first one while all that goes on. No page of older
//! steps is read without that, and after the tab was left never more than a thousand are held.

use std::collections::{BTreeMap, HashMap, HashSet};

use phone_context::{Event, Failure, Fills, NoSteps, Number, Older, StepsStand, Verdict};
use phone_wire::operations::{Kind, kind_of};

use crate::{support::*, world::Computer};

/// What the computer has said and the phone hasn't heard yet.
struct Waiting {
    /// `None` until the question has reached the computer. With the epoch of its store then.
    answer: Option<(u64, Result<Value, Failure>)>,
}

struct World {
    phone: Phone,
    computer: Computer,
    random: Random,
    waiting: BTreeMap<Number, Waiting>,
    /// The watches that stand, with the notices that are on their way. They come in their order.
    watches: BTreeMap<Number, Vec<Value>>,
    /// The last word about each step that the phone has heard.
    heard: HashMap<String, Value>,
    /// The last word about what fills the context.
    heard_total: Option<Value>,
    /// What a snapshot said about a prompt outside its rows.
    heard_prompt: Option<(i64, u64)>,
    /// What the Tracker has shown since the latest snapshot replaced its live position.
    heard_since_snapshot: HashSet<String>,
    /// How far the feed was read to its end.
    heard_to: u64,
    session: Option<u64>,
    is_open: bool,
    /// Magic Context hasn't accepted the runner since the tab was opened.
    has_other_runner: bool,
    looked_at: usize,
    /// The chat has thousands of steps.
    is_long: bool,
    /// The person has come near the end, and no page was asked for that yet.
    has_said: bool,
    /// The moments of the numbers that the phone has heard.
    numbers: HashMap<u64, i64>,
    /// Which epoch of the store the numbers are from.
    numbers_of: u64,
    /// The steps that the feed has told of since the last page was asked for.
    told: HashSet<String>,
    /// A number was that of another step, and nobody can have noticed it yet. When the feed refuses its cursor, the page draws its
    /// line, and what is below it may be missing.
    is_misled: bool,
    /// How many pages in a row were refused for their number, and whether the phone may ask for another one in this session.
    unknown: u32,
    has_given_up: bool,
    /// What the tab had when it was left.
    left_with: Option<Vec<String>>,
    /// The reasons that were given, by their views.
    explained: HashSet<u64>,
    /// How often what the test is about has happened.
    seen: BTreeMap<&'static str, u32>,
}

impl World {
    fn new(seed: u64) -> Self {
        let mut random = Random::new(seed);
        let computer = Computer::new(&mut random);
        Self::of(computer, random)
    }

    fn with_a_long_chat(seed: u64) -> Self {
        let mut random = Random::new(seed);
        let computer = Computer::with_a_long_chat(&mut random);
        let mut world = Self::of(computer, random);
        world.is_long = true;
        world
    }

    fn of(computer: Computer, random: Random) -> Self {
        Self {
            phone: Phone::alone(),
            computer,
            random,
            waiting: BTreeMap::new(),
            watches: BTreeMap::new(),
            heard: HashMap::new(),
            heard_total: None,
            heard_prompt: None,
            heard_since_snapshot: HashSet::new(),
            heard_to: 0,
            session: None,
            is_open: false,
            has_other_runner: false,
            looked_at: 0,
            is_long: false,
            has_said: false,
            numbers: HashMap::new(),
            numbers_of: 0,
            told: HashSet::new(),
            is_misled: false,
            unknown: 0,
            has_given_up: false,
            left_with: None,
            explained: HashSet::new(),
            seen: BTreeMap::new(),
        }
    }

    fn sees(&mut self, what: &'static str) {
        *self.seen.entry(what).or_default() += 1;
    }

    /// Looks at what the phone has asked, and holds the page against what has come.
    fn after(&mut self) {
        let mut pages = 0;
        for (operation, params) in &self.phone.asked[self.looked_at..] {
            if params.get("before_cursor").is_some() || params.get("before").is_some() {
                assert!(
                    std::mem::take(&mut self.has_said),
                    "nobody has scrolled there"
                );
                self.told.clear();
                pages += 1;
            }
            if self.computer.has_snapshots && self.computer.has_steps && *operation == FEED {
                assert!(
                    params["after"].is_string(),
                    "the snapshot is the beginning of the feed"
                );
            }
            let services = ["astrocyte", "entorhinal", "magic-context"];
            let kinds: Vec<Kind> = services
                .iter()
                .filter_map(|service| kind_of(service, operation))
                .collect();
            let expected = if [FEED_WATCH, CONTEXT_WATCH].contains(operation) {
                Kind::Watch
            } else {
                Kind::Question
            };
            assert_eq!(kinds, [expected], "{operation}");
        }
        self.looked_at = self.phone.asked.len();
        if pages > 0 {
            self.sees("page");
        }
        for (number, call) in &self.phone.open {
            assert!(kind_of(call.service, call.operation).is_some());
            self.waiting
                .entry(*number)
                .or_insert(Waiting { answer: None });
        }
        self.waiting
            .retain(|number, _| self.phone.open.contains_key(number));
        self.watches
            .retain(|number, _| self.phone.open.contains_key(number));
        let mut asked: Vec<&str> = Vec::new();
        for call in self.phone.open.values() {
            let is_summary = call.params.contains(r#""section":"summarizer""#);
            asked.push(if is_summary {
                "summarizer"
            } else {
                call.operation
            });
        }
        asked.sort_unstable();
        assert!(
            asked.is_sorted_by(|one, other| one < other),
            "twice at once: {asked:?}"
        );
        if !self.is_open {
            assert!(self.phone.open.is_empty(), "nobody looks, and it reads on");
            assert_eq!(self.phone.contexts.wake_at(), None);
            return;
        }
        if self.phone.facts().older != Older::Loading {
            self.has_said = false;
        }
        // Holding thousands of rows against what has come takes long.
        if self.phone.screen.rows.len() < 500 || self.random.once_in(12) {
            self.holds();
        }
    }

    /// The person comes near the last rows.
    fn scrolls(&mut self) {
        let could_say = [Older::Exist, Older::NotLoaded].contains(&self.phone.facts().older);
        self.phone.nears_the_end();
        self.has_said |= could_say && self.phone.facts().older == Older::Loading;
    }

    /// The same, and now and then the store is made anew while a page is on its way.
    fn scrolls_at_a_bad_moment(&mut self) {
        self.scrolls();
        let is_page = if self.computer.has_snapshots {
            self.phone.facts().older == Older::Loading
        } else {
            self.phone.find(HISTORY).is_some() && !self.computer.is_between
        };
        let is_page = is_page && !self.computer.is_between;
        if is_page && self.random.once_in(10) {
            self.computer.makes_its_store_anew();
            self.tells((true, true));
        }
    }

    fn leaves(&mut self) {
        self.is_open = false;
        let ids = self.phone.screen.ids();
        let newest = ids.iter().take(1_000).map(|id| (*id).to_owned()).collect();
        if ids.len() > 1_000 {
            self.sees("thousands left");
        }
        self.left_with = Some(newest);
        self.unknown = 0;
        self.phone.happens(Event::Left);
    }

    fn comes(&mut self) {
        self.is_open = true;
        self.phone.opens("ag_fay", "pi", "s1");
        assert!(self.phone.screen.rows.len() <= 1_000);
        if let Some(newest) = self.left_with.take() {
            assert_eq!(self.phone.screen.ids(), newest);
        }
    }

    fn holds(&mut self) {
        let screen = &self.phone.screen;
        let facts = screen.facts();
        let (mut read, mut sent, mut busts) = (0, 0, 0);
        for row in &screen.rows {
            let word = &self.heard[&*row.key.0];
            assert_eq!(word["occurred_at_ms"], row.at);
            let number =
                |tokens: Option<phone_context::Tokens>| json!(tokens.map(|tokens| tokens.count));
            assert_eq!(
                (number(row.read), number(row.new)),
                (word["cache_read"].clone(), word["input"].clone())
            );
            assert_eq!((row.wrote, row.out, row.kept), (None, None, None));
            let is_estimate = word.get("estimated").is_some();
            assert_eq!(row.new.expect("each has one").is_estimate, is_estimate);
            if let Some(tokens) = row.read {
                read += tokens.count;
                sent += word["prompt"].as_u64().expect("a number");
            }
            busts += u32::from(matches!(row.verdict, Verdict::Bust | Verdict::FullBust));
            if let Some(rebuilt) = &row.rebuilt {
                let view = word["view_version"].as_u64().expect("a view");
                assert!(self.explained.contains(&view));
                let why = format!("Other(\"cause {view}\")");
                assert_eq!(format!("{:?}", rebuilt.why), why);
            }
        }
        assert_eq!(
            (facts.cache.steps as usize, facts.cache.busts),
            (screen.rows.len(), busts)
        );
        let share = (sent > 0).then(|| read as f64 / sent as f64);
        assert_eq!(facts.cache.read.map(|share| share.part), share);
        if let Fills::Measured(breakdown) = &facts.fills {
            let total = json!(breakdown.total.map(|total| total.count));
            assert_eq!(Some(&total), self.heard_total.as_ref());
        }
        if facts.steps == StepsStand::Current && !self.is_misled {
            self.nothing_is_missing(self.heard_to);
        }
    }

    /// Each step that the feed had told of until this place is there, unless the page says otherwise.
    fn nothing_is_missing(&self, until: u64) {
        let screen = &self.phone.screen;
        let facts = screen.facts();
        let ids: HashSet<&str> = screen.ids().into_iter().collect();
        let oldest = screen.rows.last().map_or(i64::MAX, |row| row.at);
        let whole_down_to = facts.whole_down_to.as_ref().map(|key| {
            let row = screen.rows.iter().find(|row| row.key == *key);
            row.expect("a row that is here").at
        });
        for step in &self.computer.steps {
            let may_be_missing = match facts.older {
                Older::Nothing => whole_down_to.is_some_and(|down_to| step.at <= down_to),
                // Two in the moment where the older ones were cut off can be on both sides.
                Older::Exist | Older::Loading | Older::NotLoaded | Older::NotShown => {
                    step.at <= whole_down_to.unwrap_or(oldest)
                }
                Older::Unknown => true,
            };
            // What the feed doesn't have any more and nobody has stored, nobody can tell. And the feed's last word about a step can
            // be one that the phone hasn't read yet.
            let was_shown = if self.computer.has_snapshots {
                self.heard_since_snapshot.contains(&step.id)
            } else {
                self.heard.contains_key(&step.id)
            };
            let is_told = self.computer.can_show(step)
                && !step.has_no_time
                && (step.cursor <= until || was_shown);
            assert!(
                may_be_missing || !is_told || ids.contains(&*step.id),
                "{} is missing, and the page says {:?} {:?}",
                step.id,
                facts.older,
                facts.whole_down_to
            );
        }
    }

    /// A page of the older steps has come. Says whether the phone takes it.
    fn hears_older(&mut self, before: Option<u64>, epoch: u64, rows: &[Value]) -> bool {
        let at = |row: &Value| row["occurred_at_ms"].as_i64().expect("a moment");
        if let Some(before) = before {
            let place = self.numbers[&before];
            if rows.iter().any(|row| at(row) > place) {
                self.number_is_unknown();
                self.sees("another place");
                return false;
            }
            self.unknown = 0;
            if self.numbers_of != epoch {
                self.is_misled = true;
                self.sees("misled");
            }
        } else {
            self.numbers_of = epoch;
        }
        for row in rows {
            let number = row["cursor"].as_u64().expect("a number");
            self.numbers.insert(number, at(row));
        }
        true
    }

    fn number_is_unknown(&mut self) {
        self.unknown += 1;
        self.has_given_up |= self.unknown == 2;
    }

    fn hears(&mut self, number: Number, epoch: u64, answer: Result<Value, Failure>) {
        let call = self.phone.open[&number].clone();
        let body = answer.as_ref().ok().map(|body| &body["result"]);
        let params: Value = serde_json::from_str(&call.params).expect("JSON");
        let before = params["before_cursor"].as_u64();
        let is_earlier = before.is_some() || params["before"].is_string();
        let is_snapshot = call.operation == SNAPSHOT && !is_earlier;
        let mut is_taken = true;
        if call.operation == HISTORY
            && let Some(body) = body
        {
            is_taken = self.hears_older(before, epoch, body["steps"].as_array().expect("a list"));
        }
        if let Some(body) = body.filter(|_| is_taken) {
            if is_snapshot {
                self.heard_since_snapshot.clear();
            }
            if call.operation == FEED {
                self.computer.is_between = false;
            }
            for row in ["rows", "steps"]
                .iter()
                .filter_map(|name| body[name].as_array())
                .flatten()
            {
                let id = row["step_ref"].as_str().expect("an id");
                if row.get("occurred_at_ms").is_none()
                    // What the feed has said meanwhile is newer than the page.
                    || (is_earlier && self.told.contains(id))
                {
                    continue;
                }
                if call.operation == FEED {
                    self.told.insert(id.to_owned());
                }
                if self.computer.has_snapshots {
                    self.heard_since_snapshot.insert(id.to_owned());
                }
                if row["prompt"].as_u64().is_some_and(|tokens| tokens > 0)
                    && self
                        .heard_prompt
                        .is_some_and(|(at, _)| Some(at) <= row["occurred_at_ms"].as_i64())
                {
                    self.heard_prompt = None;
                }
                self.heard.insert(id.to_owned(), row.clone());
            }
            if is_snapshot || (call.operation == FEED && body["next"].is_null()) {
                let through = body["through"].as_str().expect("a cursor");
                self.heard_to = through
                    .split_once('-')
                    .expect("as it was made")
                    .1
                    .parse()
                    .expect("a number");
            }
            if is_snapshot {
                self.heard_prompt = None;
            }
            if call.operation == SNAPSHOT {
                let prompt = &body["latest_prompt"];
                if let Some(at) = prompt["occurred_at_ms"].as_i64()
                    && self.heard_prompt.is_none_or(|(before, _)| before <= at)
                {
                    self.heard_prompt = Some((at, prompt["prompt"].as_u64().expect("a prompt")));
                }
                if is_earlier {
                    self.unknown = 0;
                }
            }
            if body["row"].get("total").is_some() {
                self.heard_total = Some(body["row"]["total"]["tokens"].clone());
            }
            for one in body["decisions"].as_array().into_iter().flatten() {
                self.explained
                    .insert(one["view_version"].as_u64().expect("a view"));
            }
        }
        if call.operation == WHY && body.is_some() {
            for view in params["views"].as_array().expect("a list") {
                let is_new = self
                    .computer
                    .asked_views
                    .insert(view.as_u64().expect("a number"));
                assert!(is_new, "{view} was answered already");
            }
            self.sees("reasons");
        }
        if let Err(Failure::Refused { code, .. }) = &answer {
            match code.as_str() {
                "cursor_expired" => {
                    if call.operation == SNAPSHOT {
                        self.number_is_unknown();
                    }
                    self.is_misled = false;
                    self.sees("expired");
                }
                "invalid_request" if call.operation == HISTORY => {
                    self.number_is_unknown();
                    self.sees("unknown number");
                }
                "invalid_request" => {
                    self.is_misled = false;
                    self.sees("unknown cursor");
                }
                "session_runner_mismatch" => {
                    self.has_other_runner = true;
                    self.sees("other runner");
                }
                _ => {}
            }
        }
        self.phone.open.remove(&number);
        let result = answer.map(|body| body.to_string().into_bytes());
        let rows = self.phone.screen.rows.len();
        self.phone.happens(Event::Answer { number, result });
        // Only the newest ones, when they don't reach down to what was here, may drop something.
        let is_newest = (call.operation == HISTORY || call.operation == SNAPSHOT) && !is_earlier;
        if !is_newest && self.phone.facts().older != Older::Unknown {
            assert!(self.phone.screen.rows.len() >= rows, "a step has gone");
        }
    }

    fn happens(&mut self, is_tame: bool) {
        let random = &mut self.random;
        let numbers: Vec<Number> = self.waiting.keys().copied().collect();
        if !is_tame && self.is_long && self.is_open && random.once_in(6) {
            return self.scrolls_at_a_bad_moment();
        }
        match random.below(if is_tame { 8 } else { 16 }) {
            0 => {
                let steady = self.phone.now.steady + 1 + random.below(4_000) as i64;
                self.goes_to(steady);
            }
            1..=7 if !numbers.is_empty() => {
                let number = numbers[random.below(numbers.len())];
                self.moves(number, is_tame);
            }
            8..=10 => self.goes_on(),
            11 if random.once_in(8) => {
                self.session = (self.session.is_none() || random.once_in(2)).then(|| random.next());
                self.waiting.clear();
                self.watches.clear();
                self.unknown = 0;
                self.has_given_up = false;
                self.phone
                    .tracker_session(self.session, self.computer.has_snapshots);
            }
            12 if random.once_in(6) => {
                if self.is_open {
                    self.leaves();
                } else {
                    self.comes();
                }
            }
            13 if random.once_in(3) => self.phone.happens(Event::Lost("ag_fay".into())),
            14 if random.once_in(12) => self.computer.runner += 1,
            15 if self.is_open => self.scrolls_at_a_bad_moment(),
            _ => {}
        }
    }

    /// One thing that is on its way goes a step further.
    fn moves(&mut self, number: Number, is_tame: bool) {
        let call = self.phone.open[&number].clone();
        let params: Value = serde_json::from_str(&call.params).expect("JSON");
        let is_bad = !is_tame && self.random.once_in(12);
        if [FEED_WATCH, CONTEXT_WATCH].contains(&call.operation) {
            if let Some(notices) = self.watches.get_mut(&number) {
                if is_bad {
                    let ends = [Ok(()), Err(Failure::WayLost), Err(refused("lagged"))];
                    self.phone.open.remove(&number);
                    let result = ends[self.random.below(3)].clone();
                    self.phone.happens(Event::WatchEnded { number, result });
                    self.sees("break");
                } else if !notices.is_empty() {
                    let body = notices.remove(0).to_string().into_bytes();
                    if self.phone.find(FEED).is_some() {
                        self.sees("overtaken");
                    }
                    self.phone.happens(Event::Notice { number, body });
                }
                return;
            }
            match self.computer.opens(call.operation, &params) {
                Ok(()) => {
                    self.watches.insert(number, Vec::new());
                    self.phone.happens(Event::WatchStands(number));
                }
                Err(failure) => {
                    self.has_other_runner |= failure == refused("session_runner_mismatch");
                    self.phone.open.remove(&number);
                    let result = Err(failure);
                    self.phone.happens(Event::WatchEnded { number, result });
                }
            }
            return;
        }
        if is_bad {
            self.phone.open.remove(&number);
            let result = Err(refused(
                ["store_unavailable", "draining"][self.random.below(2)],
            ));
            self.phone.happens(if self.random.once_in(2) {
                Event::TooSlow(number)
            } else {
                Event::Answer { number, result }
            });
            return;
        }
        // The computer answers at one moment, and the phone hears it at another.
        let its = self.waiting.get_mut(&number).expect("it was asked");
        match its.answer.take() {
            None => {
                let answer = self.computer.answers(call.operation, &params);
                its.answer = Some((self.computer.epoch, answer));
            }
            Some((epoch, answer)) => self.hears(number, epoch, answer),
        }
    }

    fn goes_on(&mut self) {
        let what = self.computer.goes_on(&mut self.random);
        self.tells(what);
    }

    /// The watches bring notices of a step, of the context, or of both.
    fn tells(&mut self, (is_a_step, is_the_context): (bool, bool)) {
        for (number, notices) in &mut self.watches {
            match self.phone.open[number].operation {
                FEED_WATCH if is_a_step => notices.push(self.computer.through()),
                CONTEXT_WATCH if is_the_context => {
                    notices.push(json!({"kind": "changes", "sessions": [self.computer.session()]}));
                }
                _ => {}
            }
        }
    }

    fn goes_to(&mut self, steady: i64) {
        match self.phone.contexts.wake_at().filter(|wake| *wake <= steady) {
            Some(wake) => {
                self.phone.goes_to(wake);
                self.phone.happens(Event::Tick);
            }
            None => self.phone.goes_to(steady),
        }
    }

    /// Nothing changes any more, and everything arrives. Then the page has what the computer has.
    fn is_quiet(&mut self) {
        // With pages of one step, the end would take longer than the test waits.
        let computer = &mut self.computer;
        for size in [
            &mut computer.page,
            &mut computer.newest,
            &mut computer.earlier,
        ] {
            *size = (*size).max(20);
        }
        if self.session.is_none() {
            self.session = Some(1);
            self.phone
                .tracker_session(Some(1), self.computer.has_snapshots);
        }
        // A runner that changes again just when it was asked for isn't asked for a third time until the tab comes back.
        if self.is_open && std::mem::take(&mut self.has_other_runner) {
            self.leaves();
        }
        if !self.is_open {
            self.comes();
        }
        self.after();
        let end = self.phone.now.steady + 150 * SECOND;
        while self.phone.now.steady < end {
            for _ in 0..8 {
                self.happens(true);
                self.after();
            }
            let steady = self.phone.now.steady + SECOND;
            self.goes_to(steady);
            self.after();
        }
        // Without a watch something is always being read. What was asked last is heard, too.
        while let Some(number) = self
            .waiting
            .keys()
            .copied()
            .find(|number| !self.watches.contains_key(number))
        {
            if self.phone.facts().steps == StepsStand::Current
                && self.phone.now.steady > end + 100 * SECOND
            {
                break;
            }
            self.moves(number, true);
            self.after();
            let steady = self.phone.now.steady + SECOND;
            self.goes_to(steady);
            self.after();
        }
        self.has_what_the_computer_has();
        if self.computer.has_steps && (self.is_long || self.random.once_in(2)) {
            self.goes_to_the_start();
        }
    }

    /// The person scrolls down for as long as older steps come.
    fn goes_to_the_start(&mut self) {
        let operation = if self.computer.has_snapshots {
            SNAPSHOT
        } else {
            HISTORY
        };
        let end = self.phone.count(operation) + 500;
        loop {
            match self.phone.facts().older {
                Older::Exist | Older::NotLoaded => self.scrolls(),
                Older::Loading => {}
                Older::Nothing | Older::NotShown | Older::Unknown => break,
            }
            self.after();
            while let Some(number) = self.phone.find(operation) {
                self.moves(number, true);
                self.after();
            }
            let steady = self.phone.now.steady + SECOND;
            self.goes_to(steady);
            self.after();
            assert!(self.phone.count(operation) < end, "the way has no end");
        }
        let can = (self.computer.has_history || self.computer.has_snapshots)
            && self.computer.goes_back
            && !self.has_given_up;
        if can {
            assert_eq!(self.phone.facts().older, Older::Nothing);
            self.sees("start");
        }
        assert!(
            !self.is_misled,
            "the feed has refused its cursor by now, whatever for"
        );
        self.holds();
    }

    fn has_what_the_computer_has(&mut self) {
        let computer = &self.computer;
        let facts = self.phone.facts().clone();
        if computer.has_steps {
            assert_eq!(facts.steps, StepsStand::Current);
            self.nothing_is_missing(computer.head);
            let down_to = facts.whole_down_to.as_ref().and_then(|key| {
                self.phone
                    .screen
                    .rows
                    .iter()
                    .find(|row| row.key == *key)
                    .map(|row| row.at)
            });
            for step in computer
                .steps
                .iter()
                .filter(|step| step.cursor > computer.floor)
            {
                let rows = &self.phone.screen.rows;
                let row = rows.iter().find(|row| *row.key.0 == *step.id);
                let Some(row) = row else {
                    // Snapshots leave the older end of the feed for a scroll, and count undated steps in the page.
                    if computer.has_snapshots
                        && (facts.older != Older::Nothing || facts.whole_down_to.is_some())
                    {
                        continue;
                    }
                    // Only one without a time can be missing: the feed itself has the others.
                    assert!(step.has_no_time, "{} is missing", step.id);
                    assert!(facts.unreadable > 0 || (computer.has_snapshots && facts.undated > 0));
                    continue;
                };
                // Below a marked gap a retained snapshot row may also predate an update in the lost stretch of feed.
                let is_fresh =
                    !computer.has_snapshots || down_to.is_none_or(|at| step.at > at && row.at > at);
                if is_fresh {
                    assert_eq!(
                        (row.at, row.new.expect("a number").count),
                        (step.at, step.input),
                        "{}",
                        step.id
                    );
                }
                let view = if is_fresh {
                    step.view
                } else {
                    self.heard[&step.id]["view_version"].as_u64()
                };
                if computer.has_context
                    && view.is_some_and(|view| !computer.forgotten.contains(&view))
                {
                    assert!(row.rebuilt.is_some(), "nobody has explained {}", step.id);
                }
            }
            if facts.older == Older::Unknown {
                assert!(!computer.has_history);
                self.sees("unknown");
            }
        } else {
            assert_eq!(facts.steps, StepsStand::Unavailable(NoSteps::NotOffered));
            assert!(self.phone.screen.rows.is_empty());
        }
        let computer = &self.computer;
        match &facts.fills {
            Fills::CannotBreakDown => assert!(!computer.has_context),
            Fills::Measured(breakdown) => {
                assert!(computer.has_context && computer.is_managed && !facts.fills_failed);
                assert_eq!(breakdown.total.expect("a total").count, computer.total);
            }
            Fills::NotManaged { provider } => {
                assert!(computer.has_context && !computer.is_managed);
                let sent = self.phone.screen.rows.iter().find_map(|row| {
                    let word = &self.heard[&*row.key.0];
                    let sent = word["prompt"].as_u64().expect("a number");
                    (sent > 0).then_some((row.at, sent))
                });
                let expected = self
                    .heard_prompt
                    .filter(|(at, _)| sent.is_none_or(|(row, _)| row < *at))
                    .or(sent);
                assert_eq!(
                    provider.map(|one| one.count),
                    expected.map(|(_, sent)| sent)
                );
            }
            other => panic!("it's quiet, and the page says {other:?}"),
        }
        if computer.has_context {
            let mut fresh = Phone::new();
            fresh.answers(RUNNER, &runner("r"));
            fresh.answers_summary(computer.summarizer()["result"]["row"]["summarizer"].clone());
            assert_eq!(facts.summary, fresh.facts().summary);
        }
        // The rows that the changes have made are those of a screen that gets them all at once.
        let before = self.phone.screen.rows.clone();
        self.phone.happens(Event::Lost("ag_fay".into()));
        assert_eq!(self.phone.screen.rows, before);
    }
}

/// A few in every run. `PHONE_CONTEXT_CASES=5000` with `--release` tries more after a change of the rules, and
/// `PHONE_CONTEXT_FROM` begins with another one.
fn cases() -> std::ops::Range<u64> {
    let number = |name: &str, or: u64| {
        let more = std::env::var(name).ok();
        more.map_or(or, |more| more.parse().expect("a number"))
    };
    let from = number("PHONE_CONTEXT_FROM", 0);
    from..from + number("PHONE_CONTEXT_CASES", 40)
}

/// Lets the worlds go on, and counts what has happened in them.
fn seen_in(
    seeds: std::ops::Range<u64>,
    what: &str,
    of: fn(u64) -> World,
) -> BTreeMap<&'static str, u32> {
    let mut seen = BTreeMap::new();
    for seed in seeds {
        noted();
        let result = std::panic::catch_unwind(|| {
            let mut world = of(seed);
            for _ in 0..4 {
                for _ in 0..400 {
                    world.happens(false);
                    world.after();
                }
                world.is_quiet();
            }
            world.seen
        });
        match result {
            Ok(its) => {
                for (what, count) in its {
                    *seen.entry(what).or_default() += count;
                }
            }
            Err(panic) => {
                eprintln!("{}", noted());
                eprintln!(
                    "{what} {seed} went wrong: PHONE_CONTEXT_FROM={seed} PHONE_CONTEXT_CASES=1"
                );
                std::panic::resume_unwind(panic);
            }
        }
    }
    seen
}

fn is_not_dull(seen: &BTreeMap<&str, u32>, expected: &[&str], least: u32) {
    for what in expected {
        assert!(
            seen.get(what).is_some_and(|count| *count >= least),
            "the world is too dull: {seen:?}"
        );
    }
}

#[test]
fn a_chat_that_goes_on_while_it_is_read_loses_nothing_without_a_word() {
    let seen = seen_in(cases(), "seed", World::new);
    if cases().count() >= 40 {
        let expected = [
            "break",
            "expired",
            "other runner",
            "overtaken",
            "page",
            "reasons",
            "start",
            "unknown",
            "unknown cursor",
            "unknown number",
        ];
        is_not_dull(&seen, &expected, 6);
    }
}

/// Each of them takes as long as many of the others, so there is one for five.
#[test]
fn a_chat_with_thousands_of_steps_is_read_back_to_its_start() {
    let range = cases().start..cases().start + (cases().count() as u64).div_ceil(5);
    let seen = seen_in(
        range.clone(),
        "the long chat of seed",
        World::with_a_long_chat,
    );
    if range.count() >= 8 {
        let expected = [
            "misled",
            "page",
            "start",
            "thousands left",
            "unknown cursor",
            "unknown number",
        ];
        is_not_dull(&seen, &expected, 2);
    }
}

#[test]
fn snapshot_world_keeps_its_promises_through_races_and_reconnects() {
    let seen = seen_in(cases(), "the snapshot chat of seed", |seed| {
        let mut world = World::new(seed);
        world.computer.has_snapshots = true;
        world
    });
    if cases().count() >= 40 {
        is_not_dull(&seen, &["break", "expired", "page", "reasons", "start"], 6);
    }
}

#[test]
fn both_ways_through_the_same_tracker_ledger_give_the_same_rows() {
    for seed in cases().step_by(5) {
        let mut computer = Computer::with_a_long_chat(&mut Random::new(seed));
        computer.has_snapshots = true;
        computer.goes_back = true;
        // Compare both ways once the entire ledger is in view, not just the first window.
        let read = |use_snapshot| {
            let mut world = World::of(computer.clone(), Random::new(seed));
            world.is_long = true;
            world.session = Some(1);
            world.phone.tracker_session(world.session, use_snapshot);
            world.computer.has_snapshots = use_snapshot;
            world.is_quiet();
            assert_eq!(world.phone.facts().older, Older::Nothing);
            while let Some(number) = world.phone.find(WHY) {
                world.moves(number, true);
                world.after();
            }
            let cache = world.phone.facts().cache;
            let fills = world.phone.facts().fills.clone();
            let mut rows = world.phone.screen.rows;
            // Legacy can place a tied feed row on the opposite side of the page boundary. Compare the rows, not their insertion order.
            rows.sort_by(|a, b| a.at.cmp(&b.at).then_with(|| a.key.cmp(&b.key)));
            (rows, cache, fills)
        };
        let (legacy, legacy_cache, legacy_fills) = read(false);
        let (snapshots, cache, fills) = read(true);
        assert_eq!(legacy.len(), snapshots.len(), "seed {seed}");
        for (old, new) in legacy.iter().zip(&snapshots) {
            assert_eq!(old, new, "seed {seed}");
        }
        assert_eq!(legacy_cache, cache, "seed {seed}");
        assert_eq!(legacy_fills, fills, "seed {seed}");
    }
}
