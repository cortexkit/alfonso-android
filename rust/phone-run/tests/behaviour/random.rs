//! Runs that grow, are tried again, go in circles and are cut at a thousand steps, while their computer comes and goes and
//! somebody moves the picture. After every step the picture says nothing that its computer hasn't said, nothing touches, and
//! what is in the middle stays there.

use std::{collections::HashMap, sync::Arc};

use phone_run::{
    Event, Millis, Number, Order, Picture, Point, Rect, Refusal, Run, Shown, Stands, State,
    WatchEnd,
};

use crate::support::*;

/// The most steps that an answer has.
const MOST: usize = 1_000;

/// The largest notice, in bytes.
const LARGEST_NOTICE: usize = 196_608;

/// So much may the questions of a page bring in a millisecond, counted from the first answer.
const BYTES_IN_A_MILLISECOND: i64 = 10;

/// A run on its computer.
struct World {
    steps: Vec<Value>,
    state: &'static str,
    version: u64,
    /// Steps get long texts, so that the run soon doesn't fit into a notice.
    is_wordy: bool,
    now: Millis,
}

const STATES: [&str; 9] = [
    "pending",
    "running",
    "paused",
    "delivered",
    "done",
    "failed",
    "cancelled",
    "skipped",
    "thinking",
];

impl World {
    fn new(random: &mut Random) -> Self {
        let mut world = Self {
            steps: Vec::new(),
            state: "running",
            version: 0,
            is_wordy: random.once_in(3),
            now: 0,
        };
        let sizes = [1, 5, 30, 30, 60, 60, 200, 995];
        for _ in 0..*random.one_of(&sizes) {
            world.grows(random);
        }
        world
    }

    fn id(&self, random: &mut Random) -> String {
        // Mostly one of the last ones, as in a real run.
        let back = if random.once_in(8) {
            self.steps.len()
        } else {
            12
        };
        let back = 1 + random.below(back.min(self.steps.len()));
        self.steps[self.steps.len() - back]["id"]
            .as_str()
            .expect("an id")
            .to_owned()
    }

    fn grows(&mut self, random: &mut Random) {
        let id = format!("n{}", self.steps.len());
        let state = *random.one_of(&STATES);
        if self.steps.is_empty() {
            self.steps.push(step(&id, state, &[]));
            return;
        }
        if random.once_in(8) {
            // Another attempt of a recent one, with the same parents.
            let back = 1 + random.below(self.steps.len().min(3));
            let before = &self.steps[self.steps.len() - back];
            let label = before["label"].as_str().expect("a name");
            let (base, number) = label.split_once(" · attempt ").unwrap_or((label, "1"));
            let number: u32 = number.parse().expect("a number");
            let again = json!({"id": id, "state": state, "label": format!("{base} · attempt {}", number + 1)});
            self.steps.push(with(before.clone(), again));
            return;
        }
        let mut parents: Vec<String> = Vec::new();
        for _ in 0..random.below(4) {
            parents.push(self.id(random));
        }
        if random.once_in(40) {
            parents.push(format!("gone{}", random.below(9)));
        }
        let parents: Vec<&str> = parents.iter().map(|id| &**id).collect();
        let mut new = step(&id, state, &parents);
        if random.once_in(3) {
            let group = if random.once_in(20) {
                "gone".into()
            } else {
                self.id(random)
            };
            new["group"] = group.into();
        }
        if self.is_wordy {
            new["detail"] = "x".repeat(random.below(600)).into();
        }
        new["startedAtMs"] = (self.now + 1).into();
        self.steps.push(new);
    }

