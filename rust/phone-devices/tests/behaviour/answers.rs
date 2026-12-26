//! Answering: every line of the table of outcomes, the prompt, and what outlives a page.

use cortexkit_fed_client::approvals::{Answer, ApprovalError, CardNow, Outcome, SignerError};
use cortexkit_fed_client::renewal::TerminalReason;
use phone_devices::{
    Action, Button, Check, Doubt, Ended, Entry, Event, How, Key, Line, Private, PromptFor, State,
    Step, Yes,
};
use serde_json::Value;

use crate::support::{
    CANCELLED, MINUTE, Phone, SECOND, answer_in, card, decided, device_id, ended,
    is_about_this_phone, joins, listed, prompt_in, read_in, refused, removal, removal_id, rotation,
    version,
};

/// A phone on the page of this row whose yes was signed.
fn sent(row: &Value) -> (Phone, phone_devices::CallId) {
    let mut phone = Phone::ready(std::slice::from_ref(row));
    let its = card(row.clone());
    let id = phone_devices::CardId::clone(match &phone.devices.section().rows[0] {
        phone_devices::Row::Card(row) => &row.id,
        other => panic!("{other:?}"),
    });
    phone.opens(id);
    let call = phone.says_yes(&its);
    phone.signs(call);
    (phone, call)
}

fn not_waiting(state: Option<&str>) -> CardNow {
    CardNow::NotWaiting {
        state: state.map(str::to_owned),
    }
}

fn waiting(row: Value) -> CardNow {
    CardNow::Waiting(Box::new(card(row)))
}

#[test]
fn the_way_of_a_yes() {
    let row = joins(1, 1);
    let mut phone = Phone::with_card(&row);
    let its = card(row);
    phone.opens(device_id(1));
    phone.taps(Button::Yes);
    phone.types(its.code().unwrap());
    let actions = phone.confirms();
    let [Action::Answer(answer)] = &actions[..] else {
        panic!("{actions:?}");
    };
    assert_eq!((&answer.card.0, answer.answer), (&its, Answer::Approve));
    let call = answer.call;
    let is = |step| State::Answering { is_yes: true, step };
    assert_eq!(phone.state(), is(Step::Preparing));

    let actions = phone.does(Event::AskedToSign(call));
    assert_eq!(
        actions,
        [Action::OpenPrompt(call, PromptFor::ApproveDevice)]
    );
    assert_eq!(phone.state(), is(Step::Asking));
    let actions = phone.does(Event::Signed(call, Private(Ok(vec![7]))));
    assert_eq!(actions, [Action::GiveSignature(call, Private(Ok(vec![7])))]);
    assert_eq!(phone.state(), is(Step::Sending));

    // Nothing says "approved" before the account has.
    let actions = phone.ends(call, Ok(decided(&its, "active")));
    assert_eq!(ended(&phone.page()), Ended::ByThisPhone(How::Joined));
    assert!(read_in(&actions).is_some(), "the lists are read after it");
    assert!(phone.devices.section().rows.is_empty());
    assert!(phone.page().silence.is_none());
    phone.does(Event::Close);
    assert!(phone.devices.page().is_none());
}

#[test]
fn each_answer_has_its_own_prompt() {
    let table = [
        (joins(1, 1), Answer::Approve, PromptFor::ApproveDevice),
        (joins(1, 1), Answer::Cancel, PromptFor::CancelDevice),
        (removal(1, 1), Answer::Approve, PromptFor::RemoveDevice),
        (removal(1, 1), Answer::Cancel, PromptFor::CancelRemoval),
        (rotation(1, 1), Answer::Approve, PromptFor::ReplaceToken),
        (rotation(1, 1), Answer::Cancel, PromptFor::CancelRemoval),
    ];
    for (row, answer, prompt) in table {
        let is_join = row.get("enrollment_id").is_some();
        let mut phone = Phone::with_card(&row);
        phone.opens(if is_join { device_id(1) } else { removal_id(1) });
        let call = match answer {
            Answer::Approve => phone.says_yes(&card(row)),
            Answer::Cancel => phone.says_no(),
        };
        let actions = phone.does(Event::AskedToSign(call));
        assert_eq!(prompt_in(&actions), Some(prompt));
    }
}

