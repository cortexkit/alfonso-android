//! When the key of a hire can be used again.

use phone_hiring::{Heard, Standing, Standing::*};

fn read(body: &str) -> Heard {
    Heard::read(body.as_bytes())
}

fn exists() -> Standing {
    Exists("agent_1".into())
}

#[test]
fn each_end_of_a_send_says_what_it_says_and_no_more() {
    let started = read(r#"{"result":{"state":"started","agent_id":"agent_1"}}"#);
    let failed = read(r#"{"result":{"state":"failed","step":"b","code":"identity_pending"}}"#);
    let failed_later = read(
        r#"{"result":{"state":"failed","step":"d","code":"start_failed","agent_id":"agent_1"}}"#,
    );
    let refused = read(r#"{"result":{"state":"refused","code":"folder_not_approved"}}"#);
    let refused_with_one =
        read(r#"{"result":{"state":"refused","code":"folder_not_approved","agent_id":"agent_1"}}"#);
    let not_admitted = read(r#"{"result":{"state":"refused","code":"caller_not_admitted"}}"#);
    let of_the_key = read(r#"{"result":{"state":"refused","code":"request_key_reserved"}}"#);
    let abandoned = read(r#"{"result":{"state":"abandoned","code":"hire_abandoned"}}"#);
    let strange = read(r#"{"result":{"state":"dancing"}}"#);
    let strange_with_one = read(r#"{"result":{"state":"dancing","agent_id":"agent_1"}}"#);
    let bad_call = Heard::refused("invalid_params", None);
    let another_error = Heard::refused("internal_error", None);

    // What is known before, and what after each of them.
    for (heard, free, may, there) in [
        (&started, Settled, Settled, Settled),
        (&abandoned, Settled, Settled, Settled),
        (&failed, MayHaveHired, MayHaveHired, exists()),
        (&failed_later, exists(), exists(), exists()),
        // The computer keeps this one, so the first request has hired nobody either.
        (&refused, Settled, Settled, exists()),
        (&refused_with_one, exists(), exists(), exists()),
        // It keeps that one not, so it proves nothing about the first request, and under the same key the next one can hire.
        (&not_admitted, Free, MayHaveHired, exists()),
        // This one comes each time.
        (&of_the_key, Settled, MayHaveHired, exists()),
        (&bad_call, Free, MayHaveHired, exists()),
        (&another_error, MayHaveHired, MayHaveHired, exists()),
        (&strange, MayHaveHired, MayHaveHired, exists()),
        (&strange_with_one, exists(), exists(), exists()),
        (&Heard::NoAnswer, MayHaveHired, MayHaveHired, exists()),
        (&Heard::DidNotRun, Free, MayHaveHired, exists()),
    ] {
        assert_eq!(Free.after(heard), free, "{heard:?}");
        assert_eq!(MayHaveHired.after(heard), may, "{heard:?}");
        assert_eq!(exists().after(heard), there, "{heard:?}");
    }
    assert!(Settled.needs_another_key());
    assert!(
        [Free, MayHaveHired, exists()]
            .iter()
            .all(|it| !it.needs_another_key())
    );
}

#[test]
fn an_error_can_stand_where_an_answer_would() {
    for body in [
        r#"{"code":"caller_not_admitted","message":"no"}"#,
        r#"{"error":{"code":"caller_not_admitted","message":"no"}}"#,
    ] {
        assert_eq!(read(body), Heard::refused("caller_not_admitted", None));
    }
    assert_eq!(Heard::refused("module_timeout", None), Heard::NoAnswer);
    assert_eq!(Heard::refused("module_warming", None), Heard::DidNotRun);
    for body in [
        "",
        "null",
        "[]",
        "{}",
        r#"{"result":null}"#,
        r#"{"result":{"agent_id":""}}"#,
    ] {
        assert_eq!(read(body), Heard::Unreadable { fonso: None }, "{body}");
    }
}
