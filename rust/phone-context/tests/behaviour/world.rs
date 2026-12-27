//! A computer with the Spending Tracker, Magic Context, and Fonsos and Projects, and one chat that makes steps.

use std::collections::BTreeSet;

use phone_context::Failure;

use crate::support::*;

/// A step as the computer has it.
#[derive(Clone)]
pub struct Truth {
    pub id: String,
    pub at: i64,
    /// Where the feed has its last word.
    pub cursor: u64,
    /// Where the feed had its first one.
    pub first: u64,
    /// The older steps have it, too. Until then only the feed knows it.
    pub is_stored: bool,
    /// Its number in the list of the older steps, 0 until it's there.
    pub number: u64,
    /// Its row has no time.
    pub has_no_time: bool,
    pub input: u64,
    pub read: Option<u64>,
    pub verdict: &'static str,
    pub view: Option<u64>,
    pub is_estimate: bool,
}

impl Truth {
    pub fn row(&self) -> Value {
        let mut row = json!({"step_ref": self.id, "input": self.input, "cache_read": self.read, "verdict": self.verdict,
            "prompt": self.input + self.read.unwrap_or(0), "prompt_dropped": false});
        if !self.has_no_time {
            row["occurred_at_ms"] = self.at.into();
        }
        if let Some(view) = self.view {
            row["cause"] = "view_changed".into();
            row["view_version"] = view.into();
        }
        if self.is_estimate {
            row["estimated"] = json!(["input"]);
        }
        row
    }
}

#[derive(Clone)]
pub struct Computer {
    pub has_steps: bool,
    pub has_context: bool,
    pub has_feed_watch: bool,
    pub has_context_watch: bool,
    /// It reads this program's stored sessions.
    pub has_history: bool,
    pub has_snapshots: bool,
    /// It can read a chat back to its start.
    pub goes_back: bool,
    /// After its store was made anew, it gives the same numbers to other steps.
    uses_numbers_again: bool,
    last_number: u64,
    pub steps: Vec<Truth>,
    /// Goes up with everything that anybody's chat does.
    pub head: u64,
    /// What came before it is no longer in the feed.
    pub floor: u64,
    /// Another one after its store was made anew.
    pub epoch: u64,
    /// The older steps were read, and the feed wasn't yet. A real feed holds a day, so nothing leaves it in such a moment.
    pub is_between: bool,
    /// How many entries one page of the feed looks through.
    pub page: usize,
    /// How many of the older steps come at first, and how many with each page before them.
    pub newest: usize,
    pub earlier: usize,
    pub total: u64,
    pub summary: u64,
    pub is_managed: bool,
    pub runner: u64,
    pub now: i64,
    /// Views that Magic Context has forgotten.
    pub forgotten: BTreeSet<u64>,
    pub asked_views: BTreeSet<u64>,
}

type Answer = Result<Value, Failure>;

impl Computer {
    pub fn new(random: &mut Random) -> Self {
        let mut computer = Self {
            has_steps: !random.once_in(6),
            has_context: !random.once_in(6),
            has_feed_watch: !random.once_in(5),
            has_context_watch: !random.once_in(5),
            has_history: !random.once_in(5),
            has_snapshots: false,
            goes_back: !random.once_in(6),
            uses_numbers_again: random.once_in(2),
            last_number: 0,
            steps: Vec::new(),
            head: 0,
            floor: 0,
            epoch: 1,
            is_between: false,
            page: 1 + random.below(20),
            newest: 1 + random.below(20),
            earlier: 1 + random.below(20),
            total: 100,
            summary: 0,
            is_managed: !random.once_in(5),
            runner: 1,
            now: 1_000,
            forgotten: BTreeSet::new(),
            asked_views: BTreeSet::new(),
        };
        for _ in 0..random.below(60) {
            computer.makes_a_step(random);
        }
        for step in &mut computer.steps {
            step.is_stored = true;
        }
        computer.numbers_them();
        computer.floor = computer.head / 2;
        computer
    }

