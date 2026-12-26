//! The service that keeps the reviews, as the recordings and their README describe it. It's strict where the real one is:
//! a set is taken as a whole or not at all, a number is taken once, and the same number with other bytes is refused.
//!
//! The tests of `phone-core` use it as well.

use std::collections::BTreeMap;

use phone_notes::{Millis, Refusal};
use serde_json::{Value, json};

pub const FONSO: &str = "agent_juniper";

#[derive(Clone, Debug)]
pub struct Review {
    pub id: String,
    pub agent: String,
    subject: Value,
    rounds: Vec<Value>,
    pub notes: Vec<Value>,
    created: Millis,
    updated: Millis,
    events: Vec<Value>,
    replies: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Computer {
    /// The first part of the ids of its reviews.
    pub name: String,
    /// The oldest first.
    pub reviews: Vec<Review>,
    /// What each number was used for: the request without it, and the answer.
    receipts: BTreeMap<String, (String, Value)>,
    /// A cursor belongs to one computer, and this counts the moves between them.
    pub place: u32,
    /// How often the Fonso has moved.
    pub moves: i64,
    /// Its own clock.
    pub clock: Millis,
    /// So many reviews are on a page of the list.
    pub page: usize,
    /// Every refusal with this code instead of an answer to a change.
    pub refuses: Option<(String, Value)>,
    pub is_moving: bool,
    /// The computer that the Fonso has left still has something of it. That's rare.
    pub is_released: bool,
    /// Attachments that aren't text.
    pub no_text: bool,
    /// The longest text.
    pub limit: usize,
    pub served: Vec<(String, Value)>,
    /// How often each word of the random world was taken, in whatever way.
    pub said: BTreeMap<String, usize>,
    /// So many marks were taken from a phone.
    pub marked: usize,
    /// The copies that can be loaded, by their checksum.
    pub copies: BTreeMap<String, String>,
}

/// The words that a random world has given to its items: each begins with "word", ends with a semicolon, and stands
/// nowhere else.
pub fn words_in(text: &str) -> Vec<String> {
    (text.split("word").skip(1))
        .filter_map(|rest| rest.split_once(';'))
        .map(|(number, _)| format!("word{number};"))
        .collect()
}

pub type Served = Result<Value, Refusal>;

fn refuse(code: &str, detail: Value) -> Refusal {
    Refusal {
        code: code.to_owned(),
        detail: (!detail.is_null()).then(|| detail.to_string()),
    }
}

impl Review {
    pub fn whole(&self) -> Value {
        json!({
            "id": self.id, "agentId": self.agent, "askId": null, "subject": self.subject,
            "openedBy": { "kind": "user" }, "createdAtMs": self.created, "updatedAtMs": self.updated,
            "rounds": self.rounds, "notes": self.notes,
        })
    }

    fn note(&mut self, id: &str) -> Option<&mut Value> {
        self.notes.iter_mut().find(|note| note["id"] == id)
    }

    fn happens(&mut self, kind: &str, at: Millis, body: Value) {
        self.updated = at;
        self.events
            .push(json!({ "kind": kind, "atMs": at, "body": body }));
    }

    pub fn answers(&mut self, note: &str, author: Value, text: &str, at: Millis) -> String {
        self.replies += 1;
        let id = format!("r{}", self.replies);
        let reply = json!({ "id": id, "author": author, "text": text, "createdAtMs": at });
        let its = self.note(note).expect("a note");
        its["replies"].as_array_mut().expect("replies").push(reply);
        let body = json!({
            "note": note, "reply": id, "author": author, "text": text, "createdAtMs": at,
        });
        self.happens("reply", at, body);
        id
    }

    pub fn marks(&mut self, note: &str, author: Value, state: &str, reason: Value, at: Millis) {
        let its = self.note(note).expect("a note");
        its["state"] = state.into();
        its["reason"] = reason.clone();
        its["stateBy"] = author.clone();
        its["stateAtMs"] = at.into();
        let body = json!({ "note": note, "state": state, "reason": reason, "by": author });
        self.happens("state", at, body);
    }

