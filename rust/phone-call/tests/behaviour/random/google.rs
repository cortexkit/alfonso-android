//! Google in the random world, the computer's part of a call with Google's voices, and the books about both.
//!
//! Google is a small machine: it says lines that overlap and break off, counts what it costs, asks, repeats itself, loses its
//! connection, and answers when it hears that the call is over. The books are kept from what has really reached the phone, message
//! by message. Nothing in them comes from the crate.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use phone_call::{
    Address, Answer, AskId, CallNumber, CloseId, Event, Kind, Message, Millis, Outcome, PostId,
    SayId,
};
use serde_json::{Value, json};

use super::{Way, World, number, told};
use crate::support::{
    GOOGLES_MODEL, INTERACTION, PASS, SECOND, SECRET, START, attached, body, connected,
    google_answer, offer, refused, says, watch_says,
};

/// How far the clock of each computer is ahead of the phone's steady one.
pub(super) const AHEAD: Millis = START - 10_000;
const PASS_LASTS: Millis = 60 * SECOND;
const LOST: &str =
    "Not passed on: part of what the person said was lost. Ask them to say it again.";

/// One connection on the phone.
#[derive(Clone, Debug)]
pub(super) struct Peer {
    pub number: u32,
    pub call: CallNumber,
    pub kind: Kind,
    /// It was given Google's answer.
    pub is_joined: bool,
    /// Google has said that it carries the call, and the phone hasn't given it up since.
    pub stands: bool,
    /// The phone wants it closed. Whatever Google says now about it comes too late.
    is_closing: bool,
    /// Google has just said that it stands, and what has waited goes out.
    is_fresh: bool,
    /// The call ran before it was made.
    is_again: bool,
    /// Its channel takes nothing.
    is_stuck: bool,
    incoming: VecDeque<(Message, Meaning)>,
    outgoing: VecDeque<(SayId, Message)>,
}

/// What a message of Google means for the books.
#[derive(Clone, Debug)]
enum Meaning {
    Nothing,
    Connects,
    WantsAnother,
    /// Google's last word, perhaps with a count.
    Ends(Option<u64>),
    Costs(u64),
    /// Nobody can read it.
    Noise,
    Piece(Piece),
    Asks(Asks),
}

#[derive(Clone, Debug)]
struct Piece {
    id: String,
    /// "user", "model" or somebody else.
    source: Option<&'static str>,
    part: Part,
}

#[derive(Clone, Debug)]
enum Part {
    Start,
    Final(String),
    Interim,
    Unreadable,
    Stop,
}

#[derive(Clone, Debug)]
struct Asks {
    id: String,
    name: &'static str,
    is_broken: bool,
}

/// A line that Google says piece by piece.
#[derive(Clone, Debug)]
struct Script {
    peer: u32,
    rest: VecDeque<(Message, Piece)>,
}

#[derive(Clone, Debug, Default)]
struct Open {
    began: u64,
    source: Option<&'static str>,
    text: String,
    has_interim: bool,
    has_final: bool,
}

#[derive(Clone, Debug)]
struct Question {
    name: &'static str,
    came: Millis,
    place: u64,
    is_broken: bool,
    /// The phone has asked the computer. What goes again after that is the same question.
    has_left: bool,
    /// How many of its sends may have reached the computer, as far as the phone knows.
    sends: u32,
    /// How often the phone has given an answer for it, on this connection, and how often Google has got one.
    given: u32,
    got: u32,
}

/// What is true about one call with Google's voices.
#[derive(Clone, Debug, Default)]
pub(super) struct Book {
    /// The phone was told that the computer has noted the call.
    pub ran: bool,
    /// The phone has ended it.
    is_closing: bool,
    /// The app has ended, and with it everything that was only in memory.
    is_forgotten: bool,
    /// The computer has said that it will never take a report.
    is_refused: bool,
    /// The end of the last pass, as the phone has to see it.
    pub pass_until: Millis,

    place: u64,
    costs: BTreeSet<u64>,
    open: BTreeMap<String, Open>,
    over: BTreeSet<String>,
    /// Finished lines, by their text, which is never the same twice.
    lines: BTreeMap<String, (u64, bool)>,
    /// Where each broken line began that can be the person's, until the voice has heard of it.
    lost: Vec<u64>,
    /// Some of these the voice has heard of. The phone gives its answers late when there was no connection, and then nobody can
    /// tell from outside which line each of them is about.
    perhaps_lost: Vec<u64>,
    questions: BTreeMap<String, Question>,
    /// How often each thing of the Fonso was given to the channel and taken by it.
    spoken: BTreeMap<String, u32>,

    /// Each report that has left, by its number, and those that the phone knows to be taken.
    sent: BTreeMap<u64, Value>,
    acked: BTreeSet<u64>,

    // The computer's side.
    pass_there: Millis,
    refs: BTreeSet<String>,
    pub is_attached: bool,
    taken: BTreeMap<u64, Value>,
    counted: BTreeSet<u64>,
    written: BTreeSet<String>,
    order: Vec<u64>,
    named: BTreeSet<String>,
    ran_there: BTreeMap<String, Value>,
    says: Vec<(String, String)>,

    /// The `check_replies` whose results the phone has got, and those whose results the voice has got.
    fetched: BTreeSet<String>,
    handed_on: BTreeSet<String>,
}