    /// With thousands of steps, and pages as large as real ones.
    pub fn with_a_long_chat(random: &mut Random) -> Self {
        let mut computer = Self::new(random);
        computer.has_steps = true;
        computer.has_history = true;
        for _ in 0..1_500 + random.below(2_500) {
            computer.makes_a_step(random);
        }
        for step in &mut computer.steps {
            step.is_stored = true;
        }
        computer.numbers_them();
        computer.floor = computer.head - random.below(300) as u64;
        (computer.page, computer.newest, computer.earlier) = (200, 200, 500);
        computer
    }

    /// Whatever is stored gets its number, in the order in which it came.
    fn numbers_them(&mut self) {
        for step in &mut self.steps {
            if step.is_stored && step.number == 0 {
                self.last_number += 1;
                step.number = self.last_number;
            }
        }
    }

    fn cursor(&self, at: u64) -> String {
        format!("e{}-{at}", self.epoch)
    }

    pub fn through(&self) -> Value {
        json!({"through": self.cursor(self.head)})
    }

    pub fn makes_a_step(&mut self, random: &mut Random) {
        // Now and then two are in the same moment, and one comes late.
        self.now += random.below(3) as i64;
        let late = if random.once_in(12) {
            random.below(30) as i64
        } else {
            0
        };
        self.head += 1;
        let mut step = Truth {
            id: format!("s{}", self.head),
            at: self.now - late,
            cursor: self.head,
            first: self.head,
            is_stored: false,
            number: 0,
            has_no_time: random.once_in(25),
            input: 0,
            read: None,
            verdict: "unknown",
            view: None,
            is_estimate: false,
        };
        if random.once_in(2) {
            Self::is_counted(&mut step, random);
        }
        self.steps.push(step);
        self.numbers_them();
        self.total += 1 + random.below(50) as u64;
    }

    fn is_counted(step: &mut Truth, random: &mut Random) {
        step.has_no_time = false;
        step.input = 1 + random.below(500) as u64;
        step.read = (!random.once_in(6)).then(|| random.below(900) as u64);
        step.is_estimate = random.once_in(8);
        let verdicts = [
            "stable",
            "stable",
            "warning",
            "bust",
            "full_bust",
            "brand_new",
        ];
        step.verdict = verdicts[random.below(verdicts.len())];
        let has_lost = ["warning", "bust", "full_bust"].contains(&step.verdict);
        step.view = (has_lost && !random.once_in(3)).then(|| 1 + random.below(40) as u64);
        step.is_stored = true;
    }

    /// The feed has nothing of before then, and each step has another number.
    pub fn makes_its_store_anew(&mut self) {
        self.epoch += 1;
        self.steps.retain(|step| step.is_stored);
        self.floor = self.head;
        self.steps.iter_mut().for_each(|step| step.number = 0);
        if self.uses_numbers_again {
            self.last_number = 0;
        }
        self.numbers_them();
    }

    /// Something happens on it. Says which of the two watches would tell of it.
    pub fn goes_on(&mut self, random: &mut Random) -> (bool, bool) {
        self.now += random.below(4) as i64;
        match random.below(12) {
            0..=3 => self.makes_a_step(random),
            // Something about an older step is known only now, and it comes again.
            4..=6 if !self.steps.is_empty() => {
                let recent = random.below(self.steps.len().min(30));
                let index = self.steps.len() - 1 - recent;
                self.head += 1;
                self.steps[index].cursor = self.head;
                Self::is_counted(&mut self.steps[index], random);
                self.numbers_them();
                let step = &self.steps[index];
                let is_newest =
                    (self.steps.iter()).all(|other| other.id == step.id || other.at < step.at);
                // Only then the context can be another one by it.
                self.total += u64::from(is_newest);
            }
            // Another chat.
            7 | 8 => self.head += 1 + random.below(5) as u64,
            9 if !self.is_between && random.once_in(3) => {
                // The feed holds only a day.
                self.floor = self.head - (self.head - self.floor) / 3;
                // What isn't stored by then never will be.
                self.steps
                    .retain(|step| step.is_stored || step.first > self.floor);
            }
            9 if !self.is_between && random.once_in(4) => {
                self.makes_its_store_anew();
            }
            10 => {
                self.summary += 1;
                return (false, true);
            }
            11 if random.once_in(4) => {
                self.forgotten.insert(random.below(40) as u64);
            }
            _ => return (false, false),
        }
        (true, true)
    }

