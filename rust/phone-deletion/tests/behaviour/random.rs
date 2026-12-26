//! A random world: a person who changes their mind, a bad network, other devices that ask and cancel, and an app that ends at any point.
//!
//! After every event: **the account is never asked without exactly one hold of the person.** A hold leads to one request at most, and
//! to one repeat with the same proof.

use std::collections::BTreeMap;

use phone_deletion::{Action, CallId, Event, For, HoldId, Step};
use phone_devices::{
    AppleRevocation, DeletionError, DeletionReadReply, DeletionRequestReply, DeletionRequestStatus,
};
use phone_join::{AgainPage, AndroidAnswer, AskId, Secret};
use serde_json::json;

use crate::support::*;

struct Random(u64);

impl Random {
    fn below(&mut self, end: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (mixed ^ (mixed >> 31)) % end
    }

    fn one_in(&mut self, count: u64) -> bool {
        self.below(count) == 0
    }
}

struct World {
    phone: Phone,
    random: Random,
    /// What will arrive, and when.
    ways: Vec<(i64, Event)>,
    /// The number of the deletion that waits at the account.
    pending: Option<u64>,
    deletions: u64,
    apple_ready: bool,
    attachments: u32,
    stale_attachments: u32,
    /// The proofs that the account has given out, each with the time until when it's good.
    proofs: BTreeMap<String, i64>,
    ask: Option<AskId>,
    holds: Vec<HoldId>,
    /// The proof of the last hold, and how many requests it has made.
    by_hold: (String, u32, bool),
    /// How many requests each proof has made, and which deletion it has asked for.
    sent: BTreeMap<String, u32>,
    made: BTreeMap<String, u64>,
    is_well: bool,
    reached: (u32, u32),
    /// So often the service has said that the address has an account by another way.
    refused: u32,
    log: Vec<String>,
}

impl World {
    fn new(case: u64) -> Self {
        Self {
            phone: Phone::new(),
            random: Random(case.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5DEE_CE66),
            ways: Vec::new(),
            pending: None,
            deletions: 0,
            apple_ready: false,
            attachments: 0,
            stale_attachments: 0,
            proofs: BTreeMap::new(),
            ask: None,
            holds: Vec::new(),
            by_hold: (String::new(), 0, false),
            sent: BTreeMap::new(),
            made: BTreeMap::new(),
            is_well: false,
            reached: (0, 0),
            refused: 0,
            log: Vec::new(),
        }
    }

    fn later(&mut self, event: Event) {
        let delays = [50, 300, 2_500, 20 * SECOND, 70 * SECOND];
        let delay = match self.is_well {
            true => 50,
            false => delays[self.random.below(5) as usize],
        };
        self.ways.push((self.phone.now.steady + delay, event));
    }

    fn is_lost(&mut self) -> bool {
        !self.is_well && self.random.one_in(4)
    }

    fn does(&mut self, event: Event) {
        self.log
            .push(format!("{} {event:?}", self.phone.now.steady));
        let held_for = match (&event, self.phone.asking.page().map(|page| page.step)) {
            (
                Event::Held(hold),
                Some(Step::Hold {
                    hold: shown, what, ..
                }),
            ) if *hold == shown => Some(what),
            _ => None,
        };
        let actions = self.phone.does(event.clone());
        for action in actions {
            self.log.push(format!("    {action:?}"));
            match action {
                Action::Request(call, pass) => {
                    let proof = pass.proof.expose().to_owned();
                    let times = self.sent.entry(proof.clone()).or_default();
                    *times += 1;
                    if let Some(what) = held_for {
                        let Event::Held(hold) = event else {
                            unreachable!()
                        };
                        assert!(!self.holds.contains(&hold), "one hold, two requests");
                        self.holds.push(hold);
                        self.by_hold = (proof.clone(), 1, what == For::Deletion);
                    } else {
                        // By itself only the one repeat, and with the same proof.
                        assert_eq!(
                            (&self.by_hold.0, self.by_hold.1),
                            (&proof, 1),
                            "nobody has held it"
                        );
                        self.by_hold.1 = 2;
                    }
                    assert!(self.phone.now.steady <= self.proofs[&proof], "an old proof");
                    assert_eq!(pass.token.expose(), token(OWN), "another account");
                    let body: serde_json::Value =
                        serde_json::from_slice(&pass.target.body()).unwrap();
                    self.arrives(call, proof, body["attach_to"].as_str(), self.by_hold.2);
                }
                Action::Look(call, _) => {
                    let end = match self.is_lost() {
                        true => Err(DeletionError::Transport),
                        false => Ok(DeletionReadReply {
                            deletion: self.pending.map(|number| view(number, "pending")),
                            apple_revocation: self.apple(),
                        }),
                    };
                    self.later(Event::Looked(call, end));
                }
                Action::Send(request) => self.signs_in(&request),
                Action::Ask(number, _) => self.ask = Some(number),
                Action::Keep(_) | Action::Forget => {}
                Action::Pending(view) => {
                    assert!(view.cancel_reason.is_none());
                    self.reached.0 += 1;
                    // The rules for every deletion show it from now on, and say so.
                    self.later(Event::Pending(self.pending.is_some()));
                }
                Action::NoLongerPending(..) => self.later(Event::Pending(self.pending.is_some())),
                Action::AccountEnded => panic!("nobody has ended it"),
            }
        }
    }

