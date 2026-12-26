//! A [`FakeComputer`] that offers a paired phone to pair with others, too, as its own person has confirmed it there.
//!
//! What it sends is made of the library's own types, so the phone gets nothing that a real computer couldn't say. The others have to be
//! [`FakeComputer`]s as well, and each of them does its real handshake with the phone.

use fed_core::identity::PublicKey;
use fed_core::remote_pair::{Attempt, Class, Window};
use fed_core::remote_pair_batch::{
    BatchOutcome, BatchState, Class as OfferClass, Device, DeviceTarget, ExclusionReason,
    Generation, LowerHex, OfferAcceptParams, OfferReportParams, OfferWatchReply, TargetCode,
    TargetState, Verdict, VerdictResult,
};
use serde_json::{Value, json};

use super::computer::{Asked, FakeComputer, Inside, Offer, Reply, frame};
use crate::computer::lock;

const WATCH: &str = "callosum.remote_pairing_offer_watch";
const ACCEPT: &str = "callosum.remote_pairing_offer_accept";
const REPORT: &str = "callosum.remote_pairing_offer_report";

/// What a computer has to offer so that a phone can hear of its offers. One without them doesn't know offers at all.
pub const CAN_OFFER: [Offer; 3] = [
    Offer::Watches("callosum", WATCH),
    Offer::Changes("callosum", ACCEPT),
    Offer::Changes("callosum", REPORT),
];

/// An offer, from the yes of the person at this computer on.
pub(super) struct Offering {
    id: u8,
    phone: PublicKey,
    state: BatchState,
    outcome: Option<BatchOutcome>,
    targets: Vec<Target>,
}

struct Target {
    computer: FakeComputer,
    name: String,
    /// The key under which it's offered. A wrong one is somebody who pretends.
    key: PublicKey,
    /// Why it can't be opened from here.
    refuses: Option<TargetCode>,
    /// Somebody is in between, so the two codes differ.
    is_intercepted: bool,
    state: TargetState,
    code: Option<TargetCode>,
    window: Option<Window>,
    /// What the computer itself has computed.
    its_hash: Option<[u8; 32]>,
    /// What the phone has reported.
    reported: Option<[u8; 32]>,
    verdict: Option<[u8; 32]>,
}

/// What one of the others says to the computer that offers it.
pub(super) enum News {
    Code(Attempt),
    /// It's over, and whether the phone was added.
    Over(bool),
}

/// One computer of an offer that is made.
#[derive(Clone)]
pub struct Offered {
    computer: FakeComputer,
    name: String,
    refuses: Option<TargetCode>,
    is_intercepted: bool,
}

impl Offered {
    /// This computer under this name.
    pub fn new(computer: &FakeComputer, name: &str) -> Self {
        Self {
            computer: computer.clone(),
            name: name.to_owned(),
            refuses: None,
            is_intercepted: false,
        }
    }

    /// The computer that offers can't open it, and says this code of the protocol.
    ///
    /// # Panics
    ///
    /// When the protocol doesn't have the code.
    pub fn refused(mut self, code: &str) -> Self {
        let code = serde_json::from_value(code.into());
        self.refuses = Some(code.expect("a code of the protocol"));
        self
    }

    /// Somebody is in between.
    pub fn intercepted(mut self) -> Self {
        self.is_intercepted = true;
        self
    }
}

impl FakeComputer {
    /// The person at this computer has ticked these others for the phone. A phone that listens hears it at once, and one that listens later
    /// in the same session as soon as it does.
    pub fn offers_to_pair(&self, phone: PublicKey, others: &[Offered]) {
        let targets = others.iter().map(|its| Target {
            computer: its.computer.clone(),
            name: its.name.clone(),
            key: its.computer.key(),
            refuses: its.refuses,
            is_intercepted: its.is_intercepted,
            state: TargetState::Waiting,
            code: None,
            window: None,
            its_hash: None,
            reported: None,
            verdict: None,
        });
        {
            let mut state = self.state();
            let id = state.offering.as_ref().map_or(1, |last| last.id + 1);
            state.offering = Some(Offering {
                id,
                phone,
                state: BatchState::Offered,
                outcome: None,
                targets: targets.collect(),
            });
        }
        self.tells_the_offer();
    }

    /// Its two minutes are over, or its person has taken it back.
    pub fn takes_the_offer_back(&self) {
        if let Some(offering) = &mut self.state().offering {
            offering.is_cancelled();
        }
        self.tells_the_offer();
    }