    /// Whether the feed has a step, or the older ones do.
    pub fn can_show(&self, step: &Truth) -> bool {
        step.cursor > self.floor || (self.has_history && step.is_stored)
    }

    pub fn session(&self) -> Value {
        json!({"runner": format!("r{}", self.runner), "harness": "pi", "session": "s1"})
    }

    pub fn answers(&mut self, operation: &str, params: &Value) -> Answer {
        let not_offered = || Err(refused("fed_not_exposed"));
        match operation {
            RUNNER => {
                assert_eq!(*params, json!({"harness": "pi", "session": "s1"}));
                Ok(runner(&format!("r{}", self.runner)))
            }
            FEED if self.has_steps => self.feed(params),
            HISTORY if self.has_steps => self.history(params),
            SNAPSHOT if self.has_steps && self.has_snapshots => self.snapshot(params),
            SECTION if self.has_context => self.section(params),
            WHY if self.has_context => self.why(params),
            _ => not_offered(),
        }
    }

    /// Whether the watch is opened.
    pub fn opens(&self, operation: &str, params: &Value) -> Result<(), Failure> {
        match operation {
            FEED_WATCH if self.has_steps && self.has_feed_watch => {
                assert_eq!(*params, json!({"harness": "pi", "session": "s1"}));
                Ok(())
            }
            CONTEXT_WATCH if self.has_context && self.has_context_watch => {
                if params["sessions"] != json!([self.session()]) {
                    return Err(refused("session_runner_mismatch"));
                }
                Ok(())
            }
            _ => Err(refused("fed_not_exposed")),
        }
    }

    fn feed(&self, params: &Value) -> Answer {
        let names: Vec<&String> = params.as_object().expect("an object").keys().collect();
        let known = ["after", "harness", "limit", "session"];
        assert!(names.iter().all(|name| known.contains(&name.as_str())));
        assert_eq!(
            (&params["harness"], &params["session"]),
            (&json!("pi"), &json!("s1"))
        );
        let after = match params.get("after") {
            None => self.floor,
            Some(after) => {
                let after = after.as_str().expect("a text");
                let (epoch, after) = after[1..].split_once('-').expect("as it was given");
                if epoch != self.epoch.to_string() {
                    return Err(refused("invalid_request"));
                }
                let after: u64 = after.parse().expect("a number");
                if after < self.floor {
                    return Err(refused("cursor_expired"));
                }
                after
            }
        };
        // A page looks through so many entries of all chats, so one of this chat can be empty.
        let end = self.head.min(after + self.page as u64);
        let mut steps: Vec<&Truth> = (self.steps.iter())
            .filter(|step| step.cursor > after && step.cursor <= end)
            .collect();
        steps.sort_by_key(|step| step.cursor);
        let more = json!({"harness": "pi", "session": "s1", "source": "file"});
        let rows: Vec<Value> = steps
            .iter()
            .map(|step| {
                let row = with(step.row(), more.clone());
                with(row, json!({"cursor": self.cursor(step.cursor)}))
            })
            .collect();
        let next = (end < self.head).then(|| self.cursor(end));
        Ok(page(&rows, next.as_deref(), &self.cursor(self.head)))
    }

    fn history(&mut self, params: &Value) -> Answer {
        let mut expected = json!({"harness": "pi", "session": "s1"});
        let before = params.get("before_cursor");
        if let Some(before) = before {
            expected = with(expected, json!({"before_cursor": before, "limit": 500}));
        }
        assert_eq!(*params, expected);
        if !self.has_history {
            return Err(refused("unknown_harness"));
        }
        if before.is_some() && !self.goes_back {
            return Err(refused("malformed"));
        }
        self.is_between |= before.is_none();
        let stored: Vec<&Truth> = self.steps.iter().filter(|step| step.is_stored).collect();
        let mut dated: Vec<&Truth> = stored
            .iter()
            .copied()
            .filter(|step| !step.has_no_time)
            .collect();
        dated.sort_by_key(|step| step.at);
        let (end, most) = match before.map(|before| before.as_u64().expect("a number")) {
            None => (dated.len(), self.newest),
            Some(before) => match dated.iter().position(|step| step.number == before) {
                Some(end) => (end, self.earlier),
                None => return Err(refused("invalid_request")),
            },
        };
        let from = end.saturating_sub(most);
        let rows: Vec<Value> = (dated[from..end].iter())
            .map(|step| with(step.row(), json!({"cursor": step.number})))
            .collect();
        Ok(
            json!({"result": {"harness": "pi", "session": "s1", "steps": rows, "earlier_steps": from > 0,
            "undated_steps": stored.len() - dated.len()}}),
        )
    }

