//! Two accounts that are being linked: a card that can only be stopped, and that happens when nobody does anything.

use cortexkit_fed_client::approvals::{Answer, ApprovalError, CardNow, Outcome};
use phone_devices::{
    About, Action, Button, Ended, Event, How, Line, Private, PromptFor, Row, State, Then, Who, Yes,
};
use serde_json::json;

use crate::support::{
    HOUR, Phone, SECOND, START, answer_in, card, decided, ended, joins, link_id, linked, listed,
    prompt_in, refused, removal, with,
};

/// The page of a link that was to be stopped, with a signature on its way.
fn sent() -> (Phone, phone_devices::CallId) {
    let mut phone = Phone::with_card(&linked(6));
    phone.opens(link_id(6));
    let call = phone.says_no();
    phone.signs(call);
    (phone, call)
}

#[test]
fn its_page_says_when_it_happens_and_offers_only_to_stop_it() {
    let mut phone = Phone::ready(&[joins(1, 1), removal(2, 2), linked(6)]);
    let section = phone.devices.section();
    let abouts: Vec<_> = (section.rows.iter())
        .map(|row| match row {
            Row::Card(row) => row.about,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(abouts, [About::IsRemoved, About::Links, About::Joins]);
    assert_eq!(section.count, 3);

    let page = phone.opens(link_id(6));
    assert_eq!((page.about, page.who), (About::Links, Who::Account));
    assert_eq!((page.name, page.code, page.system), (None, None, None));
    assert_eq!((page.no, page.yes), (true, Yes::Never));
    let silence = page
        .silence
        .expect("it says what happens without an answer");
    assert_eq!((silence.then, silence.at), (Then::Links, START + 24 * HOUR));
    assert!(!silence.is_due && !silence.is_earliest);

    // There's no way to a yes, whatever is tapped or typed.
    assert_eq!(phone.taps(Button::Yes), []);
    phone.types("0000-0000-0000");
    assert_eq!(phone.confirms(), []);
    assert_eq!(phone.state(), State::Waiting);
}

#[test]
fn stopped_from_here() {
    let row = linked(6);
    let mut phone = Phone::with_card(&row);
    phone.opens(link_id(6));
    let (call, answer) = answer_in(&phone.taps(Button::No)).expect("the answer goes out");
    assert_eq!(answer, Answer::Cancel);
    let actions = phone.does(Event::AskedToSign(call));
    assert_eq!(prompt_in(&actions), Some(PromptFor::StopLink));
    phone.does(Event::Signed(call, Private(Ok(vec![7]))));
    // Nothing says "stopped" before the account has.
    assert!(matches!(phone.state(), State::Answering { .. }));
    phone.ends(call, Ok(decided(&card(row), "cancelled")));
    let stopped = Ended::ByThisPhone(How::LinkStopped);
    assert_eq!(ended(&phone.page()), stopped);
    assert_eq!(phone.devices.section().count, 0);
}

/// The account refuses to stop a link with one word, whether somebody has stopped it or it has happened. So the refusal says
/// neither, and only the state of the link does.
#[test]
fn what_the_account_says_of_one_that_doesnt_wait_any_more() {
    for (state, how) in [
        (Some("cancelled"), Some(How::LinkStopped)),
        (Some("closing"), Some(How::Linked)),
        (Some("merged"), Some(How::Linked)),
        (Some("a new word"), None),
        (None, None),
    ] {
        let now = || CardNow::NotWaiting {
            state: state.map(str::to_owned),
        };
        let (mut phone, call) = sent();
        phone.ends(call, Ok(Outcome::Changed { now: now() }));
        assert_eq!(ended(&phone.page()), Ended::Before(how), "{state:?}");

        // Nobody knows whose answer it was.
        let (mut phone, call) = sent();
        let cause = refused("merge_already_committed");
        phone.ends(call, Ok(Outcome::Unconfirmed { now: now(), cause }));
        assert_eq!(ended(&phone.page()), Ended::Over(how), "{state:?}");
    }
    let (mut phone, call) = sent();
    phone.ends(call, Err(refused("merge_already_committed")));
    let page = phone.page();
    assert_eq!(
        (page.state, page.line),
        (State::Waiting, Some(Line::RequestGone))
    );
    let doubt = Outcome::Unconfirmed {
        now: CardNow::Unknown(ApprovalError::Transport),
        cause: refused("merge_already_committed"),
    };
    let (mut phone, call) = sent();
    phone.ends(call, Ok(doubt));
    assert!(matches!(phone.state(), State::Unsure(_)));
}

#[test]
fn without_an_answer_it_happens_at_its_time() {
    let mut phone = Phone::with_card(&linked(6));
    phone.opens(link_id(6));
    // Opening it took a second.
    phone.passes(24 * HOUR - 2 * SECOND);
    let is_due = |phone: &Phone| phone.page().silence.expect("it still waits").is_due;
    assert!(!is_due(&phone));
    phone.passes(SECOND);
    assert!(is_due(&phone));
    // A second later the lists are read, and the account doesn't have it any more.
    let actions = phone.passes(SECOND);
    assert!(
        actions
            .iter()
            .any(|action| matches!(action, Action::Read(_)))
    );
    phone.reads(Ok(listed(&[])));
    assert_eq!(ended(&phone.page()), Ended::Over(None));
}

#[test]
fn one_that_the_account_holds_happens_at_the_earliest_then() {
    let row = with(linked(6), |row| {
        row["automatic_hold"] = json!("coverage_incomplete");
    });
    let mut phone = Phone::with_card(&linked(6));
    let before = phone.opens(link_id(6));
    phone.reads(Ok(listed(&[row])));
    let page = phone.page();
    assert!(page.silence.expect("it waits").is_earliest);
    assert_eq!(page.version, before.version, "it's the same request");
}