    /// How far each of its computers is, by what this one has seen: the words of the protocol.
    pub fn offered_states(&self) -> Vec<&'static str> {
        let state = self.state();
        let targets = state.offering.iter().flat_map(|its| &its.targets);
        targets.map(|its| its.state.as_str()).collect()
    }

    fn tells_the_offer(&self) {
        let body = self.state().offering.as_ref().map(Offering::body);
        if let Some(body) = body {
            self.notify(WATCH, &body);
        }
    }

    /// Whoever asks for the offers gets the one that is open.
    pub(super) fn watches_the_offers(&self, session: usize, watch: u64, operation: &str) {
        let state = self.state();
        if operation != WATCH {
            return;
        }
        let open = state.offering.as_ref();
        if let Some(offering) = open.filter(|its| its.state != BatchState::Ended) {
            let notice = json!({"type": "notice", "id": watch});
            state.sessions[session].send(frame(&notice, offering.body()));
        }
    }

    /// One of the others has something to say.
    pub(super) fn hears(&self, target: PublicKey, news: News) {
        let computer = {
            let mut state = self.state();
            let Some(offering) = &mut state.offering else {
                return;
            };
            let its = offering.targets.iter_mut().find(|its| its.key == target);
            let Some(its) = its else { return };
            match news {
                News::Code(attempt) => {
                    its.its_hash = Some(attempt.transcript_hash);
                    its.compares()
                }
                News::Over(granted) => {
                    if its.state == TargetState::Matched || its.state == TargetState::Opened {
                        its.state = if granted {
                            TargetState::Granted
                        } else {
                            TargetState::NotGranted
                        };
                        its.code = (!granted).then_some(TargetCode::Failed);
                    }
                    offering.looks_whether_its_over();
                    None
                }
            }
        };
        self.follows(computer);
    }

    /// Lets the other computer know what this one makes of the two codes, and tells the phone.
    fn follows(&self, compared: Option<(Self, bool)>) {
        self.tells_the_offer();
        if let Some((computer, is_same)) = compared {
            if is_same {
                computer.decides(true);
            } else {
                computer.hangs_up_on_comparing();
            }
        }
    }
}

impl Inside {
    /// The phone's answers to an offer.
    pub(super) fn asks_about_the_offer(&self, asked: &Asked) -> Option<Reply> {
        let document: Value = serde_json::from_slice(&asked.body).ok()?;
        let params = document["params"].clone();
        let refused = || Some(Reply::Refused("fed_pairing_not_found", Value::Null));
        match asked.operation.as_str() {
            ACCEPT => {
                let params: OfferAcceptParams = serde_json::from_value(params).ok()?;
                let mut state = lock(&self.state);
                match &mut state.offering {
                    Some(offering) if offering.batch() == params.batch_id => {
                        offering.is_accepted(&params);
                    }
                    _ => return refused(),
                }
            }
            REPORT => {
                let params: OfferReportParams = serde_json::from_value(params).ok()?;
                let mut state = lock(&self.state);
                match &mut state.offering {
                    Some(offering) if offering.batch() == params.batch_id => {
                        offering.is_reported(&params);
                    }
                    _ => return refused(),
                }
            }
            _ => return None,
        }
        Some(Reply::Body(b"{}".to_vec()))
    }
}

impl FakeComputer {
    /// What comes of an answer, once the phone has its receipt.
    pub(super) fn goes_on_with_the_offer(&self, operation: &str) {
        if operation == ACCEPT {
            let (phone, to_open) = {
                let state = self.state();
                // The answer can have been for an earlier offer, and then nobody has said yes to this one.
                let offering = state.offering.as_ref();
                let Some(offering) = offering.filter(|its| its.state == BatchState::Pairing) else {
                    return;
                };
                let opens = |its: &&Target| its.state == TargetState::Waiting;
                let open = offering.targets.iter().filter(opens);
                let open: Vec<_> = open
                    .map(|its| (its.key, its.computer.clone(), its.refuses))
                    .collect();
                (offering.phone, open)
            };
            for (key, computer, refuses) in to_open {
                let window = match refuses {
                    Some(_) => None,
                    None => {
                        let own = Some(&self.0);
                        Some(computer.opens(phone, self.key(), "studio", Class::Phone, own))
                    }
                };
                let mut state = self.state();
                let targets = state.offering.iter_mut().flat_map(|its| &mut its.targets);
                for its in targets.filter(|its| its.key == key) {
                    (its.window, its.code) = (window, refuses);
                    its.state = if window.is_some() {
                        TargetState::Opened
                    } else {
                        TargetState::Skipped
                    };
                }
            }
            if let Some(offering) = &mut self.state().offering {
                offering.looks_whether_its_over();
            }
            self.tells_the_offer();
        } else if operation == REPORT {
            let compared: Vec<_> = {
                let mut state = self.state();
                let targets = state.offering.iter_mut().flat_map(|its| &mut its.targets);
                targets.filter_map(Target::compares).collect()
            };
            for one in compared {
                self.follows(Some(one));
            }
        }
    }
}

