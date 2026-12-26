//! For whom an item waits, whether that is over, and what stands at the end of a chain.

use std::sync::Arc;

use phone_board::{Bead, ChainEnd, ChainTarget, FonsoId, Item, Meta, Target, WhichFonso};

use crate::support::*;

fn target_with(wait: Value, name: impl Fn(&FonsoId) -> Option<Arc<str>>) -> Target {
    let board = held(&answer(&[lane("l", NOW, &[waits("1", wait)])]));
    match board.page(NOW, name, not_parked).lanes[0].items[0]
        .meta
        .clone()
    {
        Meta::Waits { target, .. } | Meta::WaitEnded { target, .. } => target,
        other => panic!("no wait: {other:?}"),
    }
}

fn target(wait: Value) -> Target {
    target_with(wait, nobody)
}

fn fonso(id: Option<&str>, name: Option<&str>) -> Target {
    Target::Fonso(WhichFonso {
        id: id.map(Into::into),
        name: name.map(Into::into),
    })
}

fn question(id: Option<&str>) -> Target {
    Target::YourAnswer {
        question: id.map(Into::into),
        parked: None,
    }
}

#[test]
fn only_a_question_can_be_opened() {
    let you = |reference| target(json!({"on": "user", "ref": reference}));
    assert_eq!(you(json!("ask:ask_1")), question(Some("ask_1")));
    for other in [
        json!("ask:"),
        json!("work:ask_1"),
        json!("ask_1"),
        json!(null),
    ] {
        assert_eq!(you(other.clone()), question(None), "{other}");
    }
    // Without a label the question still says whom it's for.
    let row = row(waits("1", json!({"ref": "ask:ask_1"})));
    assert_eq!(row.bead, Bead::WaitsForYou);
}

#[test]
fn something_outside_is_said_in_the_words_of_the_fonso() {
    let words = |text: &str| Target::Described(text.to_owned().into());
    for on in ["external", "ci", "Bo"] {
        let outside = target(json!({"on": on, "ref": "external:  The harbour office "}));
        assert_eq!(outside, words("The harbour office"), "{on}");
    }
    let blank = target(json!({"on": "external", "ref": "external: "}));
    assert_eq!(blank, Target::Outside);
    assert_eq!(target(json!({"on": "external"})), Target::Outside);

    // The words say what to do, and the bead says who.
    let yours = row(waits(
        "1",
        json!({"on": "user", "ref": "external:Sign the paper"}),
    ));
    assert_eq!(yours.bead, Bead::WaitsForYou);
    let since = Some(NOW - HOUR);
    let target = words("Sign the paper");
    assert_eq!(yours.meta, Meta::Waits { target, since });
}

#[test]
fn work_consults_and_watchers_are_no_fonsos() {
    for (on, reference, expected) in [
        ("worker", "work:wi_1", Target::Worker),
        ("athena", "consult:c_1", Target::Consult),
        ("ci", "flow:f_1", Target::Ci),
        ("timer", "flow:f_1", Target::Timer),
        ("github", "flow:f_1", Target::GitHub),
        ("git", "flow:f_1", Target::Git),
        ("file", "flow:f_1", Target::File),
        ("flow", "flow:f_1", Target::Watcher),
        ("new kind", "flow:f_1", Target::Watcher),
    ] {
        let both = target(json!({"on": on, "ref": reference}));
        assert_eq!(both, expected, "{on} {reference}");
        if on != "new kind" {
            assert_eq!(target(json!({"on": on})), expected, "{on} alone");
        }
    }
    assert_eq!(target(json!({"ref": "work:wi_1"})), Target::Worker);
    // The reference is the exact one of the two.
    let called_git = target(json!({"on": "git", "ref": "peer:ag_git"}));
    assert_eq!(called_git, fonso(Some("ag_git"), Some("git")));
}

#[test]
fn a_fonso_has_the_name_of_the_board_then_of_the_phone_then_of_the_label() {
    let phone = |id: &FonsoId| (id.as_str() == "ag_bo").then(|| "Bo on the phone".into());
    let wait = |more| {
        with(
            json!({"on": "Bo in the label", "ref": "item:ag_bo/it_1", "agent_id": "ag_bo"}),
            more,
        )
    };
    let named = |name| fonso(Some("ag_bo"), Some(name));
    let shown = target_with(wait(json!({"display_name": "Bo"})), phone);
    assert_eq!(shown, named("Bo"));
    assert_eq!(
        target_with(wait(json!({})), phone),
        named("Bo on the phone")
    );
    assert_eq!(target(wait(json!({}))), named("Bo in the label"));
    // The id can stand in the reference alone.
    let from_reference = target_with(wait(json!({"agent_id": null})), phone);
    assert_eq!(from_reference, named("Bo on the phone"));
    let peer = target_with(json!({"on": "ag_bo", "ref": "peer:ag_bo"}), phone);
    assert_eq!(peer, named("Bo on the phone"));
}

