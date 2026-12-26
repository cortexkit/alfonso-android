//! The deletion of the account, with the pretend service: its notices and receipts, how it stands, and stopping it.

use phone_core::phone_deletion::{
    Action as Asks, Apple, Asking, Event as Told, Line as Word, Page, Step,
};
use phone_core::{AccountEnd, Order, Report};
use phone_devices::{
    Action, Cancelled, CardId, Deletion, DeletionStands, Event, Hold, Kind, Line as Says,
};
use phone_join::{
    AccountWays, Address, AndroidAnswer, Ask, Now, RandomBytes, Secret, SignInWith, Way,
};
use phone_net::fakes::{ACCOUNT, FakeService, Instead, MAILED, ServiceSeen};

use crate::approver::*;
use crate::devices::with_an_old_token;
use crate::scene::*;

const READ: &str = "device/deletion";
const CANCEL: &str = "device/deletion/cancel";

fn id(number: &str) -> CardId {
    CardId {
        kind: Kind::Deletion,
        id: number.to_owned(),
    }
}

fn asked(scene: &Scene, route: &str) -> usize {
    let log = scene.service.log();
    let is_it = |line: &&ServiceSeen| matches!(line, ServiceSeen::Asked(its) if its == route);
    log.iter().filter(is_it).count()
}

fn receipt(scene: &Scene, notice: &str, version: u64) {
    let its = ServiceSeen::Receipt(notice.to_owned(), version);
    scene.service_sees(|log| log.contains(&its));
}

impl Approver {
    fn deletion(&self) -> Option<Deletion> {
        self.devices.deletion()
    }

    /// Goes on until it stands like this.
    fn until_it(&mut self, scene: &mut Scene, stands: DeletionStands) {
        self.until(scene, |its| {
            its.deletion().is_some_and(|its| its.stands == stands)
        });
    }

    fn cancels(&mut self, scene: &mut Scene) {
        let its = self.deletion().expect("one waits").id;
        self.does(scene, Event::CancelDeletion(its));
    }
}

#[test]
fn it_is_asked_for_elsewhere_and_cancelled_here() {
    let mut scene = Scene::real();
    let mut approver = Approver::connected(&mut scene);
    let (deletion, notice) = scene.service.somebody_deletes();
    // The notice has no time to show. The reading that follows has one.
    approver.until(&mut scene, |its| {
        its.deletion().is_some_and(|its| its.starts.is_some())
    });
    receipt(&scene, &notice, 1);
    let its = approver.deletion().unwrap();
    assert_eq!(its.id, id(&deletion));
    assert_eq!(its.starts.unwrap().hold, Some(Hold::NotAllDevicesKnow));
    let marks = scene.phone.store.seen_notices().unwrap();
    assert_eq!(
        (marks.len(), marks[0].kind.as_str()),
        (1, "account_deletion")
    );
    // The hold is over. Nobody says so, and the next reading has it.
    scene.service.lets_the_deletion_go();
    approver.does(&mut scene, Event::LookAgain);
    approver.until(&mut scene, |its| {
        its.deletion()
            .is_some_and(|its| its.starts.unwrap().hold.is_none())
    });
    let later = approver.deletion().unwrap().starts.unwrap().at;
    assert!(later > its.starts.unwrap().at);

    approver.cancels(&mut scene);
    approver.until_it(
        &mut scene,
        DeletionStands::Cancelled(Cancelled::ByThisPhone),
    );
    let view = scene.service.deletion().unwrap();
    assert_eq!(view.cancel_reason.as_deref(), Some("requested"));
    // Its own notice comes, too, gets its receipt, and changes nothing.
    approver.until(&mut scene, |its| its.words.len() == 2);
    receipt(&scene, &approver.words[1].notice_id.clone(), 3);
    assert_eq!(
        approver.deletion().unwrap().stands,
        DeletionStands::Cancelled(Cancelled::ByThisPhone)
    );
    assert_eq!(asked(&scene, CANCEL), 1);
}

#[test]
fn another_device_cancels_it_while_the_page_is_open() {
    let mut scene = Scene::real();
    let mut approver = Approver::connected(&mut scene);
    scene.service.somebody_deletes();
    approver.until(&mut scene, |its| its.deletion().is_some());
    let notice = scene.service.somebody_cancels();
    approver.until_it(&mut scene, DeletionStands::Cancelled(Cancelled::Elsewhere));
    approver.until(&mut scene, |its| {
        its.words.iter().any(|it| it.notice_id == notice)
    });
    receipt(&scene, &notice, 2);
}