#[derive(Default)]
pub(super) struct Google {
    pub books: BTreeMap<String, Book>,
    pub peer: Option<Peer>,
    last_peer: u32,
    scripts: Vec<Script>,
    last: u64,
    /// Whose addresses these are.
    addresses: BTreeMap<String, String>,
    used: BTreeSet<String>,
    starts: BTreeMap<AskId, CallNumber>,
    reports: BTreeMap<AskId, (CallNumber, u64, Millis)>,
    /// The sends of the voice's questions, each with the moment at which the phone stops waiting for its end.
    tools: BTreeMap<AskId, (CallNumber, String, Millis)>,
    pub has_clock: bool,
    pub is_too_old: bool,
    /// Google's other model speaks, which hears nothing but the answers to its questions. So it asks for the Fonso's answers.
    pub is_duplex: bool,
}

impl Google {
    pub fn new(has_clock: bool, is_too_old: bool, is_duplex: bool) -> Self {
        Self {
            has_clock,
            is_too_old,
            is_duplex,
            ..Self::default()
        }
    }
}

/// How often things have happened that this part of the world is about.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Count {
    pub ran: u32,
    pub changed_kind: u32,
    pub came_back: u32,
    pub never_came_back: u32,
    pub questions: u32,
    pub answered_by_the_computer: u32,
    pub handed_on_later: u32,
    pub handed_off: u32,
    pub lost_lines: u32,
    pub spoken: u32,
    pub spoken_after_a_loss: u32,
    pub reports_again: u32,
    pub ended_with_a_last_count: u32,
    pub whole_counts: u32,
    pub counts_that_were_cut: u32,
    pub ended_while_preparing: u32,
    pub ended_while_attaching: u32,
    pub ended_while_connecting_again: u32,
    pub ended_with_a_question: u32,
}

impl Count {
    pub fn add(&mut self, other: &Self) {
        for (sum, one) in self.all_mut().into_iter().zip(other.all()) {
            *sum += one;
        }
    }

    pub fn all(&self) -> Vec<u32> {
        let mut copy = *self;
        copy.all_mut().into_iter().map(|count| *count).collect()
    }

    fn all_mut(&mut self) -> Vec<&mut u32> {
        vec![
            &mut self.ran,
            &mut self.changed_kind,
            &mut self.came_back,
            &mut self.never_came_back,
            &mut self.questions,
            &mut self.answered_by_the_computer,
            &mut self.handed_on_later,
            &mut self.handed_off,
            &mut self.lost_lines,
            &mut self.spoken,
            &mut self.spoken_after_a_loss,
            &mut self.reports_again,
            &mut self.ended_with_a_last_count,
            &mut self.whole_counts,
            &mut self.counts_that_were_cut,
            &mut self.ended_while_preparing,
            &mut self.ended_while_attaching,
            &mut self.ended_while_connecting_again,
            &mut self.ended_with_a_question,
        ]
    }
}

impl Open {
    fn can_be_the_persons(&self) -> bool {
        self.source != Some("model")
    }
}

impl Book {
    fn costs(&mut self, number: u64) {
        self.costs.insert(number);
    }

    fn breaks(&mut self, id: &str) {
        let open = self.open.remove(id).expect("it's open");
        self.over.insert(id.to_owned());
        if open.can_be_the_persons() && !self.is_closing {
            self.lost.push(open.began);
        }
    }

    fn breaks_all(&mut self) {
        for id in self.open.keys().cloned().collect::<Vec<_>>() {
            self.breaks(&id);
        }
    }

    fn piece(&mut self, piece: Piece) {
        self.place += 1;
        let Piece { id, source, part } = piece;
        if self.over.contains(&id) || (self.is_closing && !self.open.contains_key(&id)) {
            return;
        }
        let has_a_hole = !self.open.contains_key(&id) && !matches!(part, Part::Start);
        let place = self.place;
        let open = self.open.entry(id.clone()).or_insert_with(|| Open {
            began: place,
            ..Open::default()
        });
        let is_odd = source.is_some_and(|source| {
            source == "narrator" || open.source.is_some_and(|before| before != source)
        });
        open.source = if is_odd { None } else { open.source.or(source) };
        if is_odd || has_a_hole {
            return self.breaks(&id);
        }
        match part {
            Part::Start => {}
            Part::Final(text) => {
                open.text += &text;
                open.has_final = true;
            }
            Part::Interim => open.has_interim = true,
            Part::Unreadable => self.breaks(&id),
            Part::Stop => {
                if open.source.is_none() || (open.has_interim && !open.has_final) {
                    return self.breaks(&id);
                }
                let open = self.open.remove(&id).unwrap();
                self.over.insert(id);
                if !open.text.is_empty() {
                    let is_person = open.source == Some("user");
                    self.lines.insert(open.text, (open.began, is_person));
                }
            }
        }
    }

    /// The computer takes a report, once for each number.
    fn takes(&mut self, report: &Value) {
        let number = report["seq"].as_u64().unwrap();
        if let Some(before) = self.taken.insert(number, report.clone()) {
            assert_eq!(before, *report, "a number never says something else");
            return;
        }
        for event in list(&report["usage"]) {
            let count = event["usage"]["n"].as_u64().unwrap();
            assert!(self.costs.contains(&count), "Google has never said it");
            assert!(self.counted.insert(count), "counted twice");
        }
        for line in list(&report["transcript"]) {
            let text = line["text"].as_str().unwrap().to_owned();
            let (began, is_person) = self.lines[&text];
            assert_eq!(line["speaker"], if is_person { "person" } else { "voice" });
            assert!(self.written.insert(text), "written twice");
            if is_person {
                assert!(
                    self.order.last().is_none_or(|last| *last < began),
                    "in the person's order"
                );
                self.order.push(began);
            }
        }
        for id in list(&report["said"]) {
            let id = id.as_str().unwrap().to_owned();
            assert!(self.spoken.contains_key(&id), "it was never spoken");
            assert!(self.named.insert(id), "named twice");
        }
    }