#[test]
fn an_id_is_never_a_name() {
    for id in ["ag_bo", "agent_0123", "bo-7"] {
        let everywhere = json!({
            "on": id, "ref": format!("item:{id}/it_1"), "agent_id": id, "display_name": id,
        });
        let shown = target_with(everywhere, |id| Some(id.as_str().into()));
        assert_eq!(shown, fonso(Some(id), None));
    }
    assert_eq!(target(json!({"on": "ag_bo"})), fonso(None, None));
    assert_eq!(target(json!({"on": "Bo"})), fonso(None, Some("Bo")));
}

#[test]
fn a_wait_is_over_when_the_computer_says_so_in_either_way() {
    let ended = |more| {
        row(waits(
            "1",
            with(json!({"on": "user", "ref": "ask:a"}), more),
        ))
    };
    let expected = |since, removed| Meta::WaitEnded {
        target: question(Some("a")),
        since,
        removed,
    };
    let terminal = ended(json!({"ref_state": "terminal", "ref_terminal_at_ms": NOW - 5}));
    assert_eq!(terminal.meta, expected(Some(NOW - 5), false));
    // The item is still blocked, but it's no longer the person's turn.
    assert_eq!(terminal.bead, Bead::WaitsForOther);
    let rotten = ended(json!({"rotten": true}));
    assert_eq!(rotten.meta, expected(None, false));
    let removed = ended(json!({"ref_state": "terminal", "ref_end": "removed"}));
    assert_eq!(removed.meta, expected(None, true));
    for open in [
        json!({"ref_state": "unknown"}),
        json!({"ref_state": "new word"}),
        json!({"ref_state": 7}),
        json!({"rotten": false, "ref_terminal_at_ms": NOW - 5}),
        json!({"ref_end": "removed"}),
    ] {
        assert_eq!(ended(open.clone()).bead, Bead::WaitsForYou, "{open}");
    }
}

fn chained(root: Value, more: Value) -> Item {
    let wait = json!({"on": "Bo", "ref": "item:ag_bo/it_1", "root": root});
    row(waits("1", with(wait, more)))
}

#[test]
fn a_chain_names_the_question_or_the_fonso_at_its_end() {
    let ask = json!({"kind": "ask", "ref": "ask:a", "agent_id": "ag_cy", "ask": {"id": "a"}, "since_ms": 7});
    let end = chained(ask.clone(), json!({}));
    assert_eq!(
        end.chain_end,
        Some(ChainEnd {
            target: ChainTarget::Question {
                question: "a".into(),
                parked: None,
            },
            since: Some(7)
        })
    );
    // The person could answer, but the item is another Fonso's to finish.
    assert_eq!(end.bead, Bead::WaitsForOther);
    let peer = json!({"kind": "peer", "ref": "peer:ag_cy", "agent_id": "ag_cy"});
    let end = chained(peer.clone(), json!({})).chain_end.expect("an end");
    let (id, name) = (Some("ag_cy".into()), None);
    assert_eq!(end.target, ChainTarget::Fonso(WhichFonso { id, name }));
    assert_eq!(end.since, None);

    let no_end = |root, more| assert_eq!(chained(root, more).chain_end, None);
    no_end(ask.clone(), json!({"ref_state": "terminal"}));
    no_end(ask.clone(), json!({"ref_state": "unknown"}));
    no_end(ask.clone(), json!({"rotten": true}));
    // It's the wait itself.
    no_end(peer.clone(), json!({"ref": "peer:ag_cy"}));
    no_end(with(ask.clone(), json!({"kind": "work"})), json!({}));
    no_end(with(ask, json!({"ask": {}})), json!({}));
    no_end(with(peer, json!({"ref": null})), json!({}));
    no_end(json!(7), json!({}));
}

#[test]
fn a_chain_that_ends_at_the_person_lifts_no_lane() {
    let root = json!({"kind": "ask", "ref": "ask:a", "ask": {"id": "a"}});
    let wait = json!({"on": "Bo", "ref": "item:ag_bo/it_1", "root": root});
    let lane = lane_at(NOW, lane("l", NOW, &[waits("1", wait)]));
    assert!(!lane.waits_for_you && !lane.starts_open);
}
