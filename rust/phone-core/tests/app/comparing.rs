//! The phone's name, the computers of its account, comparing a code, and the offer of several computers, as far as the work loop has a
//! part in them. The rules themselves are tested in `phone-join`.

use phone_core::phone_join::{
    Action, ConfirmPhase, ConfirmProgress, ConfirmResult, Event, Looked, Offer, OfferId,
    OfferState, OfferStep, Page, PairingId, Proof, Unfinished,
};
use phone_core::{
    AccountComputer, AccountComputers, AppFacts, ComputerKey, OnJoining, Order, Report, Signal,
};

use crate::support::{MINUTE, SECOND};
use crate::truth::key_of;
use crate::world::{World, member_of, paired};

const CODE: &str = "012 345";

fn key(at: usize) -> ComputerKey {
    key_of(at).into()
}

impl World {
    fn app_facts(&self) -> &AppFacts {
        self.screens.app.as_ref().expect("a page")
    }

    fn hears(&mut self, event: Event) {
        self.driver_says(Report::Joining(event));
    }

    fn driver_says(&mut self, report: Report) {
        self.net.report(report);
        self.settle();
    }

    fn last_action(&self) -> &Action {
        let orders = self.entrance.orders.iter().rev();
        let mut actions = orders.filter_map(|order| match order {
            Order::Joining(Action::ListenForOffers(_)) => None,
            Order::Joining(action) => Some(action),
            _ => None,
        });
        actions.next().expect("there was one")
    }

    /// The names that the driver was told.
    fn names(&self) -> Vec<&str> {
        let orders = self.entrance.orders.iter();
        let names = orders.filter_map(|order| match order {
            Order::Named(name) => Some(name.as_str()),
            _ => None,
        });
        names.collect()
    }

    fn phone_name(&self) -> &str {
        match self.joining() {
            Some(Page::SignIn { phone_name, .. }) => phone_name,
            other => panic!("it isn't the page for signing in: {other:?}"),
        }
    }

    fn compares(&mut self, at: usize) -> PairingId {
        self.does(OnJoining::Confirm(key(at)));
        let Action::Confirm { pairing, computer } = self.last_action().clone() else {
            panic!("it doesn't begin: {:?}", self.last_action());
        };
        assert_eq!(computer, key(at));
        self.hears(Event::Confirming(
            pairing,
            ConfirmProgress::Compare {
                code: CODE.to_owned(),
                confirmer: "studio".to_owned(),
            },
        ));
        pairing
    }

    fn says_the_codes_match(&mut self) {
        self.does(OnJoining::Compared {
            code: CODE.to_owned(),
            same: true,
        });
    }
}

fn listed(at: usize, name: &str, is_online: bool) -> AccountComputer {
    AccountComputer {
        key: key(at),
        name: name.to_owned(),
        fingerprint: format!("{at:032x}"),
        is_online,
    }
}

#[test]
fn the_name_on_the_page_is_the_one_that_goes_out() {
    let mut world = World::with_an_empty_phone(1);
    assert_eq!(world.phone_name(), "A phone");
    assert_eq!(world.app_facts().own_name, None);
    assert_eq!(world.names(), ["A phone"]);
    world.does(OnJoining::Rename(" Mila|1 ".to_owned()));
    assert_eq!(world.phone_name(), "Mila/1");
    world.joins();
    let orders = &world.entrance.orders;
    let named = |order: &Order| *order == Order::Named("Mila/1".to_owned());
    let joins = |order: &Order| matches!(order, Order::Joining(Action::Join { .. }));
    let named = orders.iter().position(named).expect("it was told");
    assert!(named < orders.iter().position(joins).expect("it has joined"));
    assert_eq!(world.app_facts().own_name.as_deref(), Some("Mila/1"));

    // The next core still has it.
    world.entrance.orders.clear();
    world.end_core();
    world.open();
    world.run(SECOND);
    assert_eq!(world.names(), ["Mila/1"]);
    assert_eq!(world.app_facts().own_name.as_deref(), Some("Mila/1"));

    world.driver_says(Report::OwnName("Mila's phone".to_owned()));
    assert_eq!(world.app_facts().own_name.as_deref(), Some("Mila's phone"));
    world.end_core();
    world.open();
    world.run(SECOND);
    assert_eq!(world.app_facts().own_name.as_deref(), Some("Mila's phone"));
    assert_eq!(world.names().last(), Some(&"Mila/1"));
}

