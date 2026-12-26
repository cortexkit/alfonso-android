//! One chat as its computer serves it: a list of entries that is read in pieces, and that somebody can watch.
//!
//! **What was there from the start is stored nowhere.** Ten thousand messages would lie in the memory of the app that is being
//! measured, where a real chat never does: they are on the computer. So each is worked out anew from its number whenever it's asked for.
//!
//! The answers have the form of Chat Views, see `phone-chat/src/fakes/list.rs`, which serves the chats of the tests. That one compares the
//! whole chat after each word. This one runs on the phone beside what is measured, so it only touches what has changed.

use std::collections::VecDeque;

use phone_core::Millis;
use serde_json::{Map, Value, json};

use super::replies::{Called, Happens, Message, Moments, Script, moments};
use super::texts::Texts;

/// An answer has no more than this, but always one entry.
const MOST_BYTES: usize = 256 * 1024;

/// Whoever has missed more changes than this gets the newest entries instead.
const MOST_CHANGES: usize = 60;

/// The most entries that one message has.
const MOST_PARTS: u64 = 16;

/// Of every ten messages, two come from the person's side, seven are calls and one is the reply.
const RHYTHM: u64 = 10;

/// From one message to the next. Ten thousand of them are three weeks.
const APART: Millis = 180_000;

/// The place behind everything, where the chat's own state stands.
const LAST_PLACE: &str = "~~";

#[derive(Clone)]
struct Entry {
    place: String,
    id: String,
    rev: u64,
    kind: &'static str,
    /// Empty for one of which nothing more is expected.
    state: &'static str,
    /// The Simple view has it, too.
    simple: bool,
    message: String,
    /// The number of the message, once it's stored.
    ordinal: Option<u64>,
    turn: u64,
    at: Millis,
    content: Map<String, Value>,
}

impl Entry {
    fn wire(&self) -> Value {
        let mut entry = json!({
            "id": self.id, "rev": self.rev, "kind": self.kind, "place": self.place, "message": self.message,
            "turn": format!("run-{}", self.turn), "atMs": self.at, "content": self.content,
        });
        if !self.state.is_empty() {
            entry["state"] = self.state.into();
        }
        if self.simple {
            entry["simple"] = true.into();
        }
        if let Some(ordinal) = self.ordinal {
            entry["ordinal"] = ordinal.into();
        }
        if let Some(part) = self.content.get("partIndex") {
            entry["part"] = part.to_string().into();
        }
        entry
    }
}

/// What has changed in one moment, for the watches.
#[derive(Default)]
struct News {
    /// The places of the entries in `tail` that are new or other ones.
    changed: Vec<usize>,
    /// Words that were added: the place in `tail`, the version that they were added to, and the words.
    grown: Option<(usize, u64, String)>,
    /// The chat's own state is another one.
    state: bool,
}

/// A reply that is being written.
struct Running {
    left: VecDeque<(Millis, Happens)>,
    began: Millis,
    /// The messages that have begun, with their numbers in the chat.
    messages: Vec<(Message, u64)>,
}

/// Somebody who watches the chat.
pub(super) struct Watch<W> {
    who: W,
    simple: bool,
    /// Up to which number it was told.
    told: u64,
}

pub(super) struct Chat<W> {
    session: String,
    /// The number of the chat, for its words.
    whose: u64,
    /// How many messages it had before anything was played.
    count: u64,
    /// When the last one of those was written.
    ended: Millis,
    /// What was played since, in the order of the places.
    tail: Vec<Entry>,
    /// The number of the last change.
    n: u64,
    state_rev: u64,
    /// Since when it works or rests.
    state_at: Millis,
    running: Option<Running>,
    next: u64,
    runs: u64,
    is_busy: bool,
    pub watches: Vec<Watch<W>>,
}

impl<W: Clone + PartialEq> Chat<W> {
    pub fn new(session: String, whose: u64, count: u64, ended: Millis) -> Self {
        // Every version of what was there from the start is below this one.
        let n = (count + 1) * MOST_PARTS;
        Self {
            session,
            whose,
            count,
            ended,
            tail: Vec::new(),
            n,
            state_rev: n,
            state_at: ended,
            running: None,
            next: count + 1,
            runs: count.div_ceil(RHYTHM),
            is_busy: false,
            watches: Vec::new(),
        }
    }

    // ---- What was there from the start ----