#[test]
fn what_the_account_confirms_is_what_is_said() {
    let table = [
        (joins(1, 1), "active", How::Joined),
        (joins(1, 1), "cancelled", How::NotJoined),
        (removal(1, 1), "retiring", How::Removed),
        (removal(1, 1), "removed", How::RemovedForGood),
        (removal(1, 1), "cancelled", How::Kept),
        (rotation(1, 1), "retiring", How::TokenReplaced),
        (rotation(1, 1), "rotated", How::TokenReplaced),
        (rotation(1, 1), "cancelled", How::TokenKept),
    ];
    for (row, state, how) in table {
        let (mut phone, call) = sent(&row);
        phone.ends(call, Ok(decided(&card(row), state)));
        assert_eq!(ended(&phone.page()), Ended::ByThisPhone(how), "{state}");
        assert_eq!(phone.devices.section().count, 0);
    }
}

#[test]
fn too_late_for_an_answer() {
    // `Changed`, and it isn't waiting any more.
    let row = removal(1, 1);
    for (state, how) in [
        (None, None),
        (Some("cancelled"), Some(How::Kept)),
        (Some("superseded"), Some(How::Superseded)),
        (Some("a new word"), None),
    ] {
        let (mut phone, call) = sent(&row);
        let now = not_waiting(state);
        phone.ends(call, Ok(Outcome::Changed { now }));
        assert_eq!(ended(&phone.page()), Ended::Before(how));
        assert_eq!(phone.devices.section().count, 0);
    }
}

#[test]
fn the_request_has_become_another_one() {
    let row = joins(1, 1);
    let (mut phone, call) = sent(&row);
    let now = waiting(version(joins(1, 1), 2));
    phone.ends(call, Ok(Outcome::Changed { now }));
    let page = phone.page();
    assert_eq!(
        (page.state, page.line),
        (State::Waiting, Some(Line::RequestChanged))
    );
    assert!(page.no && page.yes == Yes::Offered);
    // The field is empty: what was typed was for the old one.
    phone.taps(Button::Yes);
    assert_eq!(
        phone.state(),
        State::Typing(Entry::Incomplete { missing: 12 })
    );
}

/// The library says "changed" with the very same card when only the time for the signature was over.
#[test]
fn the_same_request_has_only_taken_too_long() {
    let row = joins(1, 1);
    let (mut phone, call) = sent(&row);
    phone.ends(call, Ok(Outcome::Changed { now: waiting(row) }));
    let page = phone.page();
    assert_eq!(page.state, State::Typing(Entry::Right));
    assert_eq!(page.line, Some(Line::TookTooLong));
}

#[test]
fn nobody_knows_and_nothing_can_be_answered_until_somebody_does() {
    let row = joins(1, 1);
    let unknown = || CardNow::Unknown(ApprovalError::Transport);
    let cause = ApprovalError::Transport;
    let table = [
        (
            Outcome::Changed { now: unknown() },
            Doubt::TookTooLong,
            Line::TookTooLong,
        ),
        (
            Outcome::Unconfirmed {
                now: unknown(),
                cause,
            },
            Doubt::MayHaveArrived,
            Line::NotArrived,
        ),
    ];
    for (outcome, doubt, line) in table {
        let (mut phone, call) = sent(&row);
        let number = read_in(&phone.ends(call, Ok(outcome.clone()))).expect("it's read");
        let page = phone.page();
        assert_eq!(page.state, State::Unsure(doubt));
        assert!(!page.no && page.yes == Yes::Over);
        assert_eq!(phone.devices.section().count, 1);
        assert!(phone.taps(Button::No).is_empty());

        // A failed reading doesn't settle it, and it outlives the page.
        phone.does(Event::Read(
            number,
            Private(Err(ApprovalError::Transport)),
            Box::new(Ok(None)),
        ));
        assert_eq!(phone.state(), State::Unsure(doubt));
        assert_eq!(phone.page().check, Check::Failed);
        phone.does(Event::Close);
        phone.opens(device_id(1));
        assert_eq!(phone.state(), State::Unsure(doubt));

        // "Check again" only reads. It still waits: then the person may answer again.
        let number = phone.begins_reading();
        phone.does(Event::Read(
            number,
            Private(Ok(listed(std::slice::from_ref(&row)))),
            Box::new(Ok(None)),
        ));
        assert_eq!(
            (phone.state(), phone.page().line),
            (State::Waiting, Some(line))
        );

        // Or it's gone. Nobody says that it was this phone.
        let (mut phone, call) = sent(&row);
        phone.ends(call, Ok(outcome));
        phone.reads(Ok(listed(&[])));
        assert_eq!(ended(&phone.page()), Ended::Over(None));
    }
}

