//! To whom something can be shared: who is in the list, and in which order.

use phone_views::{Input, Part, Reach, ShareTargets};

use crate::support::*;

fn targets(phone: &Phone) -> ShareTargets {
    phone.views.share_targets(&[], &[])
}

fn ids(targets: &ShareTargets) -> Vec<&str> {
    let fonsos = targets.fonsos.iter().map(|its| its.fonso.as_str());
    fonsos
        .chain(targets.rooms.iter().map(|its| its.room.as_str()))
        .collect()
}

/// A room as its computer lists it.
fn room(id: &str, can_post: bool, updated_at: i64) -> Value {
    value!({
        "room": {"roomId": id, "title": id.to_uppercase(), "updatedAt": updated_at},
        "headSeq": 1, "canPost": can_post,
    })
}

fn stopped(fonso: &str) -> Value {
    value!({"agentId": fonso, "activity": "unknown", "residence": null})
}

#[test]
fn those_to_whom_the_person_wrote_last_stand_first_and_then_the_dock() {
    let mut phone = studio(&["ada", "bo", "lin", "mila"]);
    let rooms = value!({"rooms": [room("kitchen", true, 3), room("attic", true, 2), room("old", false, 1)]});
    phone.reads("studio", Part::Rooms, &rooms);
    let dock: Vec<String> = phone.dock().into_iter().map(Into::into).collect();
    let expected = [&dock[..], &["kitchen".into(), "attic".into()]].concat();
    assert_eq!(
        ids(&targets(&phone)),
        expected,
        "a room without posts isn't there"
    );

    // Somebody who isn't there any more leaves no gap.
    let written = ["mila", "gone", "bo"].map(Into::into);
    let sorted = phone.views.share_targets(&written, &["attic".into()]);
    let others = dock
        .iter()
        .filter(|its| !["mila", "bo"].contains(&its.as_str()));
    let mut expected = vec!["mila", "bo"];
    expected.extend(others.map(String::as_str));
    expected.extend(["attic", "kitchen"]);
    assert_eq!(ids(&sorted), expected);
    let mila = &sorted.fonsos[0];
    assert_eq!((&*mila.name, &mila.computer), ("MILA", &None));
    let attic = &sorted.rooms[0];
    assert_eq!(
        (attic.title.as_deref(), attic.on.as_str()),
        (Some("ATTIC"), "studio")
    );
}

#[test]
fn only_a_fonso_that_takes_a_message_is_in_the_list() {
    let mut phone = Phone::with(&["studio", "workshop"]);
    settle(&mut phone, "studio", 1, &["ada", "bo"]);
    settle(&mut phone, "workshop", 1, &[]);
    phone.reads(
        "workshop",
        Part::Places,
        &places(&[on("ada", 1, "studio"), on("bo", 1, "studio")]),
    );
    let mut both = ids(&targets(&phone)).len();
    assert_eq!(both, 2);
    // A computer that is away or being updated comes back.
    for reach in [
        Reach::Silent { last_answer: None },
        Reach::Updating,
        Reach::Connecting { last_answer: None },
    ] {
        both = ids(&targets(phone.reach("studio", reach))).len();
        assert_eq!(both, 2, "{reach:?}");
    }
    phone.reach("studio", Reach::Refused { last_answer: None });
    assert_eq!(ids(&targets(&phone)), [""; 0]);
    phone.reach("studio", Reach::Answering);

    // On its way to another program, or to another paired computer.
    let switch = value!({"switch": {
        "switchId": "s", "state": "running", "to": {"harness": "claude-code"},
    }});
    phone.reads(
        "studio",
        Part::Fleet,
        &fleet(&[with(stopped("ada"), switch), runs("bo")]),
    );
    assert_eq!(ids(&targets(&phone)).len(), 2);
    phone.reads("studio", Part::Fleet, &fleet(&[runs("ada"), runs("bo")]));
    for (peer, is_there) in [("box-workshop", true), ("box-strange", false)] {
        let moving = value!({"moving": {
            "cut_id": "c", "side": "source", "step": "published", "peer": peer, "peer_name": "A name",
        }});
        let its = [with(here("ada", 1), moving), here("bo", 1)];
        phone.reads("studio", Part::Places, &places(&its));
        assert_eq!(ids(&targets(&phone)).contains(&"ada"), is_there, "{peer}");
    }

    // It has stopped, or it rests in the archive.
    phone.reads(
        "studio",
        Part::Places,
        &places(&[here("ada", 1), here("bo", 1)]),
    );
    phone.reads("studio", Part::Fleet, &fleet(&[stopped("ada"), runs("bo")]));
    assert_eq!(ids(&targets(&phone)), ["bo"]);
    let archived = [here("ada", 1), place("bo", "archived", 2)];
    phone.reads("studio", Part::Places, &places(&archived));
    assert_eq!(ids(&targets(&phone)), [""; 0]);
    assert!(!phone.views.is_gone(&"bo".into()));
    phone.pairs(&["workshop"]);
    assert!(phone.views.is_gone(&"bo".into()));
}

#[test]
fn the_list_is_there_before_any_computer_is() {
    let mut phone = Phone::starts(Default::default(), &["studio"]);
    assert!(!phone.views.share_targets_are_known());
    for (part, body) in [
        (Part::Names, names(1, &[name("ada")])),
        (Part::Places, places(&[here("ada", 1)])),
        (Part::Fleet, fleet(&[runs("ada")])),
        (Part::Rooms, value!({"rooms": [room("kitchen", true, 3)]})),
    ] {
        phone.restores("studio", part, body.to_string().as_bytes(), START);
    }
    assert!(phone.views.share_targets_are_known());
    assert_eq!(ids(&targets(&phone)), ["ada", "kitchen"]);
    assert_eq!(
        phone.views.server_of(&"kitchen".into()),
        Some("studio".into())
    );
    phone.handle(Input::Computers(Vec::new()));
    assert!(phone.views.share_targets_are_known());
    assert_eq!(targets(&phone), ShareTargets::default());
}

#[test]
fn a_search_finds_what_a_row_shows() {
    let mut phone = Phone::with(&["studio", "workshop"]);
    settle(&mut phone, "studio", 1, &["ada", "bo"]);
    settle(&mut phone, "workshop", 1, &[]);
    phone.reads(
        "workshop",
        Part::Places,
        &places(&[on("ada", 1, "studio"), on("bo", 1, "studio")]),
    );
    phone.reads(
        "workshop",
        Part::Rooms,
        &value!({"rooms": [room("adagio", true, 3)]}),
    );
    let all = targets(&phone);
    assert_eq!(all.found_by("  "), all);
    assert_eq!(ids(&all.found_by(" Ada ")), ["ada", "adagio"]);
    assert_eq!(ids(&all.found_by("WORKSHOP")), ["adagio"]);
    assert_eq!(ids(&all.found_by("nobody")), [""; 0]);
    // With one computer its name isn't on the rows.
    let one = targets(&studio(&["ada"]));
    assert_eq!(ids(&one.found_by("studio")), [""; 0]);
}