    /// A request reaches the account, or it doesn't.
    fn arrives(&mut self, call: CallId, proof: String, attach_to: Option<&str>, was_first: bool) {
        let end = if self.is_lost() {
            Err(DeletionError::Transport)
        } else if let Some(id) = attach_to {
            self.attachments += 1;
            match self.pending {
                Some(number) if view(number, "pending").deletion_id == id => {
                    self.apple_ready = true;
                    Ok(number)
                }
                _ => {
                    self.stale_attachments += 1;
                    Err(DeletionError::DeletionNotPending)
                }
            }
        } else {
            match (self.pending, self.made.get(&proof)) {
                (Some(number), _) => Ok(number),
                // It was asked for with this proof, and somebody has cancelled that.
                (None, Some(_)) => Err(DeletionError::StepUpRequired),
                (None, None) if self.random.one_in(6) => {
                    Err(DeletionError::ApprovalUnavailable { retry_after_s: 60 })
                }
                (None, None) => {
                    assert!(
                        was_first,
                        "the Apple step began a deletion without the first held button"
                    );
                    self.deletions += 1;
                    self.pending = Some(self.deletions);
                    self.apple_ready = false;
                    self.made.insert(proof, self.deletions);
                    Ok(self.deletions)
                }
            }
        };
        let is_heard = !self.is_lost();
        let end = end.and_then(|number| match is_heard {
            false => Err(DeletionError::Transport),
            true => Ok(DeletionRequestReply {
                status: DeletionRequestStatus::Pending,
                deletion: view(number, "pending"),
                apple_revocation: self.apple(),
            }),
        });
        self.later(Event::Requested(call, end));
    }

    fn apple(&self) -> AppleRevocation {
        match (self.pending.is_some(), self.apple_ready) {
            (false, _) => AppleRevocation::None,
            (true, false) => AppleRevocation::Offered,
            (true, true) => AppleRevocation::Ready,
        }
    }

    fn signs_in(&mut self, request: &phone_join::Request) {
        if self.is_lost() {
            return self.later(Event::NotAnswered(request.number));
        }
        let path = request.route.path();
        let body = if path.ends_with("email/start") {
            json!({"status": "sent", "login_handle": HANDLE, "expires_in": 600})
        } else if path.ends_with("start") {
            let page = "https://appleid.example.test/";
            json!({"login_handle": HANDLE, "authorize_url": page, "expires_in": 600})
        } else if !self.is_well && self.random.one_in(5) {
            // No proof comes out of it, so whatever goes to the account after this would have one that nobody has given.
            self.refused += 1;
            let said = json!({"error": "address_has_account", "methods": ["github"]});
            let refused = phone_join::Answer {
                status: 409,
                ..answer(&said)
            };
            return self.later(Event::Answered(request.number, refused));
        } else {
            let proof = format!("proof-{}", self.proofs.len());
            // The five minutes begin here, and the answer can take its time.
            self.proofs
                .insert(proof.clone(), self.phone.now.steady + 5 * MINUTE);
            let account = if self.random.one_in(5) { OTHER } else { OWN };
            done(account, &proof)
        };
        self.later(Event::Answered(request.number, answer(&body)));
    }

    fn person(&mut self) {
        let Some(page) = self.phone.asking.page() else {
            return self.does(Event::Open);
        };
        let any = self.random.below(10);
        let event = match page.step {
            _ if any == 0 => Event::Back,
            _ if any == 1 && self.random.one_in(3) => Event::Leave,
            Step::Overview => Event::Continue,
            Step::SignIn {
                page: AgainPage::EmailCode { .. },
                ..
            } => Event::EnterCode(Secret::new("04711234")),
            Step::SignIn { .. } => match self.ask.take() {
                Some(_) if any > 3 => Event::Returned(Secret::new(format!(
                    "https://account.cortexkit.io/v1/login/app-return?login_handle={HANDLE}&code=code"
                ))),
                Some(number) => Event::Android(number, AndroidAnswer::Cancelled),
                None if any > 6 => Event::SignIn(apple()),
                None => Event::SignIn(mail()),
            },
            Step::Hold { hold, .. } if any > 3 => Event::Held(hold),
            // One that was on the screen before.
            Step::Hold { hold, .. } => Event::Held(HoldId(hold.0.saturating_sub(any))),
            Step::Sending { .. } => {
                let last = self.holds.last().copied();
                Event::Held(last.unwrap_or(HoldId(0)))
            }
            Step::Unsure { .. } => Event::LookAgain,
            Step::OnlyAdmin | Step::Finished => Event::Back,
            Step::Asked { .. } => Event::SignIn(apple()),
        };
        self.does(event);
    }