/// A notice without a receipt comes again with the next connection. The phone knows it already.
#[test]
fn a_notice_that_comes_twice_is_no_news() {
    let mut scene = Scene::real();
    let mut approver = Approver::connected(&mut scene);
    scene.service.loses_receipts(true);
    let (_, notice) = scene.service.somebody_deletes();
    approver.until(&mut scene, |its| its.deletion().is_some());
    let lost = ServiceSeen::ReceiptLost(notice.clone(), 1);
    scene.service_sees(|log| log.contains(&lost));
    scene.service.loses_receipts(false);
    scene.service.breaks();
    approver.until(&mut scene, |its| its.words.len() == 2);
    receipt(&scene, &notice, 1);
    assert_eq!(approver.words[0], approver.words[1]);
    assert_eq!(approver.deletion().unwrap().stands, DeletionStands::Waits);
}

#[test]
fn a_lost_answer_is_looked_at_and_never_sent_again() {
    // It had arrived.
    let mut scene = Scene::real();
    let mut approver = Approver::connected(&mut scene);
    scene.service.somebody_deletes();
    approver.until(&mut scene, |its| its.deletion().is_some());
    scene.service.instead(CANCEL, Instead::IsLost);
    approver.cancels(&mut scene);
    approver.until_it(
        &mut scene,
        DeletionStands::Cancelled(Cancelled::ByThisPhone),
    );
    assert_eq!(asked(&scene, CANCEL), 1);
    // It hadn't.
    scene.service.somebody_deletes();
    approver.until_it(&mut scene, DeletionStands::Waits);
    scene.service.instead(CANCEL, Instead::NeverArrives);
    approver.cancels(&mut scene);
    approver.until(&mut scene, |its| {
        its.deletion()
            .is_some_and(|its| its.line == Some(Says::NotArrived))
    });
    assert_eq!(asked(&scene, CANCEL), 1);
    assert_eq!(approver.deletion().unwrap().stands, DeletionStands::Waits);
}

/// Two devices at once: this one is told that there's nothing to cancel.
#[test]
fn the_second_of_two_hears_that_it_was_cancelled_already() {
    let mut scene = Scene::real();
    // Without the connection, so that no notice is faster.
    let mut approver = Approver::new(&mut scene);
    scene.service.somebody_deletes();
    approver.does(&mut scene, Event::LookAgain);
    approver.until(&mut scene, |its| its.deletion().is_some());
    scene.service.somebody_cancels();
    approver.cancels(&mut scene);
    approver.until_it(&mut scene, DeletionStands::Cancelled(Cancelled::Already));
}

#[test]
fn a_token_that_has_run_out_is_renewed_on_the_way() {
    let mut scene = Scene::real();
    with_an_old_token(&scene);
    scene.service.somebody_deletes();
    // Without the connection, which would have it renewed by itself.
    let mut approver = Approver::ready(&mut scene);
    approver.until(&mut scene, |its| its.deletion().is_some());
    scene.service.old_tokens_run_out();
    approver.cancels(&mut scene);
    approver.until_it(
        &mut scene,
        DeletionStands::Cancelled(Cancelled::ByThisPhone),
    );
    assert_eq!(
        approver.ordered(|action| matches!(action, Action::CancelDeletion(_))),
        2
    );
}

/// The lists are there, and only the deletion couldn't be asked for. Nobody may say then that nothing waits.
#[test]
fn half_an_answer_isnt_that_nothing_waits() {
    let mut scene = Scene::real();
    let mut approver = Approver::ready(&mut scene);
    approver.until(&mut scene, |its| its.devices.section().nothing_waits);
    scene
        .service
        .instead(READ, Instead::refuses(500, "internal"));
    approver.does(&mut scene, Event::LookAgain);
    approver.until(&mut scene, |its| {
        its.devices.section().check == phone_devices::Check::Failed
    });
    assert!(!approver.devices.section().nothing_waits);
}