/// A list that was asked for before the answer had its end can't settle what became of it.
#[test]
fn an_older_list_settles_no_doubt() {
    let row = joins(1, 1);
    let (mut phone, call) = sent(&row);
    let older = phone.begins_reading();
    let outcome = Outcome::Unconfirmed {
        now: CardNow::Unknown(ApprovalError::Transport),
        cause: ApprovalError::Transport,
    };
    phone.ends(call, Ok(outcome));
    let actions = phone.does(Event::Read(
        older,
        Private(Ok(listed(&[row]))),
        Box::new(Ok(None)),
    ));
    assert_eq!(phone.state(), State::Unsure(Doubt::MayHaveArrived));
    assert!(read_in(&actions).is_some(), "the next one begins at once");
}

#[test]
fn an_unconfirmed_answer_whose_card_could_be_read() {
    let cause = || ApprovalError::Transport;
    let row = removal(1, 1);
    let (mut phone, call) = sent(&row);
    let now = not_waiting(Some("retiring"));
    phone.ends(
        call,
        Ok(Outcome::Unconfirmed {
            now,
            cause: cause(),
        }),
    );
    // It may have been this phone, and nobody has said so.
    assert_eq!(ended(&phone.page()), Ended::Over(Some(How::Removed)));

    let (mut phone, call) = sent(&row);
    let now = waiting(row.clone());
    phone.ends(
        call,
        Ok(Outcome::Unconfirmed {
            now,
            cause: cause(),
        }),
    );
    assert_eq!(phone.page().line, Some(Line::NotArrived));
    assert_eq!(phone.state(), State::Typing(Entry::Right));
    assert!(phone.page().no);
}

/// The account has stored the removal, and only a later step has failed. "Nothing changed" would be a lie.
#[test]
fn a_removal_that_is_stored_and_not_finished() {
    let row = removal(1, 1);
    let cause = || refused("removal_conflict");
    let (mut phone, call) = sent(&row);
    let now = waiting(row.clone());
    phone.ends(
        call,
        Ok(Outcome::Unconfirmed {
            now,
            cause: cause(),
        }),
    );
    assert_eq!(phone.page().line, Some(Line::RemovalNotFinished));

    // Also when only a later list says that it still waits.
    let (mut phone, call) = sent(&row);
    let now = CardNow::Unknown(ApprovalError::Transport);
    phone.ends(
        call,
        Ok(Outcome::Unconfirmed {
            now,
            cause: cause(),
        }),
    );
    assert_eq!(phone.state(), State::Unsure(Doubt::MayHaveArrived));
    phone.reads(Ok(listed(&[row])));
    assert_eq!(phone.page().line, Some(Line::RemovalNotFinished));
}

#[test]
fn a_cancelled_prompt_leaves_everything_as_it_was() {
    let row = joins(1, 1);
    let mut phone = Phone::with_card(&row);
    phone.opens(device_id(1));
    let call = phone.says_yes(&card(row));
    phone.does(Event::AskedToSign(call));
    phone.does(Event::Signed(call, Private(Err(SignerError::Cancelled))));
    let actions = phone.ends(call, Err(CANCELLED));
    assert!(actions.is_empty(), "nothing was sent, so nothing is read");
    assert_eq!(
        phone.state(),
        State::Typing(Entry::Right),
        "the code stays typed"
    );
    assert_eq!(phone.page().line, None);
    assert!(answer_in(&phone.confirms()).is_some());
}