    /// Whether the computer has everything that has reached the phone.
    fn is_whole(&self) -> bool {
        self.counted == self.costs
            && self.written.iter().eq(self.lines.keys())
            && self.named.iter().eq(self.spoken.keys())
    }
}

fn list(value: &Value) -> &Vec<Value> {
    value.as_array().expect("a list")
}

fn piece_message(id: &str, source: Option<&'static str>, part: &Part) -> Message {
    let kind = match part {
        Part::Start => "start",
        Part::Stop => "stop",
        _ => "delta",
    };
    let mut message = json!({
        "event_type": format!("output.transcript.{kind}"), "transcript_id": id, "source": source,
    });
    let more = match part {
        Part::Start | Part::Stop => return says(&message),
        Part::Final(text) => json!({ "transcription_type": "final", "text": text }),
        Part::Interim => json!({ "transcription_type": "interim", "text": SECRET }),
        Part::Unreadable => json!({ "transcription_type": "final", "text": [SECRET] }),
    };
    let more = more.as_object().unwrap().clone();
    message.as_object_mut().unwrap().extend(more);
    says(&message)
}

impl World {
    /// Whether the call that the phone makes is one with Google's voices.
    pub(super) fn is_googles(&self) -> bool {
        self.current
            .as_ref()
            .is_some_and(|current| current.is_google)
    }

    pub(super) fn stands(&self) -> bool {
        self.google.peer.as_ref().is_some_and(|peer| peer.stands)
    }

    fn next(&mut self) -> u64 {
        self.google.last += 1;
        self.google.last
    }

    // ---- The phone's connection ----

    pub(super) fn makes_an_offer(&mut self, call: CallNumber, kind: Kind) {
        assert!(
            self.google.peer.is_none(),
            "never a second connection{}",
            self.story()
        );
        self.google.last_peer += 1;
        let number = self.google.last_peer;
        let is_again = self
            .current
            .as_ref()
            .is_some_and(|current| current.is_running);
        self.google.peer = Some(Peer {
            number,
            call,
            kind,
            is_joined: false,
            stands: false,
            is_closing: false,
            is_fresh: false,
            is_again,
            is_stuck: self.one_in(40),
            incoming: VecDeque::new(),
            outgoing: VecDeque::new(),
        });
        if !self.one_in(30) {
            let made = (!self.one_in(30)).then(offer);
            let event = Event::Offer(call, made);
            if self.one_in(10) {
                self.later(Way::OfPeer(number, event.clone()));
            }
            self.later(Way::OfPeer(number, event));
        }
    }

    pub(super) fn closes(&mut self, call: CallNumber, close: CloseId) {
        if let Some(peer) = &mut self.google.peer {
            assert_eq!(peer.call, call);
            peer.stands = false;
            peer.is_closing = true;
        }
        // The app would have to hang for this never to be said.
        let peer = self.google.peer.as_ref().map(|peer| peer.number);
        self.later(Way::Closes(peer, close));
    }

    pub(super) fn is_closed(&mut self, number: Option<u32>, close: CloseId) {
        let is_it = |peer: &mut Peer| Some(peer.number) == number;
        if let Some(peer) = self.google.peer.take_if(is_it) {
            // No line goes on over the next connection.
            let book = self.google.books.entry(peer.call.id()).or_default();
            book.breaks_all();
        }
        self.does(Event::Closed(close));
    }

    pub(super) fn posts(&mut self, call: CallNumber, post: PostId, address: Address) {
        let peer = self.google.peer.as_ref().expect("the offer is of this one");
        assert_eq!((peer.call, peer.kind), (call, Kind::Google));
        assert_eq!(self.google.addresses[&address.0], call.id());
        assert!(
            self.google.used.insert(address.0),
            "an address goes once{}",
            self.story()
        );
        if self.one_in(15) {
            return;
        }
        let answer = (!self.one_in(8)).then(google_answer);
        self.arrives(Event::Posted(post, answer));
    }

    pub(super) fn joins(&mut self, call: CallNumber) {
        let chance = if self.is_well {
            9
        } else {
            self.random.below(14)
        };
        let peer = self.google.peer.as_mut().expect("there's a connection");
        assert_eq!(peer.call, call);
        peer.is_joined = true;
        let number = peer.number;
        match chance {
            0 => {}
            1 => self.later(Way::OfPeer(number, Event::Lost(call))),
            _ => self.google_says(connected(), Meaning::Connects),
        }
    }

    fn google_says(&mut self, message: Message, meaning: Meaning) {
        let peer = self.google.peer.as_mut().expect("there's a connection");
        peer.incoming.push_back((message, meaning));
        let number = peer.number;
        self.later(Way::Comes(number));
    }