    fn round(&mut self, params: &Value, author: Value, at: Millis) -> Value {
        let number = self.rounds.len() + 1;
        let mut ids = Vec::new();
        let mut names = serde_json::Map::new();
        for note in params["notes"].as_array().into_iter().flatten() {
            let id = format!("n{}", self.notes.len() + 1);
            if let Some(client) = note["clientNoteId"].as_str() {
                names.insert(client.to_owned(), id.clone().into());
            }
            self.notes.push(json!({
                "id": id, "clientNoteId": note["clientNoteId"], "round": number, "author": author,
                "kind": note["kind"], "anchor": note["anchor"],
                "text": note["text"].as_str().unwrap_or_default(), "replacement": note["replacement"],
                "severity": null, "attachments": [], "state": "open", "reason": null, "stateBy": null,
                "stateAtMs": null, "createdAtMs": at, "replies": [],
            }));
            ids.push(id);
        }
        self.rounds.push(json!({
            "number": number, "version": params["version"], "sender": author, "createdAtMs": at,
            "sendId": params["sendId"], "hasSnapshot": true, "delivery": { "state": "pending" },
            "snapshot": {
                "state": "stored", "artifactId": format!("art-{}", params["version"].as_str().unwrap_or("")),
                "sha256": params["version"], "sizeBytes": 1,
            },
        }));
        self.subject["sha256"] = params["version"].clone();
        self.happens("round", at, json!({ "round": number, "notes": ids }));
        names.into()
    }
}

impl Computer {
    pub fn new() -> Self {
        Self {
            name: "rv".to_owned(),
            page: 50,
            limit: 8_192,
            clock: 1_700_000_000_000,
            ..Self::default()
        }
    }

    pub fn review(&mut self, id: &str) -> &mut Review {
        let review = self.reviews.iter_mut().find(|review| review.id == id);
        review.expect("a review")
    }

    pub fn newest(&mut self) -> &mut Review {
        self.reviews.last_mut().expect("a review")
    }

    /// Somebody else begins a review with these notes: the Fonso, or the person with another device.
    pub fn begins(&mut self, subject: Value, notes: Value, author: Value) -> String {
        self.clock += 1;
        let id = format!("{}_{}", self.name, self.reviews.len() + 1);
        let version = subject["sha256"].clone();
        let mut review = Review {
            id: id.clone(),
            agent: FONSO.to_owned(),
            subject,
            rounds: Vec::new(),
            notes: Vec::new(),
            created: self.clock,
            updated: self.clock,
            events: Vec::new(),
            replies: 0,
        };
        let params = json!({ "notes": notes, "version": version, "sendId": format!("other-{id}") });
        review.round(&params, author, self.clock);
        self.reviews.push(review);
        self.has_copies();
        id
    }

    fn takes_words(&mut self, params: &Value) {
        for word in words_in(&params.to_string()) {
            *self.said.entry(word).or_default() += 1;
        }
    }

    /// The Fonso moves to another computer. Everything goes along but the places in the events.
    pub fn moves(&mut self) {
        self.place += 1;
        self.moves += 1;
    }

    /// The Fonso leaves, and comes back at once.
    pub fn leaves_and_comes_back(&mut self) {
        self.moves += 2;
    }

    /// A question's answer with notes for this review.
    pub fn verdict(&mut self, review: &str, round: &str) {
        self.clock += 1;
        let round: Value = serde_json::from_str(round).expect("JSON");
        let members: Vec<&String> = round.as_object().expect("an object").keys().collect();
        assert_eq!(
            members,
            ["notes"],
            "the service drops everything else without a word"
        );
        self.takes_words(&round);
        let at = self.clock;
        let its = self.review(review);
        let version = its.subject["sha256"].clone();
        let params =
            json!({ "notes": round["notes"], "version": version, "sendId": "of-the-answer" });
        its.round(&params, json!({ "kind": "user" }), at);
        self.has_copies();
    }

    /// The rounds say how long the copies are that can be loaded.
    fn has_copies(&mut self) {
        for review in &mut self.reviews {
            for round in &mut review.rounds {
                let version = round["version"].as_str().unwrap_or_default();
                if let Some(copy) = self.copies.get(version) {
                    round["snapshot"]["sizeBytes"] = copy.len().into();
                }
            }
        }
    }