    /// Something happens in it.
    fn goes_on(&mut self, random: &mut Random) {
        self.version += 1;
        match random.below(12) {
            0..=4 => self.grows(random),
            5 if self.steps.len() > 2 && random.once_in(3) => {
                // A circle, which no real computer sends.
                let (one, other) = (self.id(random), random.below(self.steps.len()));
                let parents = self.steps[other]["parents"].as_array_mut().expect("a list");
                parents.push(one.into());
            }
            6 if self.steps.len() > 3 && random.once_in(4) => {
                let gone = random.below(self.steps.len());
                self.steps.remove(gone);
                // No id comes back for something else.
                self.steps
                    .insert(gone, step(&format!("v{}", self.version), "done", &[]));
            }
            7 if random.once_in(5) => self.state = random.one_of(&STATES),
            8 => {
                let (at, on) = (
                    random.below(self.steps.len()),
                    *random.one_of(&["answer", "research"]),
                );
                let run = json!({"state": "waiting", "waitingOn": on, "sinceMs": self.now});
                let waits = json!({"state": "running", "runState": run});
                self.steps[at] = with(self.steps[at].take(), waits);
            }
            _ => {
                let at = random.below(self.steps.len());
                self.steps[at]["state"] = (*random.one_of(&STATES)).into();
            }
        }
    }

    fn answer(&self) -> Value {
        let here = &self.steps[..self.steps.len().min(MOST)];
        let mut answer = graph(&format!("v{}", self.version), self.state, here);
        if here.len() < self.steps.len() {
            answer = with(
                answer,
                json!({"truncated": true, "total": self.steps.len()}),
            );
        }
        answer
    }
}

/// Something on its way to the phone.
enum Sent {
    Notice(Number, Value),
    Answer(Number, Value),
    Other(Event),
}

/// The phone with the page, the way between the two, and what must be true.
struct Meeting {
    world: World,
    phone: Phone,
    has_watch: bool,
    has_session: bool,
    is_in_front: bool,
    watch: Option<Number>,
    /// What the watch has told last.
    told: Option<String>,
    looks_at: Millis,
    on_the_way: Vec<(Millis, Sent)>,
    /// The newest answer that has reached the phone.
    arrived: Option<Value>,
    /// The one that is on the screen, and what was drawn of it.
    drawn: Option<(Value, Arc<Shown>)>,
    finger: bool,
    /// Every question gets its answer from now on.
    is_calm: bool,
    /// The point of the picture that is in the middle of the screen.
    middle: Point,
    /// When the first answer to a question came, how many bytes all of them had, and how many the last one.
    paid: Option<(Millis, i64, i64)>,
    pictures: usize,
}

impl Meeting {
    fn new(random: &mut Random) -> Self {
        Self {
            world: World::new(random),
            phone: Phone {
                run: Run::new("ct_1"),
                now: 0,
            },
            has_watch: !random.once_in(3),
            has_session: false,
            is_in_front: false,
            watch: None,
            told: None,
            looks_at: 0,
            on_the_way: Vec::new(),
            arrived: None,
            drawn: None,
            finger: false,
            is_calm: false,
            middle: Point::default(),
            paid: None,
            pictures: 0,
        }
    }

    fn does(&mut self, event: Event, random: &mut Random) {
        for order in self.phone.does(event) {
            self.is_ordered(order, random);
        }
        self.look(random);
    }

    fn sends(&mut self, sent: Sent, random: &mut Random) {
        // What the computer sends arrives in its order.
        let last = self.on_the_way.last().map_or(0, |(at, _)| *at);
        let at = self.phone.now + 20 + random.below(900) as i64;
        self.on_the_way.push((at.max(last), sent));
    }

