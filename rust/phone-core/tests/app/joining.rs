//! From an app that was opened for the first time to the first Fonso on the home page, and everything that can come in between.
//!
//! [`World::goes_on`] is a person who does what each page is there for. With it a test needs to say only what goes wrong.

use phone_core::phone_join::{
    Address, AndroidAnswer, Ask, Page, PairingEnd, Phase, Proof, ProofReason, RandomBytes, Secret,
    SignInWith, Trouble,
};
use phone_core::{
    AccountEnd, Answer, Closed, End, Error, Given, Kind, Membership, OnJoining, Order, Report,
    Signal, Stage,
};
use phone_join::Action;
use phone_store::Standing;

use crate::computer::Service;
use crate::entrance::{MAILED, keys_in};
use crate::screens::{Keystore, MakesKeys};
use crate::support::{MINUTE, SECOND, cases};
use crate::truth::name_of;
use crate::world::{Conduct, World, member_of};

/// The code with which the browser and the passkey come back.
const CODE: &str = "code-Cc2code-Cc2code-Cc2code-Cc2code-Cc2cod";

/// The ways to sign in.
#[derive(Clone, Copy, Debug, PartialEq)]
enum By {
    Mail,
    Passkey,
    Google,
    GitHub,
    Apple,
}

const WAYS: [By; 5] = [By::Mail, By::Passkey, By::Google, By::GitHub, By::Apple];

impl World {
    /// A phone on which the app was opened for the first time, and computers of the account, each with a Fonso.
    pub fn with_an_empty_phone(computers: usize) -> Self {
        let mut world = Self::new(computers, 1);
        world.membership = Membership::default();
        world.change_truth(|truth| {
            for at in 0..computers {
                truth.hire(at);
            }
        });
        world.open();
        world.run(SECOND);
        world
    }

    pub fn joining(&self) -> Option<&Page> {
        self.screens.app.as_ref()?.joining.as_ref()
    }

    pub fn is_pairing(&self) -> bool {
        matches!(self.joining(), Some(Page::Pairing { .. }))
    }

    pub fn does(&mut self, input: OnJoining) {
        self.command(Kind::Joining(input));
        self.settle();
    }

    fn begins(&mut self, by: By) {
        let with = match by {
            By::Mail => SignInWith::Email(Address::new("somebody@example.test")),
            By::Passkey => SignInWith::Passkey,
            By::Google => SignInWith::Google,
            By::GitHub => SignInWith::GitHub(RandomBytes::new([7; 32])),
            By::Apple => SignInWith::Apple(RandomBytes::new([7; 32])),
        };
        self.does(OnJoining::SignIn(with));
    }