    /// The next message of Google arrives, in its order and once.
    pub(super) fn comes(&mut self, number: u32) {
        let peer = self
            .google
            .peer
            .as_mut()
            .filter(|peer| peer.number == number);
        let Some((message, meaning)) = peer.and_then(|peer| peer.incoming.pop_front()) else {
            return;
        };
        let now = self.now.steady;
        let peer = self.google.peer.as_mut().unwrap();
        let call = peer.call;
        let is_gone = matches!(meaning, Meaning::WantsAnother | Meaning::Ends(_));
        let book = self.google.books.entry(call.id()).or_default();
        match meaning {
            Meaning::Nothing | Meaning::WantsAnother => {}
            Meaning::Connects if peer.is_closing => {}
            Meaning::Connects => {
                peer.stands = true;
                peer.is_fresh = true;
                self.count.google.came_back += u32::from(peer.is_again);
            }
            Meaning::Ends(count) => {
                if let Some(count) = count {
                    book.costs(count);
                    self.count.google.ended_with_a_last_count += u32::from(book.is_closing);
                }
            }
            Meaning::Costs(count) => book.costs(count),
            Meaning::Noise => {
                book.place += 1;
                if !book.is_closing {
                    book.lost.push(book.place);
                }
            }
            Meaning::Piece(piece) => book.piece(piece),
            Meaning::Asks(asks) => {
                book.place += 1;
                if !book.is_closing && !book.questions.contains_key(&asks.id) {
                    let question = Question {
                        name: asks.name,
                        came: now,
                        place: book.place,
                        is_broken: asks.is_broken,
                        has_left: false,
                        sends: 0,
                        given: 0,
                        got: 0,
                    };
                    book.questions.insert(asks.id, question);
                    self.count.google.questions += 1;
                }
            }
        }
        self.note(format!("  Google: {}", String::from_utf8_lossy(&message.0)));
        let was_running = self
            .current
            .as_ref()
            .is_some_and(|current| current.is_running);
        self.does(Event::Provider(call, message));
        if let Some(peer) = &mut self.google.peer {
            peer.is_fresh = false;
        }
        if is_gone && was_running {
            assert!(!self.stands() || self.current.is_none(), "{}", self.story());
        }
    }

    pub(super) fn says_to_google(&mut self, call: CallNumber, say: SayId, message: Message) {
        let peer = self.google.peer.as_mut().expect("there's a connection");
        assert!(peer.call == call && peer.is_joined);
        let text: Value = serde_json::from_slice(&message.0).unwrap();
        if text["event_type"] == "function_result" {
            let name = text["name"].as_str().unwrap();
            let id = text["call_id"].as_str().unwrap();
            let book = self.google.books.get_mut(&call.id()).unwrap();
            let question = book.questions.get_mut(id).expect("Google has asked it");
            assert_eq!(name, question.name, "never with the prefix");
            question.given += 1;
            let is_new = question.given == 1;
            let place = question.place;
            if is_new && text["result"]["text"] == LOST {
                let is_fresh = self.google.peer.as_ref().unwrap().is_fresh;
                let is_before = |began: &mut u64| *began < place;
                let before = book.lost.len() + book.perhaps_lost.len();
                let sure: Vec<u64> = book.lost.extract_if(.., is_before).collect();
                if is_fresh {
                    book.perhaps_lost.extend(sure);
                    // At least one of them is told now.
                    if let Some(at) = book.perhaps_lost.iter().position(|began| *began < place) {
                        book.perhaps_lost.remove(at);
                    }
                } else {
                    book.perhaps_lost.extract_if(.., is_before).for_each(drop);
                }
                let after = book.lost.len() + book.perhaps_lost.len();
                assert!(after < before, "nothing was lost there{}", told(&self.log));
                self.count.google.lost_lines += 1;
            }
            if is_new && text["is_error"] == false {
                let book = self.google.books.get_mut(&call.id()).unwrap();
                let result = &text["result"]["text"];
                let is_own = book.ran_there.get(id) == Some(result);
                if name == "check_replies" {
                    // Its own, or that of an earlier one for which the voice has never got it.
                    let mut fetched = book.fetched.iter();
                    let from = fetched.find(|from| book.ran_there[*from] == *result);
                    let from = from.expect("somebody has fetched it").clone();
                    assert!(
                        is_own || book.questions[id].sends == 0,
                        "{}",
                        told(&self.log)
                    );
                    assert!(book.handed_on.insert(from), "once{}", told(&self.log));
                } else {
                    assert!(is_own);
                }
                self.count.google.answered_by_the_computer += u32::from(is_own);
                self.count.google.handed_on_later += u32::from(!is_own);
            }
        }
        let peer = self.google.peer.as_mut().unwrap();
        peer.outgoing.push_back((say, message));
        let number = peer.number;
        if !peer.is_stuck {
            self.later(Way::Takes(number));
        }
    }

    /// The channel takes the next message, and Google hears it.
    pub(super) fn takes(&mut self, number: u32) {
        let peer = self
            .google
            .peer
            .as_mut()
            .filter(|peer| peer.number == number);
        let Some(peer) = peer else { return };
        let (call, is_again) = (peer.call, peer.is_again);
        let Some((say, message)) = peer.outgoing.pop_front() else {
            return;
        };
        let text: Value = serde_json::from_slice(&message.0).unwrap();
        let book = self.google.books.get_mut(&call.id()).unwrap();
        match text["event_type"].as_str().unwrap() {
            "function_result" => {
                let question = book.questions.get_mut(text["call_id"].as_str().unwrap());
                let question = question.unwrap();
                question.got += 1;
                assert_eq!(question.got, 1, "one answer{}", told(&self.log));
            }
            "input" => {
                let words = text["content"][0]["text"].as_str().unwrap();
                let (id, _) = book.says.iter().find(|(_, text)| text == words).unwrap();
                let times = book.spoken.entry(id.clone()).or_default();
                *times += 1;
                assert_eq!(*times, 1, "spoken once{}", told(&self.log));
                self.count.google.spoken += 1;
                self.count.google.spoken_after_a_loss += u32::from(is_again);
            }
            "interaction.complete" => {
                if self.is_well || !self.random.one_in(3) {
                    let count = self.next();
                    let last =
                        json!({ "event_type": "interaction.completed", "usage": { "n": count } });
                    self.google_says(says(&last), Meaning::Ends(Some(count)));
                }
            }
            other => panic!("Google doesn't know {other}"),
        }
        self.does(Event::Told(say));
    }