    fn is_ordered(&mut self, order: Order, random: &mut Random) {
        assert!(self.has_session, "without a session: {order:?}");
        match order {
            Order::Watch { number, .. } => {
                assert!(self.is_in_front && self.watch.is_none());
                if self.has_watch {
                    self.watch = Some(number);
                    self.told = None;
                    self.looks_at = self.phone.now;
                } else {
                    let end = WatchEnd::NotAllowed;
                    let ended = Event::WatchEnded {
                        number,
                        end,
                        code: None,
                    };
                    self.sends(Sent::Other(ended), random);
                }
            }
            Order::Close(number) => {
                if self.watch == Some(number) {
                    self.watch = None;
                }
            }
            Order::Ask { number, .. } => {
                assert!(self.is_in_front);
                if let Some((first, bytes, _)) = self.paid {
                    let may = (self.phone.now - first) * BYTES_IN_A_MILLISECOND;
                    assert!(
                        bytes <= may,
                        "{bytes} bytes were read, and {may} are allowed"
                    );
                }
                let sent = match random.below(20) {
                    _ if self.is_calm => Sent::Answer(number, self.world.answer()),
                    0 => Sent::Other(Event::Failed(number)),
                    1 => Sent::Other(Event::TooSlow(number)),
                    2 => Sent::Other(Event::Refused {
                        number,
                        why: Refusal::Updating,
                        code: "fed_target_unavailable".into(),
                    }),
                    _ => Sent::Answer(number, self.world.answer()),
                };
                self.sends(sent, random);
            }
            Order::Forget(number) => self.is_given_up(Some(number)),
            Order::CheckLink => {}
        }
    }

    /// The answer to this call, or to any, doesn't arrive any more. The phone can only guess that it had nearly come, and that it was
    /// as large as the last one.
    fn is_given_up(&mut self, call: Option<Number>) {
        let before = self.on_the_way.len();
        (self.on_the_way).retain(|(_, sent)| match sent {
            Sent::Answer(number, _) => call.is_some_and(|call| call != *number),
            _ => true,
        });
        if let Some((_, bytes, last)) = &mut self.paid {
            *bytes += *last * (before - self.on_the_way.len()) as i64;
        }
    }

    /// The computer looks whether something has changed, at most every three seconds.
    fn computer_looks(&mut self, random: &mut Random) {
        let Some(number) = self.watch.filter(|_| self.phone.now >= self.looks_at) else {
            return;
        };
        self.looks_at = self.phone.now + 3 * SECOND;
        let answer = self.world.answer();
        let digest = digest(&answer);
        if self.told.as_ref() == Some(&digest) {
            return;
        }
        self.told = Some(digest);
        let mut notice = snapshot(&answer);
        if notice.to_string().len() > LARGEST_NOTICE {
            notice = hint(&answer);
        }
        self.sends(Sent::Notice(number, notice), random);
    }

    fn arrives(&mut self, random: &mut Random) {
        while let Some((at, _)) = self.on_the_way.first()
            && *at <= self.phone.now
        {
            let (_, sent) = self.on_the_way.remove(0);
            let event = match sent {
                Sent::Other(event) => event,
                Sent::Notice(number, notice) => {
                    if self.watch == Some(number) && notice["body"].is_object() {
                        self.has_arrived(&notice["body"]);
                    }
                    let body = notice.to_string().into_bytes();
                    Event::Notice { number, body }
                }
                Sent::Answer(number, answer) => {
                    let body = answer.to_string().into_bytes();
                    let (_, bytes, last) = self.paid.get_or_insert((self.phone.now, 0, 0));
                    *last = body.len() as i64;
                    *bytes += *last;
                    let before = self.phone.page().shown;
                    let event = Event::Answered { number, body };
                    self.may_arrive(event, &answer, before, random);
                    continue;
                }
            };
            self.does(event, random);
        }
    }

    /// Only the page knows whether it still waits for this answer. It has to be the picture then, or wait for the finger.
    fn may_arrive(
        &mut self,
        event: Event,
        answer: &Value,
        before: Option<Arc<Shown>>,
        random: &mut Random,
    ) {
        let orders = self.phone.does(event);
        let after = self.phone.page().shown;
        let is_drawn = match (&before, &after) {
            (Some(before), Some(after)) => !Arc::ptr_eq(before, after),
            (None, after) => after.is_some(),
            (Some(_), None) => panic!("the picture is gone"),
        };
        if is_drawn || (self.finger && self.phone.run.wake_at().is_some()) {
            self.has_arrived(answer);
        }
        for order in orders {
            self.is_ordered(order, random);
        }
        self.look(random);
    }