impl Offering {
    fn batch(&self) -> LowerHex<16> {
        LowerHex([self.id; 16])
    }

    fn is_accepted(&mut self, params: &OfferAcceptParams) {
        for its in &mut self.targets {
            let key = LowerHex(*its.key.as_bytes());
            let excluded = params.excluded.iter().find(|out| out.target_key == key);
            its.state = match excluded.map(|out| out.reason) {
                Some(ExclusionReason::KeyDisagrees) => TargetState::KeyDisagrees,
                Some(ExclusionReason::AlreadyPaired) => TargetState::AlreadyPaired,
                Some(ExclusionReason::Declined) => TargetState::Declined,
                None => {
                    assert!(params.targets.contains(&key), "each one is named once");
                    TargetState::Waiting
                }
            };
        }
        self.state = BatchState::Pairing;
        if params.targets.is_empty() {
            (self.state, self.outcome) = (BatchState::Ended, Some(BatchOutcome::Declined));
        }
    }

    fn is_reported(&mut self, params: &OfferReportParams) {
        let key = params.target_key;
        let mut targets = self.targets.iter_mut();
        if let Some(its) = targets.find(|its| its.key.as_bytes() == &key.0)
            && its
                .window
                .is_some_and(|window| window.id == params.window_id.0)
        {
            its.reported.get_or_insert(params.transcript_hash.0);
        }
    }

    fn is_cancelled(&mut self) {
        for its in &mut self.targets {
            match its.state {
                TargetState::Waiting => {
                    (its.state, its.code) = (TargetState::Skipped, Some(TargetCode::Expired));
                }
                TargetState::Opened => {
                    (its.state, its.code) = (TargetState::Expired, Some(TargetCode::Expired));
                }
                _ => {}
            }
        }
        (self.state, self.outcome) = (BatchState::Ended, Some(BatchOutcome::Cancelled));
    }

    fn looks_whether_its_over(&mut self) {
        let goes_on = |its: &Target| {
            use TargetState::{Matched, Opened, Waiting};
            matches!(its.state, Waiting | Opened | Matched)
        };
        if self.state == BatchState::Pairing && !self.targets.iter().any(goes_on) {
            (self.state, self.outcome) = (BatchState::Ended, Some(BatchOutcome::Completed));
        }
    }

    fn body(&self) -> Vec<u8> {
        let fingerprint = |key: PublicKey| {
            serde_json::from_value(key.fingerprint().into()).expect("it's a fingerprint")
        };
        let target = |its: &Target| {
            // Before it was opened there's nothing that it could be bound to.
            let window = its.window;
            let generation = window.map(|window| Generation(window.generation));
            let window = window.map(|window| LowerHex(window.id));
            let verdict = its.verdict.and_then(|hash| {
                Some(Verdict {
                    result: VerdictResult::Matched,
                    window_id: window?,
                    generation: generation?,
                    transcript_hash: LowerHex(hash),
                })
            });
            DeviceTarget {
                fingerprint: fingerprint(its.key),
                name: its.name.clone(),
                target_key: LowerHex(*its.key.as_bytes()),
                state: its.state,
                code: its.code,
                window_id: window,
                generation,
                verdict,
            }
        };
        let reply = OfferWatchReply {
            batch_id: self.batch(),
            state: self.state,
            outcome: self.outcome,
            device: Device {
                fingerprint: fingerprint(self.phone),
                name: "a phone".to_owned(),
                class: OfferClass::Phone,
            },
            targets: self.targets.iter().map(target).collect(),
        };
        serde_json::to_vec(&reply).expect("a real computer could say it")
    }
}

impl Target {
    /// Compares the two codes as soon as both are there, once. Returns the other computer and whether they're the same.
    fn compares(&mut self) -> Option<(FakeComputer, bool)> {
        if self.state != TargetState::Opened {
            return None;
        }
        let (its, reported) = (self.its_hash?, self.reported?);
        let is_same = its == reported && !self.is_intercepted;
        if is_same {
            self.state = TargetState::Matched;
            self.verdict = Some(reported);
        } else {
            self.state = TargetState::Mismatch;
        }
        Some((self.computer.clone(), is_same))
    }
}