    /// What a computer answers that the Fonso has left. Its review has gone along, and here there is no trace of it.
    pub fn serves_without_the_fonso(&mut self, operation: &str, params: &str) -> Served {
        let params: Value = serde_json::from_str(params).expect("JSON");
        self.served.push((operation.to_owned(), params));
        match operation {
            "review.list" => Ok(json!({ "reviews": [], "nextCursor": null })),
            _ if self.is_released => Err(refuse("agent_move_released", Value::Null)),
            "review.create" => Err(refuse("agent_move_released", Value::Null)),
            _ => Err(refuse("review_not_found", Value::Null)),
        }
    }

    pub fn serves(&mut self, operation: &str, params: &str) -> Served {
        let params: Value = serde_json::from_str(params).expect("JSON");
        self.served.push((operation.to_owned(), params.clone()));
        match operation {
            "review.list" => self.list(&params),
            "review.get" => self.find(&params).map(|review| review.whole()),
            "review.watch" => self.watch(&params),
            _ => self.change(operation, &params),
        }
    }

    fn find(&mut self, params: &Value) -> Result<&mut Review, Refusal> {
        let id = params["review"].as_str().expect("a review").to_owned();
        (self.reviews.iter_mut().find(|review| review.id == id))
            .ok_or_else(|| refuse("review_not_found", Value::Null))
    }

    fn list(&mut self, params: &Value) -> Served {
        let subject = &params["subject"];
        if self.no_text && subject["kind"] == "artifact" {
            return Err(refuse("invalid_subject", json!({ "mime": "image/png" })));
        }
        let fits = |review: &&Review| {
            let is_agents = params["agent"].is_null() || params["agent"] == *review.agent;
            let its = subject.as_object().expect("a subject");
            is_agents
                && its
                    .iter()
                    .all(|(name, value)| review.subject[name] == *value)
        };
        let all: Vec<&Review> = self.reviews.iter().rev().filter(fits).collect();
        let from = match params["cursor"].as_str() {
            None => 0,
            Some(cursor) => (cursor.strip_prefix("from-"))
                .and_then(|from| from.parse().ok())
                .ok_or_else(|| refuse("invalid_cursor", json!({ "reason": "malformed" })))?,
        };
        let rows: Vec<Value> = (all.iter().skip(from).take(self.page))
            .map(|review| {
                json!({
                    "id": review.id, "agentId": review.agent, "subject": review.subject,
                    "createdAtMs": review.created, "updatedAtMs": review.updated,
                })
            })
            .collect();
        let next = from + rows.len();
        let cursor = (next < all.len()).then(|| format!("from-{next}"));
        Ok(json!({ "reviews": rows, "nextCursor": cursor }))
    }

    fn watch(&mut self, params: &Value) -> Served {
        const PAGE: usize = 3;
        let place = self.place;
        let review = self.find(params)?;
        let refused = |reason: &str| Err(refuse("invalid_cursor", json!({ "reason": reason })));
        let from: usize = match params["cursor"].as_str() {
            None => 0,
            Some(cursor) => {
                let parts: Vec<&str> = cursor.split(':').collect();
                let [id, its_place, seq] = parts[..] else {
                    return refused("malformed");
                };
                if id != review.id {
                    return refused("other_review");
                }
                if its_place != place.to_string() {
                    return refused("ahead");
                }
                seq.parse().expect("a number")
            }
        };
        let events: Vec<&Value> = review.events.iter().skip(from).take(PAGE).collect();
        let to = from + events.len();
        Ok(json!({
            "review": review.id, "cursor": format!("{}:{place}:{to}", review.id),
            "events": events, "more": to < review.events.len(),
        }))
    }