    fn has_arrived(&mut self, answer: &Value) {
        let is_new = |known: &Value| known["version"] != answer["version"];
        if self.arrived.as_ref().is_none_or(is_new) {
            self.arrived = Some(answer.clone());
        }
    }

    /// Looks at the page as it is now.
    fn look(&mut self, random: &mut Random) {
        let page = self.phone.page();
        let Some(shown) = page.shown else {
            assert!(self.drawn.is_none(), "the picture is gone");
            return;
        };
        if let Some((_, before)) = &self.drawn
            && Arc::ptr_eq(before, &shown)
        {
            return;
        }
        let arrived = self.arrived.clone().expect("an answer that has arrived");
        says_what_its_computer_has_said(&shown, &arrived);
        self.pictures += 1;
        nothing_touches(&shown.picture);
        every_step_stands_below_what_it_needs(&shown.picture, &arrived);
        the_tiles_find_everything(&shown.picture, random);
        if let Some((_, before)) = &self.drawn {
            let moved = shown.picture.moved_since(&before.picture, self.middle);
            the_middle_stays(&before.picture, &shown.picture, self.middle, moved);
            self.middle.x += moved.x;
            self.middle.y += moved.y;
        }
        self.drawn = Some((arrived, shown));
    }

    fn step(&mut self, random: &mut Random) {
        // Nobody stays away for long, or there would be little to see.
        if !self.is_in_front && random.once_in(3) {
            self.is_in_front = true;
            self.does(Event::InFront(true), random);
        }
        if !self.has_session && random.once_in(3) {
            self.session(true, random);
        }
        match random.below(30) {
            0..=9 => {
                self.world.now = self.phone.now;
                self.world.goes_on(random);
            }
            10 => self.session(!self.has_session, random),
            11 => {
                self.is_in_front = !self.is_in_front;
                self.finger = false;
                self.does(Event::InFront(self.is_in_front), random);
            }
            12..=14 => {
                self.finger = !self.finger;
                self.does(Event::Finger(self.finger), random);
            }
            15 => {
                if let Some(number) = self.watch.take() {
                    let ends = [WatchEnd::Restarted, WatchEnd::Moved, WatchEnd::NotNow];
                    let end = *random.one_of(&ends);
                    self.does(
                        Event::WatchEnded {
                            number,
                            end,
                            code: None,
                        },
                        random,
                    );
                }
            }
            16..=18 => {
                if let Some((_, shown)) = &self.drawn {
                    let picture = &shown.picture;
                    self.middle = Point {
                        x: random.below(picture.width as usize + 1) as f32,
                        y: random.below(picture.height as usize + 1) as f32,
                    };
                }
            }
            _ => {}
        }
        let time = random.below(2_500) as i64;
        self.passes(time, random);
    }

    fn session(&mut self, is_there: bool, random: &mut Random) {
        self.has_session = is_there;
        self.watch = None;
        self.is_given_up(None);
        self.on_the_way.clear();
        let event = if is_there {
            Event::SessionUp
        } else {
            Event::SessionDown
        };
        self.does(event, random);
    }

    /// Time passes, and everything happens at its moment.
    fn passes(&mut self, time: Millis, random: &mut Random) {
        let end = self.phone.now + time;
        loop {
            let wakes = self.phone.run.wake_at();
            let arrives = self.on_the_way.first().map(|(at, _)| *at);
            let looks = self.watch.map(|_| self.looks_at);
            let next = [wakes, arrives, looks].into_iter().flatten().min();
            let Some(at) = next.filter(|at| *at <= end) else {
                break;
            };
            self.phone.now = self.phone.now.max(at);
            self.computer_looks(random);
            self.arrives(random);
            self.does(Event::Tick, random);
        }
        self.phone.now = end;
    }