    fn snapshot(&self, params: &Value) -> Answer {
        let mut expected = json!({"harness": "pi", "session": "s1"});
        let before = params
            .get("before")
            .map(|before| before.as_str().expect("a text"));
        if let Some(before) = before {
            expected = with(expected, json!({"before": before, "limit": 500}));
        }
        assert_eq!(*params, expected);
        if before.is_some() && !self.goes_back {
            return Err(refused("malformed"));
        }
        let readable: Vec<_> = self
            .steps
            .iter()
            .filter(|step| self.can_show(step))
            .collect();
        let mut dated: Vec<_> = readable
            .iter()
            .copied()
            .filter(|step| !step.has_no_time)
            .collect();
        dated.sort_by_key(|step| step.at);
        let token = |step: &Truth| format!("page {} {}", self.epoch, step.id);
        let (end, most) = match before {
            None => (dated.len(), self.newest),
            Some(before) => match dated.iter().position(|step| token(step) == before) {
                Some(end) => (end, self.earlier),
                None => return Err(refused("cursor_expired")),
            },
        };
        let from = end.saturating_sub(most);
        let steps: Vec<_> = dated[from..end].iter().map(|step| step.row()).collect();
        let mut result = json!({"harness": "pi", "session": "s1", "steps": steps,
            "earlier_steps": from > 0, "through": self.cursor(self.head), "undated_steps": readable.len() - dated.len()});
        if from > 0 {
            result["next"] = token(dated[from]).into();
        }
        if dated[from..end].iter().all(|step| step.input == 0)
            && let Some(prompt) = dated[..from].iter().rev().find(|step| step.input > 0)
        {
            let mut latest = json!({"prompt": prompt.input + prompt.read.unwrap_or(0), "occurred_at_ms": prompt.at});
            if prompt.is_estimate {
                latest["estimated"] = json!(["input"]);
            }
            result["latest_prompt"] = latest;
        }
        Ok(json!({"result": result}))
    }

    fn section(&self, params: &Value) -> Answer {
        if params["session"] != self.session() {
            return Err(refused("session_runner_mismatch"));
        }
        if params["section"] == "summarizer" {
            assert_eq!(params.as_object().expect("an object").len(), 2);
            return Ok(self.summarizer());
        }
        assert_eq!(params["section"], "token_breakdown");
        let version = format!("v{}", self.total);
        if params.get("if_version") == Some(&json!(version)) {
            return Ok(json!({"result": {"state": "unchanged", "version": version}}));
        }
        if !self.is_managed {
            return Ok(not_managed());
        }
        Ok(breakdown(self.total, &version))
    }

    pub fn summarizer(&self) -> Value {
        summarizer(match self.summary % 5 {
            0 => json!({"state": "idle", "unsummarized_messages": self.summary}),
            1 => {
                json!({"state": "running", "wrapup": {"done_messages": self.summary, "total_messages": 1_000_000}})
            }
            2 => json!({"state": "paused", "until_ms": self.summary}),
            3 => {
                json!({"state": "paused", "until_ms": self.summary, "cause": {"code": "no_model", "message": "Allow it."}})
            }
            _ => json!({"state": "waiting", "on": "account", "until_ms": self.summary}),
        })
    }

    fn why(&mut self, params: &Value) -> Answer {
        if params["session"] != self.session() {
            return Err(refused("session_runner_mismatch"));
        }
        let views = params["views"].as_array().expect("a list");
        assert!(!views.is_empty() && views.len() <= 100);
        let (mut decisions, mut missing) = (Vec::new(), Vec::new());
        for view in views.iter().map(|view| view.as_u64().expect("a number")) {
            if self.forgotten.contains(&view) {
                missing.push(view);
            } else {
                decisions.push(json!({"view_version": view, "cause": format!("cause {view}"), "status": "applied"}));
            }
        }
        Ok(json!({"result": {"state": "ready", "decisions": decisions, "missing": missing}}))
    }
}