    fn change(&mut self, operation: &str, params: &Value) -> Served {
        let number = params["sendId"].as_str().expect("a number").to_owned();
        let mut content = params.clone();
        content["operation"] = operation.into();
        // As text: another order of the notes is another content.
        let content = content.to_string();
        if self.is_moving {
            return Err(refuse("agent_move_frozen", Value::Null));
        }
        // The number comes before everything else.
        if let Some((known, answer)) = self.receipts.get(&number) {
            if *known != content {
                return Err(refuse(
                    "send_id_conflict",
                    json!({ "operation": operation }),
                ));
            }
            let mut answer = answer.clone();
            answer["replayed"] = true.into();
            return Ok(answer);
        }
        if let Some((code, detail)) = &self.refuses {
            return Err(refuse(code, detail.clone()));
        }
        self.check(operation, params)?;
        self.takes_words(params);
        self.marked += params["states"].as_array().map_or(0, Vec::len);
        self.clock += 1;
        let at = self.clock;
        let person = json!({ "kind": "user" });
        if operation == "review.create" {
            let id = format!("{}_{}", self.name, self.reviews.len() + 1);
            self.reviews.push(Review {
                id,
                agent: params["agent"].as_str().unwrap_or(FONSO).to_owned(),
                subject: params["subject"].clone(),
                rounds: Vec::new(),
                notes: Vec::new(),
                created: at,
                updated: at,
                events: Vec::new(),
                replies: 0,
            });
        }
        let review = match operation {
            "review.create" => self.newest(),
            _ => self.find(params)?,
        };
        let mut round = params.clone();
        if operation == "review.create" {
            round["version"] = params["subject"]["sha256"].clone();
        }
        let mut names = json!({});
        if params["notes"].is_array() {
            names = review.round(&round, person.clone(), at);
        }
        let mut replies = Vec::new();
        for reply in params["replies"].as_array().into_iter().flatten() {
            let note = reply["note"].as_str().expect("a note");
            let text = reply["text"].as_str().expect("a text");
            let id = review.answers(note, person.clone(), text, at);
            replies.push(json!({ "note": note, "reply": id }));
        }
        for mark in params["states"].as_array().into_iter().flatten() {
            let note = mark["note"].as_str().expect("a note");
            let state = mark["state"].as_str().expect("a state");
            review.marks(note, person.clone(), state, mark["reason"].clone(), at);
        }
        let id = review.id.clone();
        self.has_copies();
        let review = self.review(&id);
        let answer = json!({
            "review": review.whole(), "clientNoteIds": names, "replayed": false,
            "replies": replies, "states": params["states"],
        });
        self.receipts.insert(number, (content, answer.clone()));
        Ok(answer)
    }

    /// Refuses the whole set because of one part.
    fn check(&mut self, operation: &str, params: &Value) -> Result<(), Refusal> {
        let limit = self.limit;
        if self.no_text {
            return Err(refuse("invalid_subject", json!({ "mime": "image/png" })));
        }
        let at = |part: &str, index: usize| json!({ "part": part, "index": index });
        let notes = params["notes"].as_array().cloned().unwrap_or_default();
        for (index, note) in notes.iter().enumerate() {
            let anchor = &note["anchor"];
            if !anchor.is_null() {
                let (first, last) = (&anchor["startLine"], &anchor["endLine"]);
                assert!(first.as_u64() >= Some(1) && last.as_u64() >= first.as_u64());
                assert!(anchor["exact"].as_str().expect("a quote").len() <= 4_096);
            }
            for field in ["text", "replacement"] {
                if note[field].as_str().is_some_and(|text| text.len() > limit) {
                    let mut detail = at("notes", index);
                    detail["field"] = field.into();
                    detail["limit"] = limit.into();
                    return Err(refuse("too_large", detail));
                }
            }
        }
        if operation == "review.create" {
            return Ok(());
        }
        assert_eq!(params["version"].is_null(), notes.is_empty());
        let review = self.find(params)?;
        for (index, reply) in params["replies"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
        {
            if review
                .note(reply["note"].as_str().expect("a note"))
                .is_none()
            {
                return Err(refuse("note_not_found", at("replies", index)));
            }
            if reply["text"].as_str().expect("a text").len() > limit {
                return Err(refuse("too_large", at("replies", index)));
            }
        }
        for (index, mark) in params["states"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
        {
            if review
                .note(mark["note"].as_str().expect("a note"))
                .is_none()
            {
                return Err(refuse("note_not_found", at("states", index)));
            }
            let state = mark["state"].as_str().expect("a state");
            assert!(
                ["open", "done"].contains(&state),
                "a phone can't choose {state}"
            );
        }
        Ok(())
    }
}