#[test]
fn every_refusal_has_its_sentence() {
    use Line::{
        AccountNotActive, AlreadyDecided, AppTooOld, Busy, CouldNotSign, NoRoom, NotNow,
        NotSignedIn, PhoneRemoved, Refused, RequestChanged, RequestGone, SignInAgain,
        SignatureRefused, TookTooLong, Unreachable, UnreadableReply,
    };
    let table = [
        (ApprovalError::TooLate, TookTooLong),
        (ApprovalError::Transport, Unreachable),
        (ApprovalError::AppTooOld, AppTooOld),
        (ApprovalError::InvalidControlUrl, Unreachable),
        (ApprovalError::InvalidReply, UnreadableReply),
        (ApprovalError::ChallengeMismatch, UnreadableReply),
        (ApprovalError::WrongCredential, NotSignedIn),
        (ApprovalError::Signer(SignerError::Failed), CouldNotSign),
        (ApprovalError::WrongSignature, CouldNotSign),
        (refused("invalid_request"), Refused),
        (refused("payload_too_large"), Refused),
        (refused("auth_failed"), SignInAgain),
        (refused("approver_removed"), PhoneRemoved),
        (refused("account_not_active"), AccountNotActive),
        (refused("approver_changed"), TookTooLong),
        (refused("challenge_expired"), TookTooLong),
        (refused("challenge_spent"), TookTooLong),
        (refused("rate_limited"), Busy),
        (refused("challenge_limit"), Busy),
        (refused("approval_unavailable"), Busy),
        (refused("signature_invalid"), SignatureRefused),
        (refused("sequence_exhausted"), NotNow),
        (refused("enrollment_not_found"), RequestGone),
        (refused("removal_not_found"), RequestGone),
        (refused("enrollment_cancelled"), AlreadyDecided),
        (refused("enrollment_already_active"), AlreadyDecided),
        (refused("removal_already_decided"), AlreadyDecided),
        (refused("enrollment_conflict"), RequestChanged),
        (refused("removal_conflict"), RequestChanged),
        (refused("activation_pending"), NoRoom),
        (refused("a word of tomorrow"), Refused),
    ];
    for (error, line) in table {
        let (mut phone, call) = sent(&joins(1, 1));
        phone.ends(call, Err(error.clone()));
        let page = phone.page();
        assert_eq!(page.line, Some(line), "{error:?}");
        assert!(page.no && page.yes == Yes::Offered, "{error:?}");
        assert_eq!(page.approvals.key, Key::Ready);
        // A new tap takes the sentence away.
        assert!(answer_in(&phone.taps(Button::No)).is_some());
        assert_eq!(phone.page().line, None);
    }
}

#[test]
fn an_old_token_is_renewed_and_nothing_is_sent_again() {
    let row = joins(1, 1);
    let (mut phone, call) = sent(&row);
    let actions = phone.ends(call, Err(ApprovalError::RenewToken));
    assert_eq!(actions, [Action::Renew]);
    assert_eq!(phone.page().line, Some(Line::TookTooLong));
    assert_eq!(phone.state(), State::Typing(Entry::Right));
    // The lists wait for the new token.
    let actions = phone.does(Event::Renewed(true));
    assert!(matches!(actions[..], [Action::Read(_)]));

    // The same when an answer went twice and the token ran out in between.
    let (mut phone, call) = sent(&row);
    let outcome = Outcome::Unconfirmed {
        now: CardNow::Unknown(ApprovalError::RenewToken),
        cause: ApprovalError::RenewToken,
    };
    assert_eq!(phone.ends(call, Ok(outcome)), [Action::Renew]);
    assert_eq!(phone.state(), State::Unsure(Doubt::MayHaveArrived));
}

#[test]
fn the_account_is_over() {
    let (mut phone, call) = sent(&joins(1, 1));
    let reason = TerminalReason::AccountDeleted;
    let actions = phone.ends(call, Err(ApprovalError::Terminal(reason.clone())));
    assert_eq!(actions[0], Action::AccountEnded(reason));
    assert_eq!(phone.page().line, None);
}

// ---- The prompt ----

#[test]
fn leaving_the_page_takes_the_prompt_back() {
    let row = joins(1, 1);
    let begins = || {
        let mut phone = Phone::ready(&[row.clone(), joins(2, 2)]);
        phone.opens(device_id(1));
        let call = phone.says_yes(&card(row.clone()));
        (phone, call)
    };
    // Before the prompt.
    let (mut phone, call) = begins();
    assert_eq!(phone.does(Event::Close), [Action::Abandon(call)]);
    assert!(phone.does(Event::AskedToSign(call)).is_empty());

    // While it's open, by each way to leave.
    for away in [
        Event::Close,
        Event::Open(device_id(2)),
        Event::AlertTapped,
        Event::SignedOut,
    ] {
        let (mut phone, call) = begins();
        phone.does(Event::AskedToSign(call));
        let actions = phone.does(away);
        assert_eq!(
            actions[..2],
            [Action::ClosePrompt(call), Action::Abandon(call)]
        );
        // The finger was on the sensor just then.
        let actions = phone.does(Event::Signed(call, Private(Ok(vec![1]))));
        assert!(actions.is_empty(), "no signature gets out after it");
        assert!(phone.ends(call, Err(CANCELLED)).is_empty());
    }
}