    /// The entries of one message, from its number alone.
    fn message(&self, ordinal: u64) -> Vec<Entry> {
        let texts = Texts {
            whose: self.whose,
            message: ordinal,
        };
        let turn = (ordinal - 1) / RHYTHM + 1;
        let mut parts: Vec<(&'static str, Map<String, Value>)> = Vec::new();
        let call = |parts: &mut Vec<_>, tool: &str, input: Value, title: String| {
            let nth = parts.len();
            let at = self.time(ordinal);
            let content = call(&self.session, ordinal, nth, tool, &input, &title, at, true);
            parts.push(("call", content));
        };
        match (ordinal - 1) % RHYTHM {
            0 => parts.push(("person", person(&texts.question()))),
            1 => {
                parts.push(("passage", passage(0, &texts.comment())));
                parts.push(("thinking", words(1, &texts.thought())));
                let file = texts.file();
                call(
                    &mut parts,
                    "read",
                    json!({"path": file}),
                    format!("Read {file}"),
                );
            }
            2 => {
                let command = texts.command();
                call(
                    &mut parts,
                    "bash",
                    json!({"command": texts.file(), "description": command}),
                    command,
                );
            }
            3 => {
                let file = texts.file();
                let (old, new) = (texts.comment(), texts.thought());
                let input = json!({"path": file, "oldString": old, "newString": new});
                call(&mut parts, "edit", input, format!("Edit {file}"));
            }
            4 => {
                let what = texts.command();
                call(
                    &mut parts,
                    "work",
                    json!({"action": "run", "title": what}),
                    what,
                );
            }
            5 => {
                let input = json!({"agent": "Heron", "message": texts.comment()});
                call(
                    &mut parts,
                    "peer_send",
                    input,
                    format!("Message to Heron {ordinal}"),
                );
            }
            6 => parts.push(("arrival", arrival(&texts.notice()))),
            7 => {
                let title = format!("Show the board {ordinal}");
                call(
                    &mut parts,
                    "board",
                    json!({"verb": "show", "at": ordinal}),
                    title,
                );
            }
            8 => {
                let title = format!("Preview latest-{ordinal}.png");
                call(
                    &mut parts,
                    "preview",
                    json!({"file": format!("latest-{ordinal}.png")}),
                    title,
                );
            }
            _ => parts.push(("passage", passage(0, &texts.reply(turn - 1)))),
        }
        let entry = |(nth, (kind, content))| Entry {
            place: place(ordinal, nth),
            id: id(ordinal, nth),
            rev: ordinal * MOST_PARTS + nth,
            kind,
            state: "",
            simple: is_simple(kind),
            message: format!("m{ordinal}"),
            ordinal: Some(ordinal),
            turn,
            at: self.time(ordinal),
            content,
        };
        (0..).zip(parts).map(entry).collect()
    }

    fn time(&self, ordinal: u64) -> Millis {
        self.ended - (self.count - ordinal.min(self.count)) as Millis * APART
    }

    /// Entries from this place on towards the older ones. The one at the place itself isn't among them.
    fn before(&self, end: &str) -> impl Iterator<Item = Entry> {
        let played = self
            .tail
            .partition_point(|entry| entry.place.as_str() < end);
        let first = ordinal_of(end).unwrap_or(u64::MAX).min(self.count);
        let old = (1..=first).rev().flat_map(|ordinal| {
            let mut entries = self.message(ordinal);
            entries.reverse();
            entries
        });
        let old = old.filter(move |entry| entry.place.as_str() < end);
        self.tail[..played].iter().rev().cloned().chain(old)
    }

    /// Entries from this place on towards the newer ones, itself among them.
    fn from(&self, begin: &str) -> impl Iterator<Item = Entry> {
        let first = ordinal_of(begin).unwrap_or(u64::MAX).max(1);
        let old = (first..=self.count).flat_map(|ordinal| self.message(ordinal));
        let old = old.filter(move |entry| entry.place.as_str() >= begin);
        let played = self
            .tail
            .partition_point(|entry| entry.place.as_str() < begin);
        old.chain(self.tail[played..].iter().cloned())
    }

    // ---- What somebody asks ----

    fn answer(&self, simple: bool, now: Millis) -> Value {
        let view = if simple { "simple" } else { "full" };
        json!({"log": self.session, "asOf": self.n, "atMs": now, "view": view})
    }

    /// The chat's own state.
    fn state(&self) -> Value {
        let (state, activity) = if self.is_busy {
            ("active", "busy")
        } else {
            ("completed", "idle")
        };
        json!({
            "id": "chat", "rev": self.state_rev, "kind": "chat", "place": LAST_PLACE, "simple": true,
            "content": {
                "acceptsAttachments": false, "acceptedModalities": [], "harness": super::HARNESS,
                "activity": {"atMs": self.state_at, "state": activity},
                "sender": {"interrupt": true, "modes": ["steer", "idle_start"]},
                "lastRun": {"runId": format!("run-{}", self.runs), "state": state},
            },
        })
    }

    /// So many of these as fit into an answer, in the order in which they come.
    fn fits(
        entries: impl Iterator<Item = Entry>,
        simple: bool,
        count: usize,
    ) -> Vec<(String, Value)> {
        let mut bytes = 0;
        let mut fits = Vec::new();
        for entry in entries.filter(|entry| !simple || entry.simple).take(count) {
            let wire = entry.wire();
            bytes += wire.to_string().len();
            if bytes > MOST_BYTES && !fits.is_empty() {
                break;
            }
            fits.push((entry.place, wire));
        }
        fits
    }

    /// The entries before this place. `end` is null for the newest ones, with which the chat's own state comes.
    fn page(&self, simple: bool, count: usize, end: Option<&str>, now: Millis) -> Value {
        let mut found = Self::fits(self.before(end.unwrap_or(LAST_PLACE)), simple, count);
        let mut stretch = json!({});
        // With less than was asked for, there's nothing above them.
        if let Some((first, _)) = found.last()
            && self.before(first).any(|entry| !simple || entry.simple)
        {
            stretch["from"] = first.as_str().into();
        }
        found.reverse();
        let mut entries: Vec<Value> = found.into_iter().map(|(_, wire)| wire).collect();
        match end {
            Some(end) => stretch["before"] = end.into(),
            None => entries.push(self.state()),
        }
        let mut answer = self.answer(simple, now);
        answer["stretches"] = json!([stretch]);
        answer["entries"] = entries.into();
        answer
    }

    fn page_from(&self, simple: bool, count: usize, begin: &str, now: Millis) -> Value {
        let mut found = Self::fits(self.from(begin), simple, count + 1);
        let next = if found.len() > count {
            found.pop()
        } else {
            None
        };
        let is_cut = next.is_some()
            || found.len() < count && {
                // An answer can also be full before it has as many as were asked for.
                let last = found.last().map(|(place, _)| place.clone());
                let mut after = self.from(last.as_deref().unwrap_or(begin));
                after.any(|entry| (!simple || entry.simple) && Some(&entry.place) != last.as_ref())
            };
        let mut stretch = json!({"from": begin});
        let mut entries: Vec<Value> = Vec::new();
        if is_cut {
            let last = found.last().map_or(begin, |(place, _)| place);
            let after = self.from(last).find(|entry| entry.place != last);
            if let Some(after) = after {
                stretch["before"] = after.place.into();
            }
            entries.extend(found.into_iter().map(|(_, wire)| wire));
        } else {
            entries.extend(found.into_iter().map(|(_, wire)| wire));
            entries.push(self.state());
        }
        let mut answer = self.answer(simple, now);
        answer["stretches"] = json!([stretch]);
        answer["entries"] = entries.into();
        answer
    }

    /// An entry by its name, as somebody asks for it who has missed something.
    fn named(&self, id: &str) -> Option<Value> {
        if id == "chat" {
            return Some(self.state());
        }
        let is_it = |entry: &&Entry| entry.id == id;
        if let Some(entry) = self.tail.iter().find(is_it) {
            return Some(entry.wire());
        }
        let ordinal = number_in(id).filter(|ordinal| (1..=self.count).contains(ordinal))?;
        self.message(ordinal).iter().find(is_it).map(Entry::wire)
    }

    pub fn reads(&self, params: &Value, now: Millis) -> Value {
        let simple = params["view"] == "simple";
        if let Some(ids) = params["ids"].as_array() {
            let mut answer = self.answer(simple, now);
            let mut never = Vec::new();
            let mut entries = Vec::new();
            for id in ids.iter().filter_map(Value::as_str) {
                match self.named(id) {
                    Some(entry) => entries.push(entry),
                    None => never.push(id),
                }
            }
            answer["entries"] = entries.into();
            answer["neverSeen"] = never.into();
            return answer;
        }
        let count = count_of(params);
        if let Some(before) = params["before"].as_str() {
            return self.page(simple, count, Some(before), now);
        }
        if let Some(from) = params["after"].as_str() {
            return self.page_from(simple, count, from, now);
        }
        if let Some(around) = params["around"].as_str().or(params["aroundCall"].as_str()) {
            // The keys of calls and the names of entries have the number of the message in them.
            let ordinal = number_in(around.rsplit(':').next().unwrap_or(around));
            let Some(ordinal) = ordinal.filter(|its| (1..self.next).contains(its)) else {
                let mut answer = self.answer(simple, now);
                answer["neverSeen"] = json!([around]);
                return answer;
            };
            let begin = Self::fits(self.before(&place(ordinal, 0)), simple, count / 2);
            let begin = begin
                .last()
                .map_or_else(|| place(ordinal, 0), |(place, _)| place.clone());
            return self.page_from(simple, count, &begin, now);
        }
        self.page(simple, count, None, now)
    }

    /// Somebody watches from now on. Returns the first thing that they hear.
    pub fn opens(&mut self, who: W, params: &Value, now: Millis) -> Value {
        let simple = params["view"] == "simple";
        self.watches.push(Watch {
            who,
            simple,
            told: self.n,
        });
        let after = params["after"]
            .as_u64()
            .filter(|_| params["log"] == self.session.as_str());
        // Whoever has a number from the time before anything was played has missed nothing of the old messages: those never change.
        let is_known = |after: &u64| ((self.count + 1) * MOST_PARTS..=self.n).contains(after);
        if let Some(after) = after.filter(is_known) {
            let new = self.tail.iter();
            let new = new.filter(|entry| entry.rev > after && (!simple || entry.simple));
            let mut new: Vec<Value> = new.map(Entry::wire).collect();
            if new.len() <= MOST_CHANGES {
                new.push(self.state());
                let mut answer = self.answer(simple, now);
                answer["after"] = after.into();
                answer["entries"] = new.into();
                return answer;
            }
        }
        self.page(simple, count_of(params), None, now)
    }

    /// What tells the watches that they still stand. A computer does that every twenty seconds.
    pub fn signs(&self, now: Millis) -> Vec<(W, Value)> {
        let signs = self.watches.iter().map(|watch| {
            let mut sign = self.answer(watch.simple, now);
            sign["asOf"] = watch.told.into();
            sign["after"] = watch.told.into();
            (watch.who.clone(), sign)
        });
        signs.collect()
    }

    // ---- What is played ----

    /// A reply begins now. `false` while another one is being written.
    pub fn plays(&mut self, script: Script, now: Millis) -> bool {
        if self.running.is_some() {
            return false;
        }
        // The number of the person's message, which this script begins with.
        let left: Moments = moments(script, self.whose * 1_000_000 + self.next);
        self.running = Some(Running {
            left: left.into(),
            began: now,
            messages: Vec::new(),
        });
        true
    }

    /// When the next thing of the reply happens.
    pub fn due(&self) -> Option<Millis> {
        let running = self.running.as_ref()?;
        running.left.front().map(|(at, _)| running.began + at)
    }

    /// What is left of the reply happens at once.
    pub fn stops(&mut self) -> Vec<(W, Value)> {
        let Some(running) = &self.running else {
            return Vec::new();
        };
        let now = running
            .left
            .back()
            .map_or(running.began, |(at, _)| running.began + at);
        self.goes_on(now)
    }

    /// Lets the reply go on until now, and returns what the watches hear: one notice for each thing that happens.
    pub fn goes_on(&mut self, now: Millis) -> Vec<(W, Value)> {
        let mut heard = Vec::new();
        while let Some(due) = self.due().filter(|due| *due <= now) {
            while self.due() == Some(due) {
                let Some(what) = self.running.as_mut().and_then(|its| its.left.pop_front()) else {
                    break;
                };
                let news = self.happens(what.1, due);
                heard.extend(self.notices(&news, due));
            }
            if self.running.as_ref().is_some_and(|its| its.left.is_empty()) {
                self.running = None;
            }
        }
        heard
    }

    fn notices(&mut self, news: &News, now: Millis) -> Vec<(W, Value)> {
        let n = self.n;
        let mut all = Vec::new();
        for at in 0..self.watches.len() {
            let Watch { who, simple, told } = &self.watches[at];
            let is_seen = |place: &usize| !simple || self.tail[*place].simple;
            let mut notice = self.answer(*simple, now);
            notice["after"] = (*told).into();
            let changed = news.changed.iter().filter(|place| is_seen(place));
            let mut entries: Vec<Value> = changed.map(|place| self.tail[*place].wire()).collect();
            if news.state {
                entries.push(self.state());
            }
            notice["entries"] = entries.into();
            if let Some((place, onto, text)) = &news.grown
                && is_seen(place)
            {
                let entry = &self.tail[*place];
                notice["growth"] =
                    json!([{"id": entry.id, "rev": entry.rev, "onto": onto, "text": text}]);
            }
            all.push((who.clone(), notice));
            self.watches[at].told = n;
        }
        all
    }

    fn happens(&mut self, what: Happens, now: Millis) -> News {
        let mut news = News::default();
        match what {
            Happens::Sent(text) => {
                self.runs += 1;
                let its = self.ordinal(Message::Sent);
                news.changed
                    .push(self.puts(its, 0, "person", "", person(&text), now));
            }
            Happens::Busy | Happens::Idle => {
                self.is_busy = what == Happens::Busy;
                self.state_at = now;
                self.n += 1;
                self.state_rev = self.n;
                news.state = true;
            }
            Happens::Thinks(message, nth, text) => {
                self.writes(message, nth, "thinking", text, now, &mut news)
            }
            Happens::Says(message, nth, text) => {
                self.writes(message, nth, "passage", text, now, &mut news)
            }
            Happens::Calls(message, nth, Called { tool, title }) => {
                let its = self.ordinal(message);
                // A call ends the passage before it.
                for place in self.of_message(its) {
                    if self.tail[place].state == "writing" {
                        self.changes(place, |entry| entry.state = "");
                        news.changed.push(place);
                    }
                }
                let input = if tool == "bash" {
                    json!({"command": format!("diff route.md draft.md # {its}"), "description": format!("{title} {its}")})
                } else {
                    json!({"path": format!("notes/{its}/{title}")})
                };
                let content = call(
                    &self.session,
                    its,
                    nth as usize,
                    tool,
                    &input,
                    &format!("{title} {its}"),
                    now,
                    false,
                );
                news.changed
                    .push(self.puts(its, nth.into(), "call", "running", content, now));
            }
            Happens::Returned(message, nth) => {
                let its = self.ordinal(message);
                let id = id(its, nth.into());
                if let Some(place) = self.tail.iter().position(|entry| entry.id == id) {
                    self.changes(place, |entry| {
                        entry.state = "";
                        entry.content.insert("finishedAtMs".into(), now.into());
                        entry.content.insert("outputBytes".into(), 197.into());
                    });
                    news.changed.push(place);
                }
            }
            Happens::Stored(message) => {
                let its = self.ordinal(message);
                for place in self.of_message(its) {
                    self.changes(place, |entry| {
                        entry.state = "";
                        entry.ordinal = Some(its);
                        if entry.kind != "person" {
                            let step = json!({"completedAtMs": now, "replyMethod": "text"});
                            entry.content.insert("step".into(), step);
                        }
                    });
                    news.changed.push(place);
                }
            }
        }
        news
    }

    /// More words at the end of one that is being written, or the first ones.
    fn writes(
        &mut self,
        message: Message,
        nth: u32,
        kind: &'static str,
        text: String,
        now: Millis,
        news: &mut News,
    ) {
        let its = self.ordinal(message);
        let id = id(its, nth.into());
        let Some(place) = self.tail.iter().position(|entry| entry.id == id) else {
            let content = if kind == "passage" {
                passage(nth, &text)
            } else {
                words(nth, &text)
            };
            news.changed
                .push(self.puts(its, nth.into(), kind, "writing", content, now));
            return;
        };
        let onto = self.tail[place].rev;
        self.changes(place, |entry| {
            if let Some(Value::String(words)) = entry.content.get_mut("text") {
                words.push_str(&text);
            }
        });
        news.grown = Some((place, onto, text));
    }

    /// The number of this message of the reply. It gets the next one when it begins.
    fn ordinal(&mut self, message: Message) -> u64 {
        let Some(running) = &mut self.running else {
            return self.next;
        };
        if let Some((_, its)) = running.messages.iter().find(|(one, _)| *one == message) {
            return *its;
        }
        let its = self.next;
        self.next += 1;
        running.messages.push((message, its));
        its
    }

    fn of_message(&self, ordinal: u64) -> Vec<usize> {
        let name = format!("m{ordinal}");
        let all = self.tail.iter().enumerate();
        all.filter(|(_, entry)| entry.message == name)
            .map(|(place, _)| place)
            .collect()
    }

    fn changes(&mut self, place: usize, how: impl FnOnce(&mut Entry)) {
        self.n += 1;
        let entry = &mut self.tail[place];
        how(entry);
        entry.rev = self.n;
    }

    /// A new entry. The messages begin one after the other, so it's always the last one.
    fn puts(
        &mut self,
        ordinal: u64,
        nth: u64,
        kind: &'static str,
        state: &'static str,
        content: Map<String, Value>,
        now: Millis,
    ) -> usize {
        self.n += 1;
        self.tail.push(Entry {
            place: place(ordinal, nth),
            id: id(ordinal, nth),
            rev: self.n,
            kind,
            state,
            simple: is_simple(kind),
            message: format!("m{ordinal}"),
            ordinal: None,
            turn: self.runs,
            at: now,
            content,
        });
        self.tail.len() - 1
    }

    /// Somebody has gone. `is_there` says who hasn't.
    pub fn keeps(&mut self, is_there: impl Fn(&W) -> bool) {
        self.watches.retain(|watch| is_there(&watch.who));
    }
}

fn place(ordinal: u64, nth: u64) -> String {
    format!("{ordinal:010}.{nth:05}")
}

fn id(ordinal: u64, nth: u64) -> String {
    format!("m{ordinal}#k{nth}")
}

/// The message in which this place is. `None` for the end of the chat.
fn ordinal_of(place: &str) -> Option<u64> {
    place.split('.').next()?.parse().ok()
}

/// The number of the message in the name of an entry, of a message or of a call.
fn number_in(name: &str) -> Option<u64> {
    let name = name.strip_prefix('m')?;
    let digits = name
        .find(|one: char| !one.is_ascii_digit())
        .unwrap_or(name.len());
    name[..digits].parse().ok()
}

fn count_of(params: &Value) -> usize {
    let count = params["count"].as_u64().unwrap_or(30);
    count.clamp(1, 200) as usize
}

fn is_simple(kind: &str) -> bool {
    matches!(kind, "person" | "passage")
}

fn object(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(object) => object,
        _ => Map::new(),
    }
}