    /// Nothing happens any more, so the page has to know everything after a while.
    fn comes_to_rest(&mut self, random: &mut Random) {
        self.does(Event::Finger(false), random);
        self.finger = false;
        self.is_in_front = true;
        self.is_calm = true;
        self.session(true, random);
        self.does(Event::InFront(true), random);
        self.passes(400 * SECOND, random);
        let answer = self.world.answer();
        // Without a watch, nobody hears that a run which was over has gone on.
        let was_over = |answer: &Value| {
            let over = ["done", "failed", "cancelled", "skipped"];
            answer["state"]
                .as_str()
                .is_some_and(|state| over.contains(&state))
        };
        let drawn = &self.drawn.as_ref().expect("a picture").0;
        if self.has_watch || !was_over(drawn) {
            assert_eq!(drawn["version"], answer["version"]);
            assert_eq!(self.phone.stands(), Stands::Good);
        }
        let quiet = self.on_the_way.is_empty() && self.phone.run.wake_at().is_none();
        assert!(quiet || !self.has_watch, "it isn't quiet");
    }
}

/// The words of the contract, once more and by hand.
fn said(step: &Value) -> State {
    let waits_for = &step["runState"]["waitingOn"];
    match step["state"].as_str().expect("a state") {
        "pending" => State::NotStarted,
        "running" if waits_for == "answer" => State::WaitsForAnswer,
        "running" if waits_for == "research" => State::Waiting,
        "running" => State::Running,
        "paused" => State::Paused,
        "delivered" => State::WaitsForReview,
        "done" => State::Done,
        "failed" => State::Failed,
        "cancelled" => State::Cancelled,
        "skipped" => State::Skipped,
        _ => State::Unknown,
    }
}

fn says_what_its_computer_has_said(shown: &Shown, answer: &Value) {
    let steps = answer["nodes"].as_array().expect("steps");
    assert_eq!(shown.picture.cards.len(), steps.len());
    for step in steps {
        let id = step["id"].as_str().expect("an id");
        let card = shown.picture.card(id).expect("a card");
        assert_eq!(shown.picture.cards[card as usize].state, said(step), "{id}");
    }
    assert_eq!(shown.whole.state, said(&json!({"state": answer["state"]})));
}

fn nothing_touches(picture: &Picture) {
    // They come row by row and from left to right, so neighbours in the list are enough.
    for two in picture.cards.windows(2) {
        let (one, next) = (two[0].place, two[1].place);
        let is_beside = one.top == next.top && next.left - one.right() > 13.9;
        assert!(
            is_beside || next.top - one.bottom() >= 40.0,
            "{one:?} {next:?}"
        );
    }
    for card in &picture.cards {
        assert!(card.place.left >= 0.0 && card.place.right() <= picture.width + 0.1);
        assert!(card.place.top >= 0.0 && card.place.bottom() <= picture.height);
    }
    for (at, ground) in (0..).zip(&picture.grounds) {
        for card in &picture.cards {
            assert_eq!(
                card.ground == Some(at),
                ground.place.meets(&card.place),
                "{ground:?} {card:?}"
            );
        }
    }
}

fn every_step_stands_below_what_it_needs(picture: &Picture, answer: &Value) {
    let dashed: Vec<(u32, u32)> = (picture.lines.iter())
        .filter(|line| line.is_dashed)
        .map(|line| (line.from, line.to))
        .collect();
    for step in answer["nodes"].as_array().expect("steps") {
        let child = picture
            .card(step["id"].as_str().expect("an id"))
            .expect("a card");
        for parent in step["parents"].as_array().expect("parents") {
            // One that was left out, or that is gone, has no card.
            let Some(parent) = picture.card(parent.as_str().expect("an id")) else {
                continue;
            };
            let place = |at: u32| picture.cards[at as usize].place;
            let is_below = place(child).top > place(parent).bottom();
            assert!(is_below || dashed.contains(&(parent, child)));
        }
    }
    for (at, card) in (0..).zip(&picture.cards) {
        let lines = picture
            .lines
            .iter()
            .filter(|line| line.to == at && !line.is_dashed);
        assert_eq!(lines.map(|line| line.from).collect::<Vec<_>>(), card.after);
    }
}