    // ---- What Google does by itself ----

    pub(super) fn google_acts(&mut self) {
        let Some(peer) = self.google.peer.as_ref().filter(|peer| peer.stands) else {
            return;
        };
        let (number, call) = (peer.number, peer.call);
        self.google.scripts.retain(|script| script.peer == number);
        for _ in 0..self.random.below(5) {
            match self.random.below(40) {
                0..=7 => self.begins_a_line(number),
                8..=21 => self.goes_on_with_a_line(),
                22..=27 => {
                    let count = self.next();
                    let kind = self.random.of(&[
                        "usage_update",
                        "usage_update",
                        "interaction.status_update",
                        "output.of.tomorrow",
                    ]);
                    let message =
                        json!({ "event_type": kind, "usage": { "n": count, "x": [1.5] } });
                    self.google_says(says(&message), Meaning::Costs(count));
                }
                28..=34 => self.asks(call),
                35 => {
                    let odd = self.random.of(&[
                        r#"{"event_type":"output.audio.start"}"#,
                        r#"{"event_type":"output.of.tomorrow","text":7}"#,
                        r#"{"event_type":"error","error":{"message":"pineapple"}}"#,
                        r#"{"event_type":"usage_update","usage":"pineapple"}"#,
                        r#"{"event_type":"function_call","call_id":7,"name":"ask","arguments":{}}"#,
                        r#"{"event_type":"interaction.completed","interaction_id":"another"}"#,
                    ]);
                    self.google_says(Message(odd.into()), Meaning::Nothing);
                }
                36 if self.random.one_in(4) => {
                    self.google_says(Message(b"{pineapple".to_vec()), Meaning::Noise);
                }
                37 if self.random.one_in(2) => {
                    let message = json!({ "event_type": "interaction.requires_reconnection" });
                    self.google_says(says(&message), Meaning::WantsAnother);
                }
                38 if self.random.one_in(2) => {
                    self.later(Way::OfPeer(number, Event::Lost(call)));
                }
                39 if self.random.one_in(8) => {
                    let count = self.next();
                    let message =
                        json!({ "event_type": "interaction.cancelled", "usage": { "n": count } });
                    self.google_says(says(&message), Meaning::Ends(Some(count)));
                }
                _ => {}
            }
        }
    }

    fn begins_a_line(&mut self, peer: u32) {
        let number = self.next();
        // Now and then an id comes back that was used before.
        let id = match self.random.one_in(12) {
            true => format!("t{}", self.random.below(number)),
            false => format!("t{number}"),
        };
        let source = self.random.of(&["user", "user", "model"]);
        let mut parts = vec![Part::Start];
        for piece in 0..self.random.below(4) {
            if self.random.one_in(3) {
                parts.push(Part::Interim);
            }
            parts.push(Part::Final(format!("{SECRET} {number}.{piece} ")));
        }
        parts.push(Part::Stop);
        let stated = self.random.below(parts.len() as u64) as usize;
        let mut sources: Vec<_> = (0..parts.len())
            .map(|at| (at == stated || self.random.one_in(3)).then_some(source))
            .collect();
        if self.random.one_in(7) {
            let at = self.random.below(parts.len() as u64) as usize;
            match self.random.below(5) {
                0 => sources[at] = Some(self.random.of(&["user", "model", "narrator"])),
                1 => sources.fill(None),
                2 if at > 0 => parts[at] = Part::Unreadable,
                3 => {
                    parts.remove(0);
                    sources.remove(0);
                }
                _ => parts = vec![Part::Start, Part::Interim, Part::Stop],
            }
        }
        let rest = parts.into_iter().zip(sources).map(|(part, source)| {
            let message = piece_message(&id, source, &part);
            let id = id.clone();
            (message, Piece { id, source, part })
        });
        let rest = rest.collect();
        self.google.scripts.push(Script { peer, rest });
        self.goes_on_with_a_line();
    }

    fn goes_on_with_a_line(&mut self) {
        let count = self.google.scripts.len() as u64;
        if count == 0 {
            return;
        }
        // Several go on at once, and most of them end at some point.
        let at = self.random.below(count) as usize;
        for _ in 0..1 + self.random.below(4) {
            let Some((message, piece)) = self.google.scripts[at].rest.pop_front() else {
                break;
            };
            self.google_says(message, Meaning::Piece(piece));
        }
        self.google.scripts.retain(|script| !script.rest.is_empty());
    }

    fn asks(&mut self, call: CallNumber) {
        let known = self
            .google
            .books
            .entry(call.id())
            .or_default()
            .questions
            .keys();
        let known: Vec<String> = known.cloned().collect();
        let is_again = self.random.one_in(6) && !known.is_empty();
        let id = match is_again {
            true => known[self.random.below(known.len() as u64) as usize].clone(),
            false => format!("q{}", self.next()),
        };
        let name = if self.google.is_duplex && self.random.one_in(2) {
            "check_replies"
        } else {
            self.random
                .of(&["ask", "hand_off", "hand_off", "check_replies", "sing"])
        };
        let is_broken = self.random.one_in(12);
        let arguments = if is_broken {
            json!([SECRET])
        } else {
            json!({ "about": SECRET, "id": id })
        };
        let prefix = if self.random.one_in(4) {
            "thinker:"
        } else {
            ""
        };
        let message = json!({
            "event_type": "function_call", "call_id": id, "name": format!("{prefix}{name}"),
            "arguments": arguments, "interaction_id": INTERACTION,
        });
        let asks = Asks {
            id,
            name,
            is_broken,
        };
        self.google_says(says(&message), Meaning::Asks(asks));
    }