#[test]
fn a_signed_answer_goes_on_without_its_page() {
    let row = joins(1, 1);
    let (mut phone, call) = sent(&row);
    assert!(phone.does(Event::Close).is_empty());
    // Whoever comes back sees that it's on its way, and can't answer twice.
    let is_yes = true;
    let step = Step::Sending;
    assert_eq!(
        phone.opens(device_id(1)).state,
        State::Answering { is_yes, step }
    );
    assert!(phone.taps(Button::No).is_empty());
    phone.does(Event::Close);
    phone.ends(call, Ok(decided(&card(row), "active")));
    assert!(phone.devices.section().rows.is_empty());
    assert!(phone.devices.page().is_none());
}

#[test]
fn two_answers_for_two_cards() {
    let rows = [joins(1, 1), joins(2, 2)];
    let mut phone = Phone::ready(&rows);
    phone.opens(device_id(1));
    let first = phone.says_yes(&card(rows[0].clone()));
    phone.signs(first);
    phone.opens(device_id(2));
    let second = phone.says_no();
    phone.signs(second);
    phone.ends(first, Ok(decided(&card(rows[0].clone()), "active")));
    assert!(matches!(
        phone.state(),
        State::Answering { is_yes: false, .. }
    ));
    phone.ends(second, Ok(decided(&card(rows[1].clone()), "cancelled")));
    assert_eq!(ended(&phone.page()), Ended::ByThisPhone(How::NotJoined));
}

#[test]
fn a_challenge_that_ends_closes_its_prompt() {
    let row = joins(1, 1);
    let mut phone = Phone::with_card(&row);
    phone.opens(device_id(1));
    let call = phone.says_yes(&card(row.clone()));
    phone.does(Event::AskedToSign(call));
    let actions = phone.does(Event::SigningOver(call));
    assert_eq!(actions, [Action::ClosePrompt(call)]);
    assert!(
        phone
            .does(Event::Signed(call, Private(Ok(vec![1]))))
            .is_empty()
    );
    phone.ends(
        call,
        Ok(Outcome::Changed {
            now: waiting(row.clone()),
        }),
    );
    assert_eq!(phone.page().line, Some(Line::TookTooLong));

    // And if nobody has said that it's over, its end does it.
    let call = answer_in(&phone.confirms()).unwrap().0;
    phone.does(Event::AskedToSign(call));
    let actions = phone.ends(call, Err(ApprovalError::TooLate));
    assert_eq!(actions[0], Action::ClosePrompt(call));
}

#[test]
fn a_prompt_isnt_opened_over_another_app() {
    let mut phone = Phone::ready(&[joins(1, 1)]);
    phone.opens(device_id(1));
    let call = phone.says_no();
    phone.does(Event::Back);
    let actions = phone.does(Event::AskedToSign(call));
    let end = Private(Err(SignerError::Cancelled));
    assert_eq!(actions, [Action::GiveSignature(call, end)]);
    phone.ends(call, Err(CANCELLED));
    assert_eq!((phone.state(), phone.page().line), (State::Waiting, None));
}

#[test]
fn a_card_that_changes_or_goes_takes_the_prompt_back() {
    let row = joins(1, 1);
    for now in [vec![version(row.clone(), 2)], vec![]] {
        let mut phone = Phone::with_card(&row);
        phone.opens(device_id(1));
        let call = phone.says_yes(&card(row.clone()));
        phone.does(Event::AskedToSign(call));
        let actions = phone.reads(Ok(listed(&now)));
        assert_eq!(
            actions[..2],
            [Action::ClosePrompt(call), Action::Abandon(call)]
        );
        if now.is_empty() {
            assert_eq!(ended(&phone.page()), Ended::Elsewhere(None));
        } else {
            assert_eq!(phone.page().line, Some(Line::RequestChanged));
        }
    }
}