#[test]
fn the_name_goes_with_the_account() {
    let mut world = World::with_an_empty_phone(1);
    world.does(OnJoining::Rename("Mila".to_owned()));
    world.joins();
    world.driver_says(Report::AccountEnded(phone_core::AccountEnd::DeviceRemoved));
    world.run(MINUTE);
    assert_eq!(world.phone_name(), "A phone");
    assert_eq!(world.names().last(), Some(&"A phone"));
    assert_eq!(world.app_facts().own_name, None);
}

#[test]
fn the_computers_of_the_account_stand_on_the_page() {
    let mut world = World::with_an_empty_phone(3);
    world.joins();
    assert_eq!(world.app_facts().account_computers, None);
    world.driver_says(Report::AccountComputers(Vec::new()));
    let nobody = AccountComputers {
        rows: Vec::new(),
        can_confirm: false,
    };
    assert_eq!(world.app_facts().account_computers, Some(nobody));

    // One alone has nobody who could confirm it.
    world.driver_says(Report::AccountComputers(vec![listed(0, "Mila's pc", true)]));
    let all = world.app_facts().account_computers.clone().expect("a list");
    assert!(!all.can_confirm);
    assert!(all.rows[0].is_online);
    let command = all.rows[0].command.clone().expect("the phone has its keys");
    let library = world.net.library().expect("there is a driver");
    let phone = library.own_fingerprint().expect("it can be read");
    let phone = phone.expect("it has keys");
    let computer = "0".repeat(32);
    assert_eq!(
        command,
        format!("ck callosum remote-pair add {computer} {phone}")
    );

    // Two with one name are told apart as everywhere else.
    let two = vec![listed(0, "home", true), listed(1, "home", false)];
    world.driver_says(Report::AccountComputers(two));
    let all = world.app_facts().account_computers.clone().expect("a list");
    assert!(all.can_confirm);
    assert!(all.rows.iter().all(|row| row.name.mark.is_some()));
    assert_ne!(all.rows[0].name, all.rows[1].name);

    // A paired one leaves the list at once, still counts, and still has its name.
    let mut members = member_of([]);
    members.computers.push(paired(0));
    members.computers[0].name = "home".into();
    world.join(members);
    world.run(SECOND);
    let all = world.app_facts().account_computers.clone().expect("a list");
    let keys: Vec<_> = all.rows.iter().map(|row| &row.key).collect();
    assert_eq!(keys, [&key(1)]);
    assert!(all.can_confirm);
    assert!(all.rows[0].name.mark.is_some());
}

/// The person runs that line on their computer, and a name is only the word of the account's service. In fish, the second one would end
/// single quotes that were made for bash, and the rest of it would run.
#[test]
fn no_name_stands_in_the_command() {
    let mut world = World::with_an_empty_phone(3);
    world.joins();
    let mut command = |name: &str| {
        world.driver_says(Report::AccountComputers(vec![listed(0, name, true)]));
        let all = world.app_facts().account_computers.clone().expect("a list");
        all.rows[0].command.clone().expect("the phone has its keys")
    };
    let plain = command("home-pc");
    assert_eq!(command(r"x\'; echo ran #"), plain);
    let is_plain = |sign: char| sign.is_ascii_alphanumeric() || " -".contains(sign);
    assert!(plain.chars().all(is_plain), "{plain}");
}

#[test]
fn a_computer_that_isnt_in_the_list_is_never_compared_with() {
    let mut world = World::with_an_empty_phone(1);
    world.joins();
    let orders = world.entrance.orders.len();
    world.does(OnJoining::Confirm(key(0)));
    assert_eq!(world.entrance.orders.len(), orders);
}

