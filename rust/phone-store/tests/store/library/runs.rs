//! Runs of commands whose end the person hasn't seen, and what the send log says about them after a start.
//!
//! What the log says decides whether a person reads "it hasn't run", and then perhaps runs it a second time.

use cortexkit_fed_client::{ClientStore as _, UnrecordedSettlement};
use phone_store::{KeptRun, NewCommand, NewRun, RunSends, SendIs, Start, computer_key};

use super::*;

/// Presses "Run". `others` are the presses that are still out.
fn press(sent: &Sent, id: &str, computer: i64, others: &[&str]) -> Start {
    let computer = computer_key(key(computer));
    let command = NewCommand {
        id,
        kind: "commands.run",
        computer: Some(&computer),
        at: BEGINNING,
    };
    let others: Vec<String> = others.iter().map(|id| (*id).to_owned()).collect();
    let run = NewRun {
        computer: &computer,
        record: "a record",
        others: &others,
    };
    sent.start_run(&command, &run).unwrap()
}

/// Notes that a run goes out, as the library does.
fn send(store: &LibraryStore, computer: i64) -> EffectRef {
    note(store, computer, "occipital", "commands.run")
}

fn note(store: &LibraryStore, computer: i64, module: &str, name: &str) -> EffectRef {
    let effect = EffectRef {
        incarnation: store.local_identity().unwrap().incarnation,
        seq: store.next_sequence().unwrap(),
    };
    (store.record_intent(&peer(computer, "epoch"), &effect, module, name)).unwrap();
    effect
}

fn answered(body: &[u8]) -> SendIs {
    SendIs::Answered {
        is_error: false,
        body: body.into(),
    }
}

fn sends(sent: &Sent, id: &str) -> RunSends {
    sent.sends_of_run(id).unwrap().unwrap()
}

fn surely(sends: &[SendIs]) -> RunSends {
    RunSends {
        sends: sends.into(),
        is_mixed: false,
    }
}

fn started(phone: &Phone) -> (Arc<Sent>, LibraryStore) {
    let sent = phone.folder.open().sent;
    unlock(&sent);
    let sent = Arc::new(sent);
    let store = phone.library(sent.clone());
    (sent, store)
}

#[test]
fn a_run_is_kept_together_with_its_line() {
    let phone = Phone::new();
    let (sent, store) = started(&phone);
    assert_eq!(press(&sent, "p-1", 1, &[]), Start::First);
    drop((store, sent));

    let (sent, _store) = started(&phone);
    let kept = KeptRun {
        id: "p-1".into(),
        computer: computer_key(key(1)),
        record: "a record".into(),
    };
    assert_eq!(sent.kept_runs(), Ok(vec![kept.clone()]));
    assert!(sent.command("p-1").unwrap().is_some());
    // The library writes each send down before it leaves, so nothing has left.
    assert_eq!(sends(&sent, "p-1"), surely(&[]));

    // The same press a second time begins nothing, and what is known of it stays.
    assert!(matches!(press(&sent, "p-1", 1, &[]), Start::Again(_)));
    assert_eq!(sent.kept_runs(), Ok(vec![kept.clone()]));
    sent.change_run("p-1", "another record").unwrap();
    sent.change_run("p-2", "of nobody").unwrap();
    let changed = KeptRun {
        record: "another record".into(),
        ..kept
    };
    assert_eq!(sent.kept_runs(), Ok(vec![changed]));
    sent.forget_run("p-1").unwrap();
    assert_eq!(sent.kept_runs(), Ok(vec![]));
    assert_eq!(sent.sends_of_run("p-1"), Ok(None));
}

#[test]
fn the_log_says_what_became_of_each_send_also_after_a_start() {
    let phone = Phone::new();
    let (sent, store) = started(&phone);
    // One of an earlier press, whose end the person has seen.
    answer(&store, &send(&store, 1), b"earlier");
    press(&sent, "p-1", 1, &[]);
    note(&store, 1, "prefrontal", "rooms.post");
    send(&store, 2);
    let first = send(&store, 1);
    let second = send(&store, 1);
    let third = send(&store, 1);
    let settle = |effect, end| store.settle_without_outcome(effect, end).unwrap();
    settle(&first, UnrecordedSettlement::NotSent);
    settle(&second, UnrecordedSettlement::Ambiguous);
    drop((store, sent));

    let (sent, store) = started(&phone);
    let open = surely(&[SendIs::NotSent, SendIs::Unknown, SendIs::Open]);
    assert_eq!(sends(&sent, "p-1"), open);
    answer(&store, &third, b"done");
    let all = surely(&[SendIs::NotSent, SendIs::Unknown, answered(b"done")]);
    assert_eq!(sends(&sent, "p-1"), all);
}