/// Once it's signed, the lists can't take it back, and its own end says more than they do.
#[test]
fn the_lists_say_nothing_about_an_answer_on_its_way() {
    let row = joins(1, 1);
    let (mut phone, call) = sent(&row);
    phone.reads(Ok(listed(&[])));
    assert!(matches!(phone.state(), State::Answering { .. }));
    phone.ends(call, Ok(decided(&card(row.clone()), "active")));
    assert_eq!(ended(&phone.page()), Ended::ByThisPhone(How::Joined));

    // It's gone from the lists, and the answer never arrived.
    let (mut phone, call) = sent(&row);
    phone.reads(Ok(listed(&[])));
    phone.ends(call, Err(ApprovalError::Transport));
    assert_eq!(ended(&phone.page()), Ended::Elsewhere(None));

    // It has become another one meanwhile.
    let (mut phone, call) = sent(&row);
    phone.reads(Ok(listed(&[version(row, 2)])));
    phone.ends(call, Err(ApprovalError::Transport));
    assert_eq!(
        (phone.state(), phone.page().line),
        (State::Waiting, Some(Line::RequestChanged))
    );
}

#[test]
fn a_slow_list_doesnt_bring_an_answered_card_back() {
    let row = joins(1, 1);
    let (mut phone, call) = sent(&row);
    let slow = phone.begins_reading();
    phone.ends(call, Ok(decided(&card(row.clone()), "active")));
    phone.does(Event::Read(
        slow,
        Private(Ok(listed(std::slice::from_ref(&row)))),
        Box::new(Ok(None)),
    ));
    assert_eq!(phone.devices.section().count, 0);
    assert_eq!(ended(&phone.page()), Ended::ByThisPhone(How::Joined));
    // Not even one that was asked for later, as long as it has the old version.
    phone.reads(Ok(listed(std::slice::from_ref(&row))));
    assert_eq!(phone.devices.section().count, 0);
    // A newer version is news.
    phone.reads(Ok(listed(&[version(row, 4)])));
    assert_eq!(phone.devices.section().count, 1);
    assert_eq!(
        (phone.state(), phone.page().line),
        (State::Waiting, Some(Line::RequestChanged))
    );
}

#[test]
fn an_answer_without_an_end_becomes_a_doubt() {
    let row = joins(1, 1);
    let (mut phone, call) = sent(&row);
    phone.passes(3 * MINUTE);
    assert_eq!(phone.state(), State::Unsure(Doubt::MayHaveArrived));
    // An end that comes now finds nothing, and the lists decide.
    phone.ends(call, Ok(decided(&card(row), "active")));
    assert_eq!(phone.state(), State::Unsure(Doubt::MayHaveArrived));
    phone.reads(Ok(listed(&[])));
    assert_eq!(ended(&phone.page()), Ended::Over(None));
}

/// Android can stop the app for minutes. The answer waits in the queue then, and is handled before the time.
#[test]
fn a_frozen_app_takes_the_answer_before_the_time() {
    let row = joins(1, 1);
    let (mut phone, call) = sent(&row);
    phone.waits(10 * MINUTE);
    phone.ends(call, Ok(decided(&card(row), "active")));
    phone.does(Event::Tick);
    assert_eq!(ended(&phone.page()), Ended::ByThisPhone(How::Joined));
}

#[test]
fn a_card_about_this_phone_offers_only_the_no() {
    for (row, id) in [
        (is_about_this_phone(joins(1, 1)), device_id(1)),
        (is_about_this_phone(removal(1, 1)), removal_id(1)),
        (is_about_this_phone(rotation(1, 1)), removal_id(1)),
    ] {
        let mut phone = Phone::ready(&[row]);
        let page = phone.opens(id);
        assert_eq!(page.who, phone_devices::Who::ThisPhone);
        assert!(page.no && page.yes == Yes::ThisPhone);
        phone.taps(Button::Yes);
        assert_eq!(phone.state(), State::Waiting);
        assert!(answer_in(&phone.taps(Button::No)).is_some());
    }
}

#[test]
fn the_no_can_be_said_beside_the_field() {
    let mut phone = Phone::ready(&[joins(1, 1)]);
    phone.opens(device_id(1));
    phone.taps(Button::Yes);
    phone.types("0000");
    let (_, answer) = answer_in(&phone.taps(Button::No)).unwrap();
    assert_eq!(answer, Answer::Cancel);
    phone.waits(SECOND);
}