#[test]
fn comparing_a_code_leads_to_the_page_after_any_pairing() {
    let mut world = World::with_an_empty_phone(1);
    world.joins();
    world.driver_says(Report::AccountComputers(vec![listed(0, "home-pc", true)]));
    let pairing = world.compares(0);
    // A screen that sleeps for a while changes nothing.
    let page = world.joining().cloned();
    world.signal(Signal::Back);
    world.run(MINUTE);
    world.signal(Signal::Front(Vec::new()));
    world.settle();
    assert_eq!(world.joining().cloned(), page);
    world.says_the_codes_match();
    assert_eq!(*world.last_action(), Action::AnswerPairing(pairing, true));
    let Some(Page::Confirming { phase, .. }) = world.joining() else {
        panic!("{:?}", world.joining());
    };
    assert!(matches!(phase, ConfirmPhase::Waiting { .. }));

    world.join(member_of([0]));
    world.hears(Event::ConfirmingEnded(pairing, ConfirmResult::Paired));
    world.run(MINUTE);
    // The first session with the computer has said what it makes of the phone.
    let Some(Page::Paired { proof, .. }) = world.joining() else {
        panic!("{:?}", world.joining());
    };
    assert_ne!(*proof, Proof::NotKnownYet);
}

#[test]
fn what_isnt_finished_stands_on_a_card_and_can_be_checked() {
    let mut world = World::with_an_empty_phone(1);
    world.joins();
    let one = Unfinished {
        computer: key(0),
        name: "home-pc".to_owned(),
    };
    world.hears(Event::Unfinished(vec![one.clone()]));
    assert_eq!(world.app_facts().unfinished, [one]);
    world.does(OnJoining::LookAgain(key(0)));
    let Action::LookAgain(pairing, _) = *world.last_action() else {
        panic!("{:?}", world.last_action());
    };
    world.driver_says(Report::PairingWith(pairing, key(0)));
    world.join(member_of([0]));
    world.hears(Event::Unfinished(Vec::new()));
    world.hears(Event::LookedAgain(pairing, Looked::Paired));
    world.run(MINUTE);
    assert!(matches!(world.joining(), Some(Page::Paired { .. })));
    assert_eq!(world.app_facts().unfinished, []);
}

#[test]
fn an_offer_is_a_sheet_and_its_yes_goes_to_the_driver() {
    let mut world = World::with_an_empty_phone(1);
    world.joins();
    world.pairs(0);
    let listens = Order::Joining(Action::ListenForOffers(true));
    assert!(world.entrance.orders.contains(&listens));
    let offer = Offer {
        from: "studio".to_owned(),
        computers: vec![(key(1), "home-pc".to_owned())],
        left_out: Vec::new(),
    };
    world.hears(Event::Offered(OfferId(1), offer));
    let sheet = world.app_facts().offer.clone().expect("a sheet");
    assert_eq!(sheet.step, OfferStep::Asks);
    assert_eq!(world.joining(), None);
    world.does(OnJoining::AcceptOffer {
        offer: sheet.id,
        computers: vec![key(1)],
    });
    let answer = Action::AnswerOffer(OfferId(1), vec![key(1)]);
    assert_eq!(*world.last_action(), answer);

    // The connections stay for three minutes in the back, and no longer.
    world.signal(Signal::Back);
    world.run(2 * MINUTE);
    assert_eq!(*world.last_action(), answer);
    world.run(2 * MINUTE);
    assert_eq!(*world.last_action(), Action::DropOffer(OfferId(1)));
    let last = vec![(key(1), OfferState::NoAnswer)];
    world.hears(Event::OfferEnded(OfferId(1), last));
    world.signal(Signal::Front(Vec::new()));
    world.settle();
    let sheet = world.app_facts().offer.clone().expect("a sheet");
    assert_eq!(sheet.step, OfferStep::Over { paired: 0 });
    assert_eq!(sheet.computers[0].state, OfferState::NoAnswer);
}