    fn passes(&mut self, span: i64) {
        let end = self.phone.now.steady + span;
        let mut turns = 0;
        loop {
            turns += 1;
            assert!(turns < 10_000, "it runs in a circle");
            let wake = self.phone.asking.wake_at().filter(|at| *at <= end);
            let next = (self.ways.iter().enumerate())
                .min_by_key(|(place, (at, _))| (*at, *place))
                .map(|(place, (at, _))| (*at, place))
                .filter(|(at, _)| *at <= end);
            match (next, wake) {
                (Some((at, place)), wake) if wake.is_none_or(|wake| at <= wake) => {
                    self.phone.waits((at - self.phone.now.steady).max(0));
                    let (_, event) = self.ways.remove(place);
                    let event = match event {
                        // The rules that tell it go by the versions, so what they say last is true.
                        Event::Pending(_) => Event::Pending(self.pending.is_some()),
                        event => event,
                    };
                    self.does(event);
                }
                (_, Some(at)) => {
                    self.phone.waits((at - self.phone.now.steady).max(0));
                    self.does(Event::Tick);
                }
                (_, None) => break,
            }
        }
        self.phone.waits(end - self.phone.now.steady);
    }

    fn step(&mut self) {
        match self.random.below(14) {
            0 => {
                // Another device can also replace a deletion before this phone hears that it was cancelled.
                if self.pending.is_none() || self.random.one_in(3) {
                    self.deletions += 1;
                    self.pending = Some(self.deletions);
                } else {
                    self.pending = None;
                }
                self.apple_ready = false;
                self.later(Event::Pending(self.pending.is_some()));
            }
            1 if self.random.one_in(4) => {
                self.log.push("the app ends".to_owned());
                self.phone.starts_again();
                // The numbers of the last run mean nothing any more, and its answers find nobody.
                self.ways.clear();
                self.holds.clear();
                self.ask = None;
                self.does(Event::Pending(self.pending.is_some()));
            }
            _ => self.person(),
        }
        let spans = [10, 400, 3 * SECOND, 30 * SECOND, 6 * MINUTE];
        let span = spans[self.random.below(5) as usize];
        self.passes(span);
    }

    /// Everything has arrived. Then the person can still ask for it, whatever has happened before.
    fn gets_well(&mut self) {
        self.log.push("it gets well".to_owned());
        self.is_well = true;
        self.passes(20 * MINUTE);
        self.pending = None;
        self.does(Event::Pending(true));
        self.does(Event::Pending(false));
        self.does(Event::Leave);
        self.phone.opens();
        self.ask = None;
        let actions = self.phone.signs_in(OWN, "the last proof");
        assert!(!actions.iter().any(|it| matches!(it, Action::Request(..))));
        let requests = self.phone.requests.len();
        self.phone.holds();
        self.phone.passes(SECOND);
        assert_eq!(self.phone.requests.len(), requests + 1);
        self.reached.1 += 1;
    }
}

impl Drop for World {
    fn drop(&mut self) {
        if std::thread::panicking() {
            let from = self.log.len().saturating_sub(60);
            eprintln!("{}", self.log[from..].join("\n"));
        }
    }
}

#[test]
fn it_is_never_asked_for_without_one_hold() {
    let (mut asked, mut requests, mut repeated, mut refused) = (0, 0, 0, 0);
    let (mut attachments, mut stale) = (0, 0);
    for case in 0..1_500 {
        let mut world = World::new(case);
        for _ in 0..60 {
            world.step();
        }
        asked += world.reached.0;
        requests += world.sent.len();
        refused += world.refused;
        repeated += world.sent.values().filter(|times| **times > 1).count();
        attachments += world.attachments;
        stale += world.stale_attachments;
        world.gets_well();
    }
    // The world must really reach what it is about.
    let counts = format!(
        "{asked} taken, {requests} proofs sent, {repeated} of them again, {refused} addresses with an account"
    );
    let is_lively = asked > 500 && requests > 500 && repeated > 100 && refused > 500;
    assert!(is_lively, "{counts}");
    assert!(
        attachments > stale && stale > 0,
        "{attachments} attachments, {stale} no longer pending"
    );
}