    // ---- What the phone asks the computer ----

    /// Whether this one runs at the computer and its result doesn't come back. By chance alone, hardly any result would stay lost
    /// until the voice has given it up.
    pub(super) fn loses_a_check(&self, operation: &str, asked: &Value) -> bool {
        let is_check = operation == "realtime.tool_call" && asked["name"] == "check_replies";
        is_check
            && self.google.is_duplex
            && asked["tool_call_id"]
                .as_str()
                .unwrap()
                .ends_with(['0', '3', '6'])
            && asked["elapsed_ms"].as_i64().unwrap() < 15 * SECOND
    }

    pub(super) fn asks_for_google(&mut self, ask: AskId, operation: &str, asked: &Value) {
        let id = asked["call_id"].as_str().unwrap().to_owned();
        let call = number(&id);
        let now = self.now.steady;
        let story = || told(&self.log);
        let book = self.google.books.entry(id).or_default();
        match operation {
            "realtime.call_started" => {
                self.google.starts.insert(ask, call);
            }
            "realtime.call_report" => {
                assert!(asked.to_string().len() <= 262_144);
                let mut report = asked.clone();
                report.as_object_mut().unwrap().remove("call_id");
                let number = report["seq"].as_u64().unwrap();
                assert!(
                    (1..number).all(|it| book.acked.contains(&it)),
                    "one after another"
                );
                assert!(!book.acked.contains(&number), "it was taken");
                let again = book.sent.insert(number, report.clone());
                self.count.google.reports_again += u32::from(again.is_some());
                assert!(
                    again.is_none_or(|again| again == report),
                    "the same each time"
                );
                // Something is being passed on. What the person began to say afterwards isn't part of it.
                let places = self.google.tools.values();
                let places = places
                    .filter(|(of, id, _)| *of == call && book.questions[id].name == "hand_off");
                for (_, question, _) in places {
                    let place = book.questions[question].place;
                    for line in list(&report["transcript"]) {
                        let (began, is_person) = book.lines[line["text"].as_str().unwrap()];
                        assert!(
                            !is_person || began < place,
                            "it belongs to the next one{}",
                            story()
                        );
                    }
                }
                self.google.reports.insert(ask, (call, number, now));
            }
            "realtime.tool_call" => {
                let id = asked["tool_call_id"].as_str().unwrap();
                let question = &book.questions[id];
                assert_eq!(asked["name"], question.name);
                assert_eq!(asked["arguments"]["id"], id);
                assert_eq!(asked["elapsed_ms"], now - question.came);
                assert!(!question.is_broken, "{}", story());
                let is_in_time = question.given == 0 && now - question.came < 15 * SECOND;
                let is_check = question.name == "check_replies";
                // What a lost check has fetched is still wanted when the voice doesn't wait for it any more.
                assert!(is_in_time || is_check && question.sends > 0, "{}", story());
                let stands = self.google.peer.as_ref().is_some_and(|peer| peer.stands);
                if is_check && question.sends == 0 && stands {
                    // Whatever an earlier one has fetched would have been the answer. Without a connection, another check can have
                    // it already, and its answer waits.
                    let is_left = |from: &String| {
                        !book.handed_on.contains(from) && book.questions[from].given > 0
                    };
                    assert!(!book.fetched.iter().any(is_left), "{}", story());
                }
                let until = if is_in_time { question.came } else { now } + 45 * SECOND;
                if question.name == "hand_off" && !question.has_left {
                    let place = question.place;
                    let mut acked = BTreeSet::new();
                    let mut sent = BTreeSet::new();
                    for (number, report) in &book.sent {
                        for line in list(&report["transcript"]) {
                            let text = line["text"].as_str().unwrap();
                            sent.insert(text);
                            if book.acked.contains(number) {
                                acked.insert(text);
                            }
                        }
                    }
                    for (text, (began, is_person)) in &book.lines {
                        let is_before = *began < place;
                        assert!(
                            !is_person || !is_before || acked.contains(&**text),
                            "{}",
                            story()
                        );
                        assert!(
                            !is_person || is_before || !sent.contains(&**text),
                            "{}",
                            story()
                        );
                    }
                    let is_open = |open: &Open| open.began < place && open.can_be_the_persons();
                    assert!(!book.open.values().any(is_open), "{}", story());
                    // An answer about it can be waiting for the next connection.
                    let stands = self.google.peer.as_ref().is_some_and(|peer| peer.stands);
                    let is_told = |began: u64| {
                        let mut others = book.questions.values();
                        !stands
                            && others.any(|it| {
                                let is_free =
                                    it.name == "hand_off" && !it.has_left && it.given == 0;
                                is_free && it.place != place && it.place > began
                            })
                    };
                    let is_known = |began: &u64| *began > place || is_told(*began);
                    assert!(book.lost.iter().all(is_known), "{}", story());
                }
                let question = book.questions.get_mut(id).unwrap();
                question.has_left = true;
                question.sends += 1;
                self.google.tools.insert(ask, (call, id.to_owned(), until));
            }
            other => panic!("{other} isn't for Google"),
        }
    }

    /// The end of a call with Google's voices leaves the phone.
    pub(super) fn ends_googles(&mut self, id: &str, asked: &Value) {
        let now = self.now.steady;
        let Some(book) = self.google.books.get(id) else {
            assert_eq!(asked.get("final"), None);
            return;
        };
        let Some(last) = asked.get("final") else {
            let may_be_bare =
                !book.ran || book.is_forgotten || book.is_refused || now >= book.pass_until;
            assert!(may_be_bare, "the reports go with it{}", self.story());
            return;
        };
        assert!(book.ran && !book.is_forgotten && now < book.pass_until);
        let reports = list(&last["reports"]);
        assert!(reports.len() <= 64 && asked.to_string().len() <= 1_048_576);
        for report in reports {
            let before = book.sent.get(&report["seq"].as_u64().unwrap());
            assert!(
                before.is_none_or(|before| before == report),
                "{}",
                self.story()
            );
        }
    }