fn person(text: &str) -> Map<String, Value> {
    let part = json!({"partIndex": 0, "partKey": "0", "text": text, "type": "text"});
    object(json!({"text": text, "parts": [part]}))
}

/// What the computer itself says to the Fonso.
fn arrival(text: &str) -> Map<String, Value> {
    let part = json!({"partIndex": 0, "partKey": "0", "text": text, "type": "text"});
    object(json!({"text": text, "parts": [part], "sentBy": {"kind": "module", "name": "Harbour"}}))
}

fn words(nth: u32, text: &str) -> Map<String, Value> {
    object(json!({"text": text, "partIndex": nth, "step": {}}))
}

/// The Fonso has no tool to speak with: its words are its replies.
fn passage(nth: u32, text: &str) -> Map<String, Value> {
    object(json!({"text": text, "partIndex": nth, "final": true, "step": {"replyMethod": "text"}}))
}

#[allow(
    clippy::too_many_arguments,
    reason = "each of them is one member of the entry"
)]
fn call(
    session: &str,
    ordinal: u64,
    nth: usize,
    tool: &str,
    input: &Value,
    title: &str,
    at: Millis,
    is_over: bool,
) -> Map<String, Value> {
    let mut content = json!({
        "tool": tool, "callId": format!("call_{ordinal}_{nth}"), "callKey": format!("{session}:m{ordinal}.{nth}"),
        "partIndex": nth, "input": input, "inputTruncatedFields": [], "arguments": input.to_string(), "argumentsTruncated": false,
        "startedAtMs": at, "step": {}, "detail": false, "record": {"title": title, "outcome": "success"},
    });
    if is_over {
        content["finishedAtMs"] = (at + 2_000).into();
        content["outputBytes"] = (100 + ordinal % 900).into();
    }
    object(content)
}