fn the_tiles_find_everything(picture: &Picture, random: &mut Random) {
    let screen = Rect {
        left: random.below(picture.width as usize + 1) as f32 - 180.0,
        top: random.below(picture.height as usize + 1) as f32 - 350.0,
        width: 360.0,
        height: 700.0,
    };
    let seen = picture.seen(screen);
    let all = |places: Vec<Rect>| -> Vec<u32> {
        let places = (0..).zip(places).filter(|(_, place)| place.meets(&screen));
        places.map(|(at, _)| at).collect()
    };
    assert_eq!(
        seen.cards,
        all(picture.cards.iter().map(|card| card.place).collect())
    );
    assert_eq!(
        seen.lines,
        all(picture.lines.iter().map(|line| line.bounds()).collect())
    );
    assert_eq!(
        seen.grounds,
        all(picture.grounds.iter().map(|ground| ground.place).collect())
    );
}

/// The step nearest to the middle, found here in another way, is at the same place of the screen.
fn the_middle_stays(before: &Picture, after: &Picture, middle: Point, moved: Point) {
    let after: HashMap<&str, Point> = (after.cards.iter())
        .map(|card| (&*card.id, card.place.middle()))
        .collect();
    let gap = |place: Rect| {
        let x = middle.x.clamp(place.left, place.right()) - middle.x;
        let y = middle.y.clamp(place.top, place.bottom()) - middle.y;
        x.hypot(y)
    };
    let both = before
        .cards
        .iter()
        .filter(|card| after.contains_key(&*card.id));
    let nearest = both.clone().map(|card| gap(card.place)).reduce(f32::min);
    let Some(nearest) = nearest else {
        assert_eq!(moved, Point::default());
        return;
    };
    // Two can be at the same distance. One of them has to stay.
    let stays = both
        .filter(|card| gap(card.place) <= nearest + 0.01)
        .any(|card| {
            let (old, new) = (card.place.middle(), after[&*card.id]);
            (new.x - old.x - moved.x).abs() < 0.05 && (new.y - old.y - moved.y).abs() < 0.05
        });
    assert!(stays, "the step in the middle has moved");
}

#[test]
fn whatever_happens_the_picture_is_true_and_stays_in_place() {
    let mut pictures = 0;
    let mut largest = 0;
    cases(40, |random| {
        let mut meeting = Meeting::new(random);
        for _ in 0..150 {
            meeting.step(random);
        }
        meeting.comes_to_rest(random);
        pictures += meeting.pictures;
        largest = largest.max(meeting.world.steps.len());
    });
    // Otherwise the world says less than it seems to.
    assert!(
        pictures > 500 && largest > MOST,
        "{pictures} pictures, {largest} steps"
    );
}

/// The same steps give the same picture, whatever was shown before.
#[test]
fn the_same_steps_give_the_same_picture() {
    cases(60, |random| {
        let mut world = World::new(random);
        for _ in 0..20 {
            world.goes_on(random);
        }
        let answer = world.answer();
        let (phone, _) = Phone::shows(&answer);
        let (mut other, watch) = Phone::shows(&graph("other", "done", &[step("n0", "done", &[])]));
        other.is_told(watch, &snapshot(&answer));
        assert_eq!(phone.shown(), other.shown());
    });
}

/// Broken bytes are never a reason to stop, and never a picture that nobody has sent.
#[test]
fn broken_bytes_never_stop_the_page() {
    let nodes = [step("a", "done", &[]), step("b", "running", &["a"])];
    let answer = graph("v1", "running", &nodes);
    let notice = snapshot(&answer).to_string().into_bytes();
    cases(3_000, |random| {
        let (mut phone, number) = Phone::opens();
        let mut body = notice.clone();
        for _ in 0..1 + random.below(3) {
            let at = random.below(body.len().max(2) - 1);
            match random.below(3) {
                0 => body.truncate(at.max(2)),
                1 => body[at] = random.below(256) as u8,
                _ => {
                    body.remove(at);
                }
            }
        }
        phone.does(Event::Notice { number, body });
        phone.waits(100 * SECOND);
    });
}
