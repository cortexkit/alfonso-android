use phone_wire::{FleetAgentRole, FleetAvatarType, Presence, read_fleet_identity};
use serde_json::{Value, json as value};

use super::{bytes, json, sample};

fn reply(sample: &str, index: usize) -> Value {
    json(sample)[index]["reply"].clone()
}

#[test]
fn a_recorded_answer_gives_names_pictures_and_labels() {
    let read = read_fleet_identity(&bytes(&reply(
        sample!("agent-identity-reads-v1/fleet-identity.json"),
        0,
    )))
    .unwrap();
    assert!(read.unreadable.is_empty());
    assert_eq!(read.reply.token, "0123456789abcdef:6");
    let Presence::Present(agents) = read.reply.agents else {
        panic!("a whole answer")
    };
    let names: Vec<_> = agents.iter().map(|a| a.display_name.as_str()).collect();
    assert_eq!(names, ["Ada", "Lin", "Sam"]);
    let Presence::Present(avatar) = &agents[0].avatar else {
        panic!("Ada has a picture")
    };
    assert_eq!(avatar.avatar_type, FleetAvatarType::Classic);
    assert_eq!(avatar.fingerprint, "b4c04a5d931e65a48e022b8943678d55");
    assert!(agents[2].avatar.is_missing());
}

#[test]
fn a_computer_that_shares_says_how_far_it_has_read() {
    let read = read_fleet_identity(&bytes(&reply(
        sample!("agent-identity-reads-v1/fleet-identity-hub.json"),
        0,
    )))
    .unwrap();
    assert_eq!(read.reply.log_position, 17);
}

#[test]
fn nothing_changed_is_not_nobody() {
    let unchanged = reply(sample!("agent-identity-reads-v1/fleet-identity.json"), 1);
    let read = read_fleet_identity(&bytes(&unchanged)).unwrap();
    assert!(read.reply.unchanged);
    assert!(read.reply.agents.is_missing());

    let mut broken = reply(sample!("agent-identity-reads-v1/fleet-identity.json"), 0);
    broken["result"].as_object_mut().unwrap().remove("agents");
    assert!(read_fleet_identity(&bytes(&broken)).is_err());
}

#[test]
fn a_refusal_is_not_an_answer() {
    let refused = reply(sample!("agent-identity-reads-v1/fleet-identity.json"), 2);
    assert!(read_fleet_identity(&bytes(&refused)).is_err());
}

#[test]
fn a_broken_fonso_is_returned_beside_the_two_others() {
    let mut answer = reply(sample!("agent-identity-reads-v1/fleet-identity.json"), 0);
    answer["result"]["agents"][1]["labels"] = value!("none");
    let read = read_fleet_identity(&bytes(&answer)).unwrap();
    let Presence::Present(agents) = read.reply.agents else {
        panic!("a whole answer")
    };
    let names: Vec<_> = agents.iter().map(|a| a.display_name.as_str()).collect();
    assert_eq!(names, ["Ada", "Sam"]);
    let [broken] = &read.unreadable[..] else {
        panic!("one broken row")
    };
    assert_eq!(broken.id.as_deref(), Some("agent_0000000000000002"));
    assert_eq!(broken.agent_id, broken.id);
}

#[test]
fn unknown_words_are_kept() {
    let mut answer = reply(sample!("agent-identity-reads-v1/fleet-identity.json"), 0);
    answer["result"]["agents"][0]["role"] = value!("later_role");
    answer["result"]["agents"][0]["avatar"]["type"] = value!("creature.later");
    let read = read_fleet_identity(&bytes(&answer)).unwrap();
    let Presence::Present(agents) = read.reply.agents else {
        panic!("a whole answer")
    };
    assert_eq!(agents[0].role, FleetAgentRole::Other("later_role".into()));
    let Presence::Present(avatar) = &agents[0].avatar else {
        panic!("Ada has a picture")
    };
    assert_eq!(
        avatar.avatar_type,
        FleetAvatarType::Other("creature.later".into())
    );
}