    /// The phone hears the end of something. The books learn from it first.
    pub(super) fn hears_an_end(&mut self, ask: AskId, outcome: &Outcome) {
        let is_body = matches!(outcome, Outcome::Ran(Answer::Body(_)));
        if let Some(call) = self.google.starts.remove(&ask)
            && is_body
            && self.stands()
            && let Some(current) = self.current.as_mut().filter(|it| it.call == call)
        {
            current.is_running = true;
            self.google.books.get_mut(&call.id()).unwrap().ran = true;
            self.count.google.ran += 1;
        }
        if let Some((call, number, _)) = self.google.reports.remove(&ask)
            && is_body
        {
            self.google
                .books
                .get_mut(&call.id())
                .unwrap()
                .acked
                .insert(number);
        }
        if let Some((call, id, _)) = self.google.tools.remove(&ask) {
            let book = self.google.books.get_mut(&call.id()).unwrap();
            let question = book.questions.get_mut(&id).unwrap();
            question.sends -= u32::from(*outcome == Outcome::DidNotRun);
            if let Outcome::Ran(Answer::Body(bytes)) = outcome {
                let answer: Value = serde_json::from_slice(bytes).unwrap();
                let result = answer.get("result").filter(|it| it.is_object());
                let is_good = result.unwrap_or(&answer)["is_error"] == false;
                if is_good && question.name == "check_replies" {
                    book.fetched.insert(id);
                }
            }
        }
        if let (Some((call, _, sent)), Outcome::Ran(Answer::Body(bytes))) =
            (self.tokens.get(&ask).copied(), outcome)
            && let Some(current) = self.current.as_mut().filter(|it| it.call == call)
        {
            let answer: Value = serde_json::from_slice(bytes).unwrap();
            if answer["result"]["protocol"] == "gemini_live" {
                current.is_google = true;
                let expires_at = answer["result"]["expires_at_ms"].as_i64().unwrap();
                current.pass = Some((expires_at - AHEAD, sent + PASS_LASTS));
            }
        }
    }

    /// What the machine gives up by itself, because nobody has said what became of it.
    pub(super) fn gives_up(&mut self) {
        let (now, is_google) = (self.now.steady, self.is_googles());
        if is_google {
            let given_up = &mut self.given_up;
            self.tokens.retain(|ask, (_, _, sent)| {
                let stays = now - *sent < 40 * SECOND;
                if !stays {
                    given_up.insert(*ask);
                }
                stays
            });
        }
        let google = &mut self.google;
        google
            .reports
            .retain(|_, (_, _, sent)| now - *sent < 40 * SECOND);
        google.tools.retain(|_, (_, _, until)| now < *until);
    }

    pub(super) fn pass_until(&self) -> Millis {
        let pass = self.current.as_ref().and_then(|current| current.pass);
        pass.map_or(Millis::MAX, |(known, guessed)| {
            if self.google.has_clock {
                known
            } else {
                guessed
            }
        })
    }

    /// The phone's side of a call is over.
    pub(super) fn googles_is_over(&mut self, call: CallNumber) {
        let until = self.pass_until();
        let (is_google, is_running) = self
            .current
            .as_ref()
            .map_or((false, false), |it| (it.is_google, it.is_running));
        let stands = self.stands();
        let Some(book) = self
            .google
            .books
            .get_mut(&call.id())
            .filter(|book| !book.is_closing)
        else {
            return;
        };
        book.is_closing = true;
        if !is_google {
            return;
        }
        book.pass_until = until;
        let count = &mut self.count.google;
        if !is_running {
            let is_attaching = self.google.starts.values().any(|it| *it == call);
            count.ended_while_attaching += u32::from(is_attaching);
            count.ended_while_preparing += u32::from(!is_attaching);
        } else if !stands {
            count.ended_while_connecting_again += 1;
            count.never_came_back += 1;
        }
        let has_a_question = book.questions.values().any(|question| question.given == 0);
        count.ended_with_a_question += u32::from(is_running && has_a_question);
    }

    pub(super) fn forgets_google(&mut self) {
        for book in self.google.books.values_mut() {
            book.is_forgotten = true;
            book.is_closing = true;
        }
        self.google.peer = None;
        self.google.starts.clear();
        self.google.reports.clear();
        self.google.tools.clear();
    }

    // ---- The computer ----

    pub(super) fn is_attached(&self, id: &str) -> bool {
        self.google
            .books
            .get(id)
            .is_some_and(|book| book.is_attached)
    }

    /// The computer's permission has run out there, and it ends the call.
    pub(super) fn lapses(&mut self, id: &str) {
        let is_over_there = self
            .google
            .books
            .get(id)
            .is_some_and(|book| book.pass_there != 0 && self.now.steady >= book.pass_there);
        if is_over_there {
            self.ends_there(
                id,
                &json!({ "type": "ended", "failure": { "code": "admission_lapsed" } }),
            );
        }
    }