/// Erasing has begun while the app was closed. Without any connection, the answer to the first question says it.
#[test]
fn the_end_of_the_account_is_heard_from_an_answer() {
    let mut scene = Scene::real();
    scene.service.deletes_the_account();
    let mut approver = Approver::new(&mut scene);
    approver.until(&mut scene, |its| !its.ends.is_empty());
    assert_eq!(
        approver.ends,
        [phone_devices::TerminalReason::AccountDeleted]
    );
    scene.order(Order::Account(true));
    let gone = Report::AccountEnded(AccountEnd::AccountDeleted);
    approver.until(&mut scene, |its| its.others.contains(&gone));
}

// Asking for it here

const ASK: &str = "account/deletion";

/// The rules for asking, as the work loop has them, and the person.
struct Person {
    asking: Asking,
    now: Now,
    /// What the rules have said about a deletion that waits, and about the end of the account.
    pending: usize,
    is_over: bool,
}

impl Person {
    fn new() -> Self {
        let now = Now {
            steady: 0,
            real: 1_798_020_000_000,
        };
        let (asking, _) = Asking::new(ACCOUNT.to_owned(), None, now);
        Self {
            asking,
            now,
            pending: 0,
            is_over: false,
        }
    }

    fn does(&mut self, scene: &mut Scene, event: Told) {
        for action in self.asking.handle(event, self.now) {
            match action {
                Asks::Send(_) | Asks::Request(..) | Asks::Look(..) => {
                    scene.order(Order::Deleting(action));
                }
                Asks::Ask(number, ask) => {
                    let event = match ask {
                        Ask::OpenBrowser { url } => {
                            let address = scene.service.returns_from(url.expose());
                            Told::Returned(Secret::new(address))
                        }
                        Ask::Google { nonce } => {
                            let token = FakeService::google_token(nonce.expose());
                            Told::Android(number, AndroidAnswer::Google(Secret::new(token)))
                        }
                        Ask::Passkey { .. } => {
                            let answer = Secret::new(r#"{"id":"x"}"#);
                            Told::Android(number, AndroidAnswer::Passkey(answer))
                        }
                    };
                    self.does(scene, event);
                }
                Asks::Keep(_) | Asks::Forget => {}
                Asks::Pending(_) => self.pending += 1,
                Asks::NoLongerPending(..) => {}
                Asks::AccountEnded => self.is_over = true,
            }
        }
    }

    fn page(&self) -> Page {
        self.asking.page().expect("it's open")
    }

    /// Goes on until the page is like this. A second passes with each report, so that a repeat isn't waited for.
    fn until(&mut self, scene: &mut Scene, is_so: impl Fn(&Self) -> bool) {
        while !is_so(self) {
            if self
                .asking
                .wake_at()
                .is_some_and(|at| at <= self.now.steady + 2_000)
            {
                self.now.steady += 2_000;
                self.does(scene, Told::Tick);
                continue;
            }
            match scene.next() {
                Report::Deleting(event) => self.does(scene, event),
                other => panic!("{other:?}"),
            }
        }
    }

    fn is_at_the_button(&self) -> bool {
        (self.asking.page()).is_some_and(|page| matches!(page.step, Step::Hold { .. }))
    }

    /// Signs in to ask for it, until the button is there.
    fn signs_in(&mut self, scene: &mut Scene, with: SignInWith) {
        let is_mail = matches!(with, SignInWith::Email(_));
        self.does(scene, Told::SignIn(with));
        if is_mail {
            self.until(scene, |its| {
                format!("{:?}", its.page()).contains("EmailCode")
            });
            self.does(scene, Told::EnterCode(Secret::new(MAILED)));
        }
        self.until(scene, Self::is_at_the_button);
    }

    fn opens(&mut self, scene: &mut Scene) {
        self.does(scene, Told::Open);
        self.does(scene, Told::Continue);
    }

    fn holds(&mut self, scene: &mut Scene) {
        let Step::Hold { hold, .. } = self.page().step else {
            panic!("{:?}", self.page());
        };
        self.does(scene, Told::Held(hold));
    }
}

fn mail() -> SignInWith {
    SignInWith::Email(Address::new("somebody@example.test"))
}

fn is_asked(person: &Person) -> bool {
    (person.asking.page()).is_some_and(|page| matches!(page.step, Step::Asked { .. }))
}

/// Each way to sign in leads to the button, and the hold to a deletion that says how.
#[test]
fn it_is_asked_for_by_each_way() {
    let random = || RandomBytes::new([7; 32]);
    for (with, way) in [
        (mail(), "email"),
        (SignInWith::Passkey, "passkey"),
        (SignInWith::GitHub(random()), "github"),
        (SignInWith::Google, "google"),
        (SignInWith::Apple(random()), "apple"),
    ] {
        let mut scene = Scene::real();
        let token = scene.phone.store.own_account().unwrap();
        let mut person = Person::new();
        person.opens(&mut scene);
        person.signs_in(&mut scene, with);
        assert!(scene.service.deletions_asked().is_empty(), "{way}");
        person.holds(&mut scene);
        person.until(&mut scene, is_asked);
        assert_eq!(person.pending, 1);
        let view = scene.service.deletion().unwrap();
        assert_eq!(view.requested_method, way);
        assert_eq!(scene.service.deletions_asked().len(), 1);
        // The phone's own sign-in is as it was.
        assert_eq!(scene.phone.store.own_account().unwrap(), token);
        assert!(scene.service.enrollments().is_empty());
        // Nothing of the token and the proof is in the record.
        let record = format!("{:?}", scene.record());
        assert!(
            !record.contains("proof-") && !record.contains("head."),
            "{record}"
        );
    }
}

#[test]
fn an_answer_that_is_lost_is_asked_for_with_the_same_proof() {
    let mut scene = Scene::real();
    let mut person = Person::new();
    person.opens(&mut scene);
    person.signs_in(&mut scene, mail());
    scene.service.instead(ASK, Instead::IsLost);
    person.holds(&mut scene);
    person.until(&mut scene, is_asked);
    let asked = scene.service.deletions_asked();
    assert_eq!(asked.len(), 2);
    assert_eq!(asked[0], asked[1]);
    assert_eq!(
        scene.service.deletion().unwrap().state_version,
        "1",
        "it's one deletion"
    );
}

#[test]
fn after_two_lost_answers_it_is_looked_at() {
    let mut scene = Scene::real();
    let mut person = Person::new();
    person.opens(&mut scene);
    person.signs_in(&mut scene, mail());
    scene.service.instead(ASK, Instead::IsLost);
    scene.service.instead(ASK, Instead::IsLost);
    person.holds(&mut scene);
    person.until(&mut scene, is_asked);
    assert_eq!(scene.service.deletions_asked().len(), 2);
    assert_eq!(asked(&scene, ASK), 3, "the third is the look");
}

/// The way isn't open to this account, and the limit of a day has its own time.
#[test]
fn a_refusal_has_its_word() {
    let mut scene = Scene::real();
    scene.service.takes_deletions(false);
    let mut person = Person::new();
    person.opens(&mut scene);
    person.signs_in(&mut scene, mail());
    person.holds(&mut scene);
    person.until(&mut scene, |its| its.page().line.is_some());
    assert_eq!(person.page().line, Some(Word::NotAvailable));
    person.does(&mut scene, Told::Continue);
    person.signs_in(&mut scene, mail());
    let headers = vec![("Retry-After".to_owned(), "75355".to_owned())];
    let limit = Instead::Says(429, headers, r#"{"error":"rate_limited"}"#.to_owned());
    scene.service.instead(ASK, limit);
    person.holds(&mut scene);
    person.until(&mut scene, |its| its.page().line.is_some());
    let again_at = person.now.real + 75_355_000;
    let line = Word::TooManyRequests { again_at };
    assert_eq!(person.page().line, Some(line));
    assert_eq!(scene.service.deletion(), None);
}

#[test]
fn another_account_is_never_asked_about() {
    let mut scene = Scene::real();
    scene.service.signs_in_to("01JFAKE0THER00000000000000");
    let mut person = Person::new();
    person.opens(&mut scene);
    person.does(&mut scene, Told::SignIn(SignInWith::Google));
    person.until(&mut scene, |its| its.page().line.is_some());
    assert_eq!(person.page().line, Some(Word::OtherAccount));
    assert_eq!(asked(&scene, ASK), 0);
}

/// The person has taken a way that no account has. Without this answer, a new account would be deleted, and the real one would stay.
#[test]
fn an_address_that_has_an_account_deletes_nothing() {
    let random = || RandomBytes::new([7; 32]);
    for with in [
        mail(),
        SignInWith::GitHub(random()),
        SignInWith::Google,
        SignInWith::Apple(random()),
    ] {
        let mut scene = Scene::real();
        scene.service.address_has_account(&["github", "email"]);
        let mut person = Person::new();
        person.opens(&mut scene);
        let is_mail = matches!(with, SignInWith::Email(_));
        person.does(&mut scene, Told::SignIn(with));
        if is_mail {
            person.until(&mut scene, |its| {
                format!("{:?}", its.page()).contains("EmailCode")
            });
            person.does(&mut scene, Told::EnterCode(Secret::new(MAILED)));
        }
        person.until(&mut scene, |its| its.page().line.is_some());
        let ways = AccountWays(vec![Way::GitHub, Way::Email]);
        assert_eq!(person.page().line, Some(Word::AddressHasAccount(ways)));
        assert_eq!(scene.service.second_accounts(), [false]);
        // Nothing was asked for, and nothing is deleted.
        assert_eq!(asked(&scene, ASK), 0);
        assert_eq!((scene.service.deletion(), person.pending), (None, 0));
    }
    // A passkey opens no account, so it leads on.
    let mut scene = Scene::real();
    scene.service.address_has_account(&["passkey"]);
    let mut person = Person::new();
    person.opens(&mut scene);
    person.signs_in(&mut scene, SignInWith::Passkey);
}

#[test]
fn apple_hears_of_it_after_a_second_sign_in_and_a_second_hold() {
    let mut scene = Scene::real();
    scene.service.has_apple();
    let mut person = Person::new();
    person.opens(&mut scene);
    person.signs_in(&mut scene, mail());
    person.holds(&mut scene);
    person.until(&mut scene, is_asked);
    let apple = |apple| Step::Asked { apple };
    assert_eq!(person.page().step, apple(Apple::Offered));
    person.does(&mut scene, Told::Pending(true));
    let with = SignInWith::Apple(RandomBytes::new([7; 32]));
    person.signs_in(&mut scene, with);
    assert_eq!(scene.service.deletions_asked().len(), 1);
    person.holds(&mut scene);
    person.until(&mut scene, is_asked);
    assert_eq!(person.page().step, apple(Apple::Ready));
    let view = scene.service.deletion().unwrap();
    assert_eq!(
        (view.state_version.as_str(), view.requested_method.as_str()),
        ("1", "email")
    );
}

#[test]
fn the_apple_step_cannot_start_a_new_deletion_after_another_device_cancels() {
    for replacement in [false, true] {
        let mut scene = Scene::real();
        scene.service.has_apple();
        let mut person = Person::new();
        person.opens(&mut scene);
        person.signs_in(&mut scene, mail());
        person.holds(&mut scene);
        person.until(&mut scene, is_asked);
        person.does(&mut scene, Told::Pending(true));
        let first = scene.service.deletion().unwrap().deletion_id;
        person.signs_in(&mut scene, SignInWith::Apple(RandomBytes::new([7; 32])));
        scene.service.somebody_cancels();
        let expected = if replacement {
            scene.service.somebody_deletes().0
        } else {
            first.clone()
        };
        person.holds(&mut scene);
        person.until(&mut scene, |its| {
            its.asking
                .page()
                .is_some_and(|page| matches!(page.step, Step::Asked { .. } | Step::Finished))
        });
        let page = person.page();
        if replacement {
            assert_ne!(expected, first);
            assert_eq!(
                page.step,
                Step::Asked {
                    apple: Apple::Offered
                }
            );
        } else {
            assert_eq!(
                (page.step, page.line),
                (Step::Finished, Some(Word::CancelledMeanwhile))
            );
            assert!(scene.service.deletion().unwrap().cancel_reason.is_some());
        }
        assert_eq!(scene.service.deletion().unwrap().deletion_id, expected);
        assert_eq!(scene.service.deletions_asked().len(), 2);
        assert_eq!(asked(&scene, ASK), 3, "two POSTs and one GET");
    }
}

#[test]
fn a_deletion_that_begins_at_once_is_the_end() {
    let mut scene = Scene::real();
    scene.service.deletes_at_once();
    let mut person = Person::new();
    person.opens(&mut scene);
    person.signs_in(&mut scene, mail());
    person.holds(&mut scene);
    person.until(&mut scene, |its| its.is_over);
    assert_eq!(person.asking.page(), None);
}