    /// Answers the page of Android that is open. Returns the address with which the browser comes back.
    fn does_it_on_the_sheet(&mut self) -> Option<Secret> {
        let (number, ask) = self.screens.sheets.first().cloned()?;
        let answer = match ask {
            Ask::Passkey { .. } => AndroidAnswer::Passkey(Secret::new(r#"{"id":"x"}"#)),
            Ask::Google { .. } => AndroidAnswer::Google(Secret::new("a token")),
            Ask::OpenBrowser { url } => {
                let handle = url.expose().split("state=").nth(1).expect("it's there");
                return Some(Secret::new(format!(
                    "https://account.cortexkit.io/v1/login/app-return?login_handle={handle}&code={CODE}"
                )));
            }
        };
        self.screens.sheets.clear();
        self.command(Kind::Answer(number, Answer::SignIn(answer)));
        None
    }

    /// Does the one thing that the page is there for. Everybody else does what it needs, too.
    fn goes_on(&mut self, by: By) {
        let Some(page) = self.joining().cloned() else {
            return;
        };
        match page {
            Page::SignIn {
                under_way: None, ..
            } => self.begins(by),
            Page::SignIn { .. } if self.screens.sheets.is_empty() => {
                // The app was ended while the browser was open, or before it opened. Whoever waits in vain taps once more.
                self.waits_to_sign_in += 1;
                if self.waits_to_sign_in.is_multiple_of(100) {
                    self.begins(by);
                }
            }
            Page::SignIn { .. } => {
                if let Some(address) = self.does_it_on_the_sheet() {
                    self.does(OnJoining::Returned(address));
                }
            }
            Page::EmailCode {
                checking: false, ..
            } => self.does(OnJoining::EnterCode(Secret::new(MAILED))),
            Page::EmailCode { .. } => {}
            Page::Joining {
                trouble: Some(phone_join::Trouble::NoConnection),
            } => self.does(OnJoining::TryAgain),
            Page::Joining { .. } => {}
            Page::WaitingForApproval { .. } => self.approves(),
            Page::NoComputer { .. } | Page::PairingEnded { .. } => self.scans(0),
            Page::Pairing { phase, .. } => match phase {
                Phase::Words(words) => self.types(&words),
                Phase::DidItAccept => self.does(OnJoining::Accepted(true)),
                _ => {}
            },
            Page::Paired { .. } => self.does(OnJoining::Close),
            Page::Confirming { .. } | Page::ConfirmingEnded { .. } => {
                unreachable!("nobody compares a code here")
            }
            Page::Done => unreachable!("it isn't shown"),
        }
    }

    pub fn scans(&mut self, at: usize) {
        let code = self.shows_code(at);
        self.does(OnJoining::Scanned(Secret::new(code)));
    }

    /// Goes on until the ordinary pages are there.
    fn gets_in(&mut self, by: By) {
        self.gets_to(by, |page| page.is_none());
    }

    fn gets_to(&mut self, by: By, is_there: impl Fn(Option<&Page>) -> bool) {
        for _ in 0..400 {
            if is_there(self.joining()) {
                return;
            }
            self.goes_on(by);
            self.run(300);
        }
        panic!("it gets nowhere: {:?}", self.joining());
    }

    /// Signs in and stops where the first computer can be paired.
    pub fn joins(&mut self) {
        self.gets_to(By::Mail, |page| {
            page == Some(&Page::NoComputer { after_all: false })
        });
    }

    /// Signs in and stops where another device has to approve the phone.
    pub fn joins_until_it_waits(&mut self) {
        let waits = |page: Option<&Page>| matches!(page, Some(Page::WaitingForApproval { .. }));
        self.gets_to(By::Mail, waits);
    }

    /// Pairs with this computer and closes the page.
    pub fn pairs(&mut self, at: usize) {
        self.scans(at);
        self.gets_in(By::Mail);
    }

    fn phase(&self) -> Option<Phase> {
        match self.joining()? {
            Page::Pairing { phase, .. } => Some(phase.clone()),
            _ => None,
        }
    }

    /// Every key that the store wants to use is in Android's Keystore, and nothing else is but what waits for its end.
    fn keys_are_right(&self, lost: &[String]) {
        let keys = keys_in(self.folder.path());
        for (name, standing) in &keys {
            let is_there = self.screens.proof_keys.contains(name);
            match standing {
                Standing::Kept => assert!(is_there || lost.contains(name), "{name} is needed"),
                Standing::Offered | Standing::ToDelete => {}
            }
        }
        for name in &self.screens.proof_keys {
            assert!(
                keys.iter().any(|(its, _)| its == name),
                "{name} is forgotten"
            );
        }
    }
}

#[test]
fn an_empty_phone_gets_to_its_first_fonso_by_each_way() {
    for by in WAYS {
        for needs_approval in [false, true] {
            let mut world = World::with_an_empty_phone(1);
            world.entrance.needs_approval = needs_approval;
            assert_eq!(world.stage(), Stage::SignedOut);
            assert!(matches!(world.joining(), Some(Page::SignIn { .. })));
            assert!(!world.account, "nobody is signed in");
            world.gets_to(by, |page| matches!(page, Some(Page::Paired { .. })));
            let paired = Page::Paired {
                name: name_of(0),
                proof: Proof::Accepted,
            };
            assert_eq!(world.joining(), Some(&paired), "{by:?}");
            assert_eq!(
                world.screens.sheets,
                [],
                "everything of Android's is closed"
            );
            world.gets_in(by);
            world.run(MINUTE);
            assert_eq!(world.screens.home.rows.len(), 1);
            world.check_pages();
            // It's paired after a start, too, and nothing of all this is left.
            world.end_core();
            world.keys_are_right(&[]);
            world.open();
            world.run(MINUTE);
            assert_eq!(world.joining(), None);
            world.check_pages();
        }
    }
}

/// Only a code from a mail proves an address. For every other way the page may say no more than that the phone is signed in.
#[test]
fn the_page_knows_the_address_only_after_a_code_by_mail() {
    let address = |world: &World| {
        let facts = world.screens.app.as_ref().expect("a page");
        // It must not get into a log by way of the page.
        assert!(!format!("{facts:?}").contains("example.test"));
        let address = facts.account_address.as_ref();
        address.map(|its| its.as_str().to_owned())
    };
    for by in WAYS {
        let expected = (by == By::Mail).then(|| "somebody@example.test".to_owned());
        for needs_approval in [false, true] {
            let mut world = World::with_an_empty_phone(1);
            world.entrance.needs_approval = needs_approval;
            assert_eq!(address(&world), None);
            if needs_approval {
                world.gets_to(by, |page| {
                    matches!(page, Some(Page::WaitingForApproval { .. }))
                });
                assert_eq!(address(&world), None, "nobody is signed in yet");
                // It may take hours, and Android ends the app meanwhile.
                world.end_core();
                world.open();
                world.run(SECOND);
            }
            world.gets_to(by, |page| {
                page == Some(&Page::NoComputer { after_all: false })
            });
            assert_eq!(address(&world), expected, "{by:?}");
            world.end_core();
            world.open();
            world.run(SECOND);
            assert_eq!(address(&world), expected, "{by:?}");
            world.report(Report::AccountEnded(AccountEnd::DeviceRemoved));
            world.run(MINUTE);
            assert_eq!(address(&world), None);
        }
    }
}

/// At whatever point the app ends, the next one goes on: it never asks twice for one mail, pairs nobody without a yes, and never
/// offers a used code again.
#[test]
fn the_app_can_end_at_every_step_and_the_way_leads_on() {
    cases("the_app_can_end_at_every_step", 80, |case| {
        let by = WAYS[case as usize % 4];
        let mut world = World::with_an_empty_phone(1);
        world.random = crate::support::Random::new(case);
        world.entrance.needs_approval = world.random.once_in(3);
        for _ in 0..1 + case % 3 {
            for _ in 0..world.random.below(30) {
                world.goes_on(by);
                let time = world.random.between(0, 400);
                world.run(time);
            }
            if world.random.once_in(2) {
                // Something was tapped, and the core has done only a part of what comes of it.
                let steps = world.random.below(8);
                world.goes_on(by);
                world.half_settle(steps);
            }
            let had_yes = (world.entrance.orders.iter())
                .any(|order| matches!(order, Order::Joining(Action::AnswerPairing(_, true))));
            assert!(had_yes || world.membership.computers.is_empty());
            // Only the browser's return is given to a new process of the app.
            (world.screens.open)
                .retain(|_, command| matches!(command.kind, Kind::Joining(OnJoining::Returned(_))));
            world.end_core();
            world.open();
            world.run(SECOND);
            assert!(world.membership.computers.len() <= 1);
        }
        world.gets_in(by);
        world.run(MINUTE);
        world.check_pages();
        world.end_core();
        world.keys_are_right(&[]);
        // A code that a computer has seen is never offered again.
        let mut offered: Vec<&str> = (world.entrance.orders.iter())
            .filter_map(|order| match order {
                Order::Joining(Action::Pair { code, .. }) => Some(code.expose()),
                _ => None,
            })
            .collect();
        let count = offered.len();
        offered.dedup();
        assert_eq!(offered.len(), count);
    });
}

#[test]
fn nothing_opens_before_the_sign_in_is_on_the_storage() {
    let mut world = World::with_an_empty_phone(1);
    world.begins(By::GitHub);
    world.storage_hangs = true;
    world.run(SECOND);
    assert_eq!(world.screens.sheets, [], "the app would be gone with it");
    world.storage_hangs = false;
    world.run(0);
    assert!(matches!(
        world.screens.sheets[..],
        [(_, Ask::OpenBrowser { .. })]
    ));
    // So a new process knows what to do with the return.
    let address = world.does_it_on_the_sheet().expect("it's the browser");
    world.end_core();
    world.open();
    world.does(OnJoining::Returned(address));
    world.gets_to(By::GitHub, |page| {
        page == Some(&Page::NoComputer { after_all: false })
    });

    // The yes waits, too: a start has to know that it was given.
    world.scans(0);
    world.gets_to(By::GitHub, |page| {
        let asks = Phase::DidItAccept;
        matches!(page, Some(Page::Pairing { phase, .. }) if *phase == asks)
    });
    world.storage_hangs = true;
    let has_yes = |world: &World| {
        let mut orders = world.entrance.orders.iter();
        orders.any(|order| matches!(order, Order::Joining(Action::AnswerPairing(..))))
    };
    world.does(OnJoining::Accepted(true));
    world.run(SECOND);
    assert!(!has_yes(&world));
    world.storage_hangs = false;
    world.run(0);
    assert!(has_yes(&world));
}

#[test]
fn a_full_phone_can_still_sign_in_and_says_that_it_is_full() {
    let mut world = World::with_an_empty_phone(1);
    world.core().storage_fails(Some(Error::Full));
    world.begins(By::GitHub);
    world.run(SECOND);
    assert_eq!(world.screens.sheets.len(), 1);
    assert!(world.screens.app.as_ref().expect("a page").storage_full);
}

/// The return comes to a new process whose store or keys don't open yet. Every other command is refused then.
#[test]
fn the_return_from_the_browser_waits_until_everything_is_open() {
    let mut world = World::with_an_empty_phone(1);
    world.begins(By::GitHub);
    world.run(SECOND);
    let address = world.does_it_on_the_sheet().expect("it's the browser");
    world.end_core();
    world.screens.keystore = Keystore::Fails;
    world.open();
    let returned = world.command(Kind::Joining(OnJoining::Returned(address)));
    let other = world.command(Kind::Joining(OnJoining::SendAgain));
    world.run(MINUTE);
    assert_eq!(
        world.stage(),
        Stage::CantOpen {
            why: Closed::Keys,
            leaves: None
        }
    );
    assert_eq!(world.screens.ends.get(&returned), None);
    let refused = End::Refused(phone_core::Refused::Storage);
    assert_eq!(world.screens.ends.get(&other), Some(&refused));
    world.screens.keystore = Keystore::Works;
    world.command(Kind::KeysAgain);
    world.run(SECOND);
    assert_eq!(world.screens.ends.get(&returned), Some(&End::Done));
    world.gets_to(By::GitHub, |page| {
        page == Some(&Page::NoComputer { after_all: false })
    });
}

#[test]
fn a_return_that_nobody_knows_says_so() {
    let mut world = World::with_an_empty_phone(1);
    let handle = "7".repeat(43);
    let address = Secret::new(format!(
        "https://account.cortexkit.io/v1/login/app-return?login_handle={handle}&code={CODE}"
    ));
    world.does(OnJoining::Returned(address));
    let trouble = Some(Trouble::Interrupted);
    assert!(matches!(world.joining(), Some(Page::SignIn { trouble: its, .. }) if *its == trouble));
}

#[test]
fn another_way_closes_what_android_shows_for_the_last_one() {
    let mut world = World::with_an_empty_phone(1);
    world.begins(By::Passkey);
    world.run(SECOND);
    let (first, _) = world.screens.sheets[0].clone();
    // Two inputs at once.
    world.command(Kind::Joining(OnJoining::SignIn(SignInWith::Passkey)));
    world.command(Kind::Joining(OnJoining::SignIn(SignInWith::Google)));
    world.settle();
    assert_eq!(world.screens.sheets, [], "the core has taken it back");
    world.run(SECOND);
    assert!(matches!(
        world.screens.sheets[..],
        [(_, Ask::Google { .. })]
    ));
    let late = Answer::SignIn(AndroidAnswer::Cancelled);
    let late = world.command(Kind::Answer(first, late));
    world.settle();
    let too_late = End::Refused(phone_core::Refused::TooLate);
    assert_eq!(world.screens.ends.get(&late), Some(&too_late));
    assert_eq!(world.screens.sheets.len(), 1);
    world.does(OnJoining::Close);
    assert_eq!(world.screens.sheets, []);
}

// The first session, and the proof

fn connections(world: &World) -> u32 {
    world.tally.links
}

#[test]
fn a_session_without_a_signature_is_made_anew_once_and_only_the_second_answer_counts() {
    for lost in 0..3 {
        let mut world = World::with_an_empty_phone(1);
        world.joins();
        world.entrance.loses_signatures.insert(0, lost);
        world.scans(0);
        world.gets_to(By::Mail, |page| matches!(page, Some(Page::Paired { .. })));
        let paired = Page::Paired {
            name: name_of(0),
            proof: Proof::Accepted,
        };
        assert_eq!(world.joining(), Some(&paired));
        world.run(MINUTE);
        assert_eq!(connections(&world), 1 + lost.min(1), "{lost} were lost");
    }
}

/// What the page of the computers says about the trust of each.
fn trusted(world: &World) -> Vec<Proof> {
    let app = world.screens.app.as_ref().expect("the first page");
    app.computers.iter().map(|row| row.proof).collect()
}

#[test]
fn the_page_of_the_computers_says_what_each_has_said_last_about_the_phone() {
    let mut world = World::with_an_empty_phone(1);
    world.joins();
    world.pairs(0);
    assert_eq!(trusted(&world), [Proof::Accepted]);
    // It changes its mind, and says so in the next session.
    world.entrance.proven.insert(0, false);
    world.run(MINUTE);
    assert_eq!(trusted(&world), [Proof::Accepted]);
    world.break_session(0, 0);
    world.run(MINUTE);
    assert_eq!(trusted(&world), [Proof::NotAccepted(ProofReason::Unlocked)]);
    // What was said in the last run isn't known in this one until it's said again.
    world.behave(0, Service::OwnProof, Conduct::Hangs);
    world.end_core();
    world.open();
    world.run(MINUTE);
    assert_eq!(trusted(&world), [Proof::NotKnownYet]);
}

#[test]
fn a_computer_that_is_paired_gets_a_new_proof_and_only_a_new_session_says_so() {
    let mut world = World::with_an_empty_phone(1);
    world.screens.makes = MakesKeys::Never;
    world.joins();
    world.pairs(0);
    // It was paired without a proof, and says so.
    world.entrance.proven.insert(0, false);
    world.run(MINUTE);
    world.screens.makes = MakesKeys::AtOnce;
    let before = connections(&world);
    world.scans(0);
    // The old session is still there and says what it has always said.
    world.gets_to(By::Mail, |page| matches!(page, Some(Page::Paired { .. })));
    assert!(matches!(
        world.joining(),
        Some(Page::Paired {
            proof: Proof::Accepted,
            ..
        })
    ));
    assert_eq!(connections(&world), before + 1);
    assert_eq!(world.membership.computers.len(), 1);
}

#[test]
fn a_computer_that_is_away_after_the_pairing_is_told_as_not_known_yet_and_later() {
    let mut world = World::with_an_empty_phone(1);
    world.joins();
    world.scans(0);
    world.gets_to(By::Mail, |page| {
        let asks = Phase::DidItAccept;
        matches!(page, Some(Page::Pairing { phase, .. }) if *phase == asks)
    });
    world.vanish(0, 0);
    world.does(OnJoining::Accepted(true));
    world.run(10 * SECOND);
    assert_eq!(world.phase(), Some(Phase::ConnectingAgain));
    world.run(11 * SECOND);
    let paired = |proof| Page::Paired {
        name: name_of(0),
        proof,
    };
    assert_eq!(world.joining(), Some(&paired(Proof::NotKnownYet)));
    world.come_back(0);
    world.run(5 * SECOND);
    assert_eq!(world.joining(), Some(&paired(Proof::Accepted)));
}

/// An open session asks for a signature while Android is still busy with the key for another pairing.
#[test]
fn a_new_key_and_a_signature_can_be_asked_for_at_the_same_time() {
    let mut world = World::with_an_empty_phone(2);
    world.joins();
    world.pairs(0);
    world.screens.makes = MakesKeys::Slowly;
    // Two codes at once. Only the first one counts.
    let (first, second) = (world.shows_code(1), world.shows_code(1));
    world.command(Kind::Joining(OnJoining::Scanned(Secret::new(first))));
    world.command(Kind::Joining(OnJoining::Scanned(Secret::new(second))));
    world.run(2 * SECOND);
    assert_eq!(world.phase(), Some(Phase::GettingReady));
    let [(number, name)] = &world.screens.slow[..] else {
        panic!("{:?}", world.screens.slow);
    };
    let (number, name) = (*number, name.clone());
    // The other computer comes back meanwhile, and its session is signed.
    world.break_session(0, 0);
    world.run(2 * SECOND);
    assert!(world.living_session(0).is_some());
    world.screens.makes = MakesKeys::AtOnce;
    let ask = phone_core::Ask::NewProofKey {
        key: name,
        challenge: [0; 32],
    };
    let answer = world.screens.answer_about_a_key(&ask);
    world.screens.slow.clear();
    world.command(Kind::Answer(number, answer));
    world.gets_in(By::Mail);
    world.run(MINUTE);
    assert_eq!(world.membership.computers.len(), 2);
    world.check_pages();
    world.end_core();
    world.keys_are_right(&[]);
}

/// Pairings with one computer whose ends come late and in any order, an app that ends between the store and Android, and an Android
/// that has lost a key or doesn't delete one now.
#[test]
fn no_key_that_is_needed_is_ever_deleted() {
    cases("no_key_that_is_needed", 60, |case| {
        let mut world = World::with_an_empty_phone(2);
        world.random = crate::support::Random::new(case);
        world.joins();
        let mut lost = Vec::new();
        for _ in 0..12 {
            match world.random.below(8) {
                0..3 => {
                    let at = world.random.below(2);
                    world.scans(at);
                }
                3 => world.does(OnJoining::Close),
                4 => {
                    let makes = [MakesKeys::AtOnce, MakesKeys::Slowly, MakesKeys::Never];
                    world.screens.makes = world.random.one_of(&makes);
                }
                5 => world.screens.keeps_keys = world.random.once_in(2),
                6 => {
                    let first = world.screens.proof_keys.pop_first();
                    lost.extend(first);
                }
                _ => {
                    let steps = world.random.below(10);
                    world.half_settle(steps);
                    world.end_core();
                    world.keys_are_right(&lost);
                    world.open();
                }
            }
            for _ in 0..world.random.below(25) {
                world.goes_on(By::Mail);
                let time = world.random.between(0, 900);
                world.run(time);
            }
            // Android gets the key ready at last, perhaps long after the pairing has ended.
            for (number, key) in std::mem::take(&mut world.screens.slow) {
                if world.random.once_in(3) {
                    world.screens.slow.push((number, key));
                    continue;
                }
                world.screens.proof_keys.insert(key);
                let chain = phone_core::ProofAnswer::Chain(vec![b"its own".to_vec()]);
                world.command(Kind::Answer(number, Answer::Proof(chain)));
                world.settle();
            }
        }
        // In the end nothing is left over either.
        world.screens.keeps_keys = false;
        world.screens.makes = MakesKeys::AtOnce;
        world.does(OnJoining::Close);
        world.run(MINUTE);
        world.end_core();
        world.open();
        world.run(MINUTE);
        world.end_core();
        world.keys_are_right(&lost);
        let is_over = |(_, standing): &(String, Standing)| *standing == Standing::ToDelete;
        assert!(!keys_in(world.folder.path()).iter().any(is_over));
    });
}

// The back

pub fn words_are_there(world: &mut World) {
    world.scans(0);
    world.gets_to(By::Mail, |page| {
        matches!(
            page,
            Some(Page::Pairing {
                phase: Phase::Words(_),
                ..
            })
        )
    });
}

#[test]
fn a_pairing_goes_on_while_the_person_looks_at_something_else() {
    let mut world = World::with_an_empty_phone(1);
    world.joins();
    words_are_there(&mut world);
    world.go_back();
    world.run(100 * SECOND);
    assert!(world.account, "the way to the computer may lead through it");
    world.types(&crate::entrance::four_words());
    world.run(SECOND);
    assert_eq!(world.phase(), Some(Phase::DidItAccept));
    world.go_front();
    world.does(OnJoining::Accepted(true));
    world.gets_in(By::Mail);
    world.run(MINUTE);
    world.check_pages();
}

#[test]
fn after_three_minutes_in_the_back_a_pairing_is_given_up_with_a_reason() {
    let mut world = World::with_an_empty_phone(1);
    world.joins();
    words_are_there(&mut world);
    world.types(&crate::entrance::four_words());
    world.go_back();
    world.run(3 * MINUTE + SECOND);
    let Some(Page::PairingEnded { why, .. }) = world.joining() else {
        panic!("{:?}", world.joining());
    };
    assert_eq!(*why, PairingEnd::TookTooLong);
    world.run(MINUTE);
    assert!(!world.account, "everything is closed now");
    assert_eq!(world.membership.computers, []);
    world.go_front();
    world.gets_in(By::Mail);
}

// Small things

#[test]
fn the_page_says_when_android_keeps_the_app_from_the_network_at_home() {
    for (signal, has_internet, expected) in [
        (None, false, PairingEnd::NoNetworkPath),
        (Some(true), false, PairingEnd::NoNetworkPath),
        (Some(false), false, PairingEnd::LocalNetworkNotAllowed),
        // With internet, the way over the account was open, and that one needs no home network.
        (Some(false), true, PairingEnd::NoNetworkPath),
    ] {
        let mut world = World::with_an_empty_phone(1);
        world.entrance.has_internet = has_internet;
        world.joins();
        world.vanish(0, 0);
        if let Some(may) = signal {
            world.signal(Signal::LocalNetwork(may));
        }
        world.scans(0);
        world.run(5 * SECOND);
        assert!(
            matches!(world.joining(), Some(Page::PairingEnded { why, .. }) if *why == expected)
        );
    }
}

/// Everything here can hold secrets, and a debug text ends up in a record some day.
#[test]
fn no_secret_is_in_a_debug_text() {
    let secret = || Secret::new("a secret");
    let answer = AndroidAnswer::Google(secret());
    let texts = [
        format!("{:?}", Kind::Joining(OnJoining::EnterCode(secret()))),
        format!("{:?}", Kind::Joining(OnJoining::Scanned(secret()))),
        format!("{:?}", Kind::Joining(OnJoining::Returned(secret()))),
        format!("{:?}", Kind::Answer(1, Answer::SignIn(answer))),
        format!(
            "{:?}",
            phone_core::Ask::SignIn(Ask::OpenBrowser { url: secret() })
        ),
    ];
    for text in texts {
        assert!(!text.contains("a secret"), "{text}");
    }
}

/// A phone that has been signed in for a year has nothing of all this.
#[test]
fn at_rest_joining_costs_nothing() {
    let mut world = World::new(1, 1);
    world.comes_to_rest();
    assert_eq!(world.joining(), None);
    let turns = world.core_turns();
    world.run(crate::support::DAY);
    assert_eq!(world.core_turns(), turns);
}

/// A computer that didn't know the phone any more is connected again after it was paired again.
#[test]
fn a_computer_that_had_refused_the_phone_is_tried_again_after_a_new_proof() {
    let mut world = World::new(1, 1);
    world.change_truth(|truth| {
        truth.hire(0);
    });
    world.comes_to_rest();
    let (_, _, link) = world.last_numbers();
    world.report(phone_core::Report::LinkRefused(link));
    world.run(MINUTE);
    assert!(world.living_session(0).is_none());
    world.scans(0);
    world.gets_in(By::Mail);
    world.run(MINUTE);
    world.check_pages();
}

/// The row says which of the two needs the update. The computer stays paired, its rows stay, and the next session ends it.
#[test]
fn a_computer_without_a_common_version_keeps_its_rows_and_comes_back_by_itself() {
    use phone_core::{Older, Reach, Report};
    for older in [Older::ThisApp, Older::TheOther] {
        let mut world = World::new(1, 1);
        world.change_truth(|truth| {
            truth.hire(0);
        });
        world.comes_to_rest();
        let rows = world.screens.home.rows.len();
        assert!(rows > 0, "somebody works there");
        let (_, _, link) = world.last_numbers();
        world.vanish(0, 0);
        world.report(Report::NoCommonVersion(link, older));
        world.run(MINUTE);
        let is_too_old = |reach: Option<Reach>| matches!(reach, Some(Reach::TooOld { older: its, .. }) if its == older);
        let shown = &world.screens.home.rows;
        assert_eq!(shown.len(), rows);
        assert!(shown.iter().all(|row| is_too_old(row.reach)), "{shown:?}");
        world.come_back(0);
        world.run(3 * MINUTE);
        let shown = &world.screens.home.rows;
        assert_eq!(shown.len(), rows);
        assert!(!shown.iter().any(|row| is_too_old(row.reach)), "{shown:?}");
        world.check_pages();
    }
}

/// An account that can't be opened any more, although the key is right. The file is put aside and nothing is deleted.
#[test]
fn an_account_that_cant_be_opened_is_told_like_a_lost_file() {
    let mut world = World::new(1, 1);
    world.comes_to_rest();
    world.end_core();
    crate::entrance::with_store(world.folder.path(), |store| {
        store.break_the_account().expect("it can be written");
    });
    world.open();
    world.run(MINUTE);
    let app = world.screens.app.as_ref().expect("a page");
    assert_eq!(app.lost, Some(phone_core::Reason::AccountUnreadable));
    assert_eq!(app.stage, Stage::SignedOut);
    assert!(matches!(world.joining(), Some(Page::SignIn { .. })));
    assert_eq!(world.screens.home.rows, []);
    assert!(world.screens.cleared > 0, "Kotlin has things of it, too");
    let notes = world.notes.lock().expect("nobody panics with it");
    let seals = notes.iter().find_map(|note| match note {
        phone_core::Note::AccountUnreadable(seals) => Some(*seals),
        _ => None,
    });
    // The phone's own keys and the one for alerts can still be opened, so it isn't the storage.
    assert_eq!(seals.map(|its| (its.whole, its.broken)), Some((2, 1)));
}

/// Somebody at the computer or on another device has changed who is paired.
#[test]
fn a_membership_from_the_list_changes_the_page_of_an_empty_phone() {
    let mut world = World::with_an_empty_phone(1);
    world.joins();
    world.join(member_of([0]));
    world.run(MINUTE);
    assert_eq!(world.joining(), None);
    world.check_pages();
    world.join(member_of([]));
    world.run(SECOND);
    assert_eq!(
        world.joining(),
        Some(&Page::NoComputer { after_all: false })
    );
}

#[test]
fn what_kotlin_is_given_names_no_word_of_the_pairing() {
    let mut world = World::with_an_empty_phone(1);
    world.joins();
    words_are_there(&mut world);
    let page = world.screens.app.clone().expect("a page");
    let batch = Given::Batch(phone_core::Batch {
        view: phone_core::View::App,
        revision: 1,
        content: phone_core::Content::App(Box::new(page)),
    });
    let text = format!("{batch:?}");
    for word in crate::entrance::four_words() {
        assert!(!text.contains(&word), "{text}");
    }
}