    pub(super) fn gives_a_pass(&mut self, id: &str) -> Outcome {
        if self.one_in(15) {
            let refusals = ["routing_refused", "busy"];
            return refused(self.random.of(&refusals), &json!({ "class": "transient" }));
        }
        let number = self.next();
        let until = self.now.steady + PASS_LASTS;
        let address = format!("https://voices.example/{number}?pass={PASS}-{number}");
        self.google.addresses.insert(address.clone(), id.to_owned());
        let book = self.google.books.entry(id.to_owned()).or_default();
        book.pass_there = until;
        let token_ref = format!("ref-{number}");
        book.refs.insert(token_ref.clone());
        body(&json!({
            "protocol": "gemini_live", "model": GOOGLES_MODEL, "provider": "google",
            "expires_at_ms": until + AHEAD, "connect_url": address, "token": PASS,
            "token_ref": token_ref, "interaction_id": INTERACTION,
        }))
    }

    pub(super) fn reaches_for_google(
        &mut self,
        operation: &str,
        id: &str,
        asked: &Value,
    ) -> Outcome {
        let is_over = self.records.get(id).is_some_and(|record| record.is_over);
        let is_busy = self.one_in(12);
        let is_done = self.one_in(80);
        let has_failed = self.one_in(6);
        let busy = refused("busy", &json!({ "class": "transient" }));
        let book = self.google.books.entry(id.to_owned()).or_default();
        match operation {
            "realtime.call_started" => {
                assert!(book.refs.contains(asked["token_ref"].as_str().unwrap()));
                assert_eq!(asked["vendor_session_id"], INTERACTION);
                if is_over {
                    return refused("call_id_reuse", &json!({ "class": "permanent" }));
                }
                if is_busy && !book.is_attached {
                    return busy;
                }
                book.is_attached = true;
                attached(number(id))
            }
            _ if !book.is_attached => refused("unknown_call", &json!({ "class": "permanent" })),
            "realtime.call_report" => {
                let taken = body(&json!({ "acked_seq": asked["seq"] }));
                if is_over {
                    return taken;
                }
                if is_done {
                    book.is_refused = true;
                    return refused("unknown_call", &json!({ "class": "permanent" }));
                }
                if is_busy {
                    return busy;
                }
                let mut report = asked.clone();
                report.as_object_mut().unwrap().remove("call_id");
                book.takes(&report);
                taken
            }
            "realtime.tool_call" => {
                let question = asked["tool_call_id"].as_str().unwrap();
                if is_over {
                    return body(&json!({ "is_error": true, "result": "It's over." }));
                }
                if let Some(first) = book.ran_there.get(question) {
                    return body(&json!({ "is_error": false, "result": first }));
                }
                if has_failed {
                    return body(&json!({ "is_error": true, "result": "It didn't work." }));
                }
                let answer = json!(format!("{SECRET} about {question}"));
                book.ran_there.insert(question.to_owned(), answer.clone());
                self.count.google.handed_off += u32::from(asked["name"] == "hand_off");
                body(&json!({ "is_error": false, "result": answer }))
            }
            other => panic!("nobody has {other}"),
        }
    }

    /// The end of a call reaches the computer. `None` if it refuses it.
    pub(super) fn takes_the_last(&mut self, id: &str, asked: &Value) -> Option<Outcome> {
        let last = asked.get("final")?;
        assert_eq!(asked.get("video_ms"), None);
        let is_over = self.records.get(id).is_some_and(|record| record.is_over);
        if is_over {
            self.count.google.counts_that_were_cut += 1;
            return None;
        }
        let is_wrong = self.one_in(40);
        let book = self.google.books.get_mut(id).unwrap();
        if is_wrong {
            book.is_refused = true;
            let detail = json!({ "class": "permanent", "field": "final" });
            return Some(refused("invalid_params", &detail));
        }
        for report in list(&last["reports"]) {
            book.takes(report);
        }
        // **The computer has added up exactly what Google has said, and has each line once.**
        let is_whole = book.is_whole();
        assert!(is_whole, "{:?}{}", self.google.books[id], self.story());
        self.count.google.whole_counts += 1;
        None
    }

    /// The Fonso has an answer.
    pub(super) fn says_something(&mut self, id: &str) {
        let number = self.next();
        let say = (format!("say-{number}"), format!("{SECRET} says {number}"));
        let book = self.google.books.get_mut(id).unwrap();
        book.says.push(say.clone());
        let watches = self.watches.iter().filter(|(_, call)| *call == id);
        for watch in watches.map(|(watch, _)| *watch).collect::<Vec<_>>() {
            let event = json!({ "type": "say", "say_id": say.0, "text": say.1 });
            self.arrives(Event::Watched(watch, watch_says(self::number(id), &event)));
        }
    }

    /// Everything that no report has named comes again with each watch.
    pub(super) fn says_again(&mut self, watch: phone_call::WatchId, id: &str) {
        let Some(book) = self.google.books.get(id) else {
            return;
        };
        let says = book.says.iter().filter(|(id, _)| !book.named.contains(id));
        for (say, text) in says.cloned().collect::<Vec<_>>() {
            let event = json!({ "type": "say", "say_id": say, "text": text });
            self.arrives(Event::Watched(watch, watch_says(number(id), &event)));
        }
    }

    // ---- The rules ----

    /// After each step.
    pub(super) fn check_google(&self, is_tick: bool) {
        let Some(current) = self
            .current
            .as_ref()
            .filter(|it| it.is_google && it.is_running)
        else {
            return;
        };
        let stands = self.stands();
        let page = self.calls.page().unwrap();
        assert_eq!(page.is_connecting_again, !stands, "{}", self.story());
        if !is_tick || !stands {
            return;
        }
        let book = &self.google.books[&current.call.id()];
        for (id, question) in &book.questions {
            let is_late = self.now.steady - question.came >= 15 * SECOND;
            assert!(
                !is_late || question.given > 0,
                "{id} has no answer{}",
                self.story()
            );
        }
    }
}