#[test]
fn a_refusal_is_told_from_an_answer() {
    let phone = Phone::new();
    let (sent, store) = started(&phone);
    press(&sent, "p-1", 1, &[]);
    let effect = send(&store, 1);
    let kind = CallFrameKind::Error;
    (store.settle_recorded(&effect, kind, b"no", false)).unwrap();
    let refused = SendIs::Answered {
        is_error: true,
        body: b"no".into(),
    };
    assert_eq!(sends(&sent, "p-1"), surely(&[refused]));
}

#[test]
fn what_may_belong_to_another_run_that_was_out_belongs_to_nobody_for_sure() {
    let phone = Phone::new();
    let (sent, store) = started(&phone);
    press(&sent, "p-1", 1, &[]);
    let first = send(&store, 1);
    press(&sent, "p-2", 1, &["p-1"]);
    press(&sent, "p-3", 2, &[]);
    answer(&store, &first, b"of the first");
    // Nothing has left since the second press.
    assert_eq!(sends(&sent, "p-1"), surely(&[answered(b"of the first")]));
    assert_eq!(sends(&sent, "p-2"), surely(&[]));

    send(&store, 1);
    assert!(sends(&sent, "p-1").is_mixed);
    assert!(sends(&sent, "p-2").is_mixed);
    // When one of them isn't kept any more, the other one still doesn't know whose it was.
    sent.forget_run("p-1").unwrap();
    assert!(sends(&sent, "p-2").is_mixed);
    // At another computer there's nothing to mix up.
    assert_eq!(sends(&sent, "p-3"), surely(&[]));
}

#[test]
fn a_run_that_is_over_gets_nothing_of_a_later_one() {
    let phone = Phone::new();
    let (sent, store) = started(&phone);
    press(&sent, "p-1", 1, &[]);
    answer(&store, &send(&store, 1), b"of the first");
    drop((store, sent));

    // It isn't sent again after a start, so nothing of it is out when the next one is pressed.
    let (sent, store) = started(&phone);
    press(&sent, "p-2", 1, &[]);
    send(&store, 1);
    assert_eq!(sends(&sent, "p-1"), surely(&[answered(b"of the first")]));
    assert_eq!(sends(&sent, "p-2"), surely(&[SendIs::Open]));
}

#[test]
fn the_answer_to_a_kept_run_is_never_thrown_away() {
    let phone = Phone::new();
    let (sent, store) = started(&phone);
    press(&sent, "p-1", 1, &[]);
    answer(&store, &send(&store, 1), b"done");
    let lost = send(&store, 1);
    (store.settle_without_outcome(&lost, UnrecordedSettlement::NotSent)).unwrap();
    // Without the run, both of its lines would go now: these are the ones that have to stay for the library.
    for _ in 0..2 {
        answer(
            &store,
            &intent(&store, &peer(1, "epoch")),
            b"something else",
        );
    }
    // The clock can also jump by years.
    for time in [2 * HOUR, 900 * DAY, -1_800 * DAY, 1_800 * DAY] {
        phone.jump(time);
        store.tidy().unwrap();
    }
    phone.wait(2 * HOUR);
    store.tidy().unwrap();
    let both = surely(&[answered(b"done"), SendIs::NotSent]);
    assert_eq!(sends(&sent, "p-1"), both);

    sent.forget_run("p-1").unwrap();
    store.tidy().unwrap();
    assert!(store.effect(&lost).unwrap().is_none());
}

#[test]
fn the_end_of_a_pairing_ends_what_is_kept_of_its_runs() {
    let phone = Phone::new();
    let (sent, store) = started(&phone);
    for computer in [1, 2] {
        pair(&store, key(computer), [1; 16]);
        press(&sent, &format!("p-{computer}"), computer, &[]);
    }
    store
        .unpair(key(1), &phone_store::ForSent::default())
        .unwrap();
    let kept = sent.kept_runs().unwrap();
    assert_eq!(kept.iter().map(|run| &*run.id).collect::<Vec<_>>(), ["p-2"]);
}
