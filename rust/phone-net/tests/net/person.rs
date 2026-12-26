//! The person with the phone, and what the work loop does for them while they sign in and pair. The rules are the real ones of
//! `phone-join`, so the driver gets the orders that it gets in the app.

use std::time::Duration;

use phone_core::{AccountComputer, Membership, Order, ProofAnswer, ProofNumber, Report};
use phone_join::{
    Account, Action, Address, Ask, AskId, Event, Found, JoinFailure, Joining, Now, OfferSheet,
    Page, PairingResult, Phase, Record, Secret, SignInWith, Unfinished,
};
use phone_net::fakes::{Device, FakeComputer, MAILED, Seen};

use crate::scene::Scene;

/// What Android does when it's asked for a new key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Android {
    MakesKeys,
    HasNone,
    IsSlow,
}

/// The certificates of every key that Android makes here.
pub fn chain() -> Vec<Vec<u8>> {
    vec![b"the key's own".to_vec(), b"the root".to_vec()]
}

pub struct Person {
    joining: Joining,
    now: Now,
    /// How the phone stood at the start.
    pub stood: Account,
    pub membership: Membership,
    /// The computers of the account that aren't paired.
    pub account: Vec<AccountComputer>,
    pub android: Android,
    /// The questions for keys that Android was too slow for.
    pub keys: Vec<ProofNumber>,
    /// Everything that the driver has told since the start.
    pub heard: Vec<Report>,
    /// What Android was asked for.
    pub asks: Vec<(AskId, Ask)>,
    /// What the driver was ordered.
    pub orders: Vec<Action>,
    /// How often the link has to be made anew.
    pub anew: usize,
}

impl Person {
    /// Opens the app.
    pub fn new(scene: &mut Scene) -> Self {
        scene.hears_lists = true;
        scene.hears_account = true;
        let stood = scene.standing();
        let person = Self::with(scene, stood.clone());
        if let Account::Joined { .. } = stood {
            scene.order(Order::Account(true));
        }
        person
    }

    /// A second work loop beside another one, which no app has. For orders that an honest one never gives.
    pub fn beside(scene: &mut Scene) -> Self {
        let has_computers = false;
        Self::with(scene, Account::Joined { has_computers })
    }

    fn with(scene: &mut Scene, stood: Account) -> Self {
        let now = Now {
            steady: 0,
            real: 1_798_000_000_000,
        };
        let kept = scene.phone.store.sign_in_begun().unwrap();
        let found = Found {
            record: kept.map(|kept| Record::new(kept.to_vec())),
            account: stood.clone(),
            phone_name: crate::scene::NAME.to_owned(),
        };
        let (joining, actions) = Joining::start(found, now);
        let (membership, _) = scene.phone.store.members().unwrap();
        let mut person = Self {
            joining,
            now,
            stood,
            membership,
            account: Vec::new(),
            android: Android::MakesKeys,
            keys: Vec::new(),
            heard: Vec::new(),
            asks: Vec::new(),
            orders: Vec::new(),
            anew: 0,
        };
        person.carries(scene, actions);
        person.does(scene, Event::Front);
        person
    }

    pub fn page(&self) -> Page {
        self.joining.page()
    }

    /// The sheet with the offer of a computer.
    pub fn sheet(&self) -> Option<OfferSheet> {
        self.joining.offer()
    }

    /// The computers whose answer is missing.
    pub fn unfinished(&self) -> &[Unfinished] {
        self.joining.unfinished()
    }

    /// Goes on until this is so, whatever it's about.
    pub fn until_it(&mut self, scene: &mut Scene, is_so: impl Fn(&Self) -> bool) {
        while !is_so(self) {
            self.hears(scene);
        }
    }

    /// Something that the person does, or that Android says.
    pub fn does(&mut self, scene: &mut Scene, event: Event) {
        let actions = self.joining.handle(event, self.now);
        self.carries(scene, actions);
    }

    fn carries(&mut self, scene: &mut Scene, actions: Vec<Action>) {
        for action in actions {
            let store = &scene.phone.store;
            match action {
                Action::Keep(record) => {
                    let until = self.now.real + 3_600_000;
                    store.keep_sign_in_begun(record.bytes(), until).unwrap();
                }
                Action::Forget => store.forget_sign_in_begun().unwrap(),
                Action::NoteUsed(digest) => {
                    let is_new = scene.phone.sent.use_code(&digest.0, self.now.real);
                    assert!(is_new.unwrap(), "a code was offered twice");
                }
                Action::KeepAddress {
                    account_id,
                    address,
                } => {
                    let address = address.as_ref().map(|its| its.as_str());
                    store.keep_account_address(&account_id, address).unwrap();
                }
                Action::Ask(number, ask) => self.asks.push((number, ask)),
                Action::ConnectAnew(_) => self.anew += 1,
                action => {
                    self.orders.push(action.clone());
                    scene.order(Order::Joining(action));
                }
            }
        }
    }

    /// The next report, and what the work loop does with it.
    pub fn hears(&mut self, scene: &mut Scene) {
        let report = scene.next();
        self.takes(scene, report);
    }

    pub fn takes(&mut self, scene: &mut Scene, report: Report) {
        self.heard.push(report.clone());
        match report {
            Report::Joining(event) => {
                let has_joined = matches!(event, Event::Joined(_));
                self.does(scene, event);
                if has_joined {
                    scene.order(Order::Account(true));
                }
            }
            Report::Membership(membership) => self.membership = membership,
            Report::AccountComputers(computers) => self.account = computers,
            Report::NewProofKeyWanted { proof, .. } => {
                let answer = match self.android {
                    Android::MakesKeys => Some(ProofAnswer::Chain(chain())),
                    Android::HasNone => None,
                    Android::IsSlow => return self.keys.push(proof),
                };
                scene.order(Order::Proof { proof, answer });
            }
            _ => {}
        }
    }

    /// Goes on until the page is as it should be.
    pub fn until(&mut self, scene: &mut Scene, is_so: impl Fn(&Page) -> bool) {
        while !is_so(&self.page()) {
            self.hears(scene);
        }
    }

    /// Lets the time pass for everybody.
    pub fn waits(&mut self, scene: &mut Scene, seconds: i64) {
        scene.pass(Duration::from_secs(seconds.unsigned_abs()));
        self.now.steady += seconds * 1_000;
        self.now.real += seconds * 1_000;
        for report in scene.all() {
            self.takes(scene, report);
        }
        self.does(scene, Event::Tick);
    }

    // The whole way

    /// Types the address and the code from the mail. What the account says to it comes later.
    pub fn signs_in(&mut self, scene: &mut Scene) {
        let address = Address::new("somebody@example.test");
        self.does(scene, Event::SignIn(SignInWith::Email(address)));
        self.until(scene, |page| matches!(page, Page::EmailCode { .. }));
        self.does(scene, Event::EnterCode(Secret::new(MAILED)));
        self.until(scene, |page| matches!(page, Page::Joining { .. }));
    }

    /// Signs in and joins the account.
    pub fn joins(&mut self, scene: &mut Scene) {
        self.signs_in(scene);
        self.until(scene, |page| {
            *page == (Page::NoComputer { after_all: false })
        });
    }

    /// Scans the code of a computer of the account.
    pub fn scans(&mut self, scene: &mut Scene, computer: &FakeComputer) {
        let code = computer.shows_code();
        scene.phone.finds(computer);
        self.scans_text(scene, &code);
    }

    pub fn scans_text(&mut self, scene: &mut Scene, code: &str) {
        self.does(scene, Event::Scanned(Secret::new(code)));
    }

    /// Goes on until the phone looks for the computer.
    pub fn dials(&mut self, scene: &mut Scene) {
        self.until(scene, |page| {
            let connecting = Phase::Connecting;
            matches!(page, Page::Pairing { phase, .. } if *phase == connecting)
        });
    }

    /// Goes on until the phone shows the words.
    pub fn words(&mut self, scene: &mut Scene) -> [String; 4] {
        loop {
            if let Page::Pairing {
                phase: Phase::Words(words),
                ..
            } = self.page()
            {
                return words;
            }
            self.hears(scene);
        }
    }

    /// Types the words on the computer, up to the question on the phone.
    pub fn is_asked(&mut self, scene: &mut Scene, computer: &FakeComputer) {
        let words = self.words(scene);
        if self.android == Android::MakesKeys {
            // The proof is sent before the words are shown, and nobody types so fast that it isn't there yet.
            scene.sees(computer, |log| log.contains(&Seen::Certificates(chain())));
        }
        assert!(computer.types(&words), "they are the same on both sides");
        self.until(scene, |page| {
            let asked = Phase::DidItAccept;
            matches!(page, Page::Pairing { phase, .. } if *phase == asked)
        });
    }

    /// Goes on until the pairing has ended.
    pub fn result(&mut self, scene: &mut Scene) -> PairingResult {
        loop {
            if let Some(Report::Joining(Event::PairingEnded(_, result))) = self.heard.last() {
                return *result;
            }
            self.hears(scene);
        }
    }

    /// Pairs with a computer, from its code to the end.
    pub fn pairs(&mut self, scene: &mut Scene, computer: &FakeComputer) {
        self.scans(scene, computer);
        self.is_asked(scene, computer);
        self.does(scene, Event::Accepted(true));
        assert_eq!(self.result(scene), PairingResult::Paired);
    }

    // What was heard

    /// Why calls of the library's joining have ended with nothing, in their order.
    pub fn failures(&self) -> Vec<JoinFailure> {
        let failures = self.heard.iter().filter_map(|report| match report {
            Report::Joining(Event::NotJoined(_, failure)) => Some(*failure),
            _ => None,
        });
        failures.collect()
    }

    pub fn heard_times(&self, is_one: impl Fn(&Report) -> bool) -> usize {
        self.heard.iter().filter(|report| is_one(report)).count()
    }
}

/// A computer that the account has in its list.
pub fn of_the_account(scene: &Scene) -> FakeComputer {
    let computer = scene.computer();
    let device = Device::new(computer.key(), "studio");
    scene.service.lists(&[device]);
    computer
}
