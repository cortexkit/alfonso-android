//! Whom a post can call, and whom the words in a field call.

use std::sync::Arc;

use phone_rooms::{Addresses, FonsoId, InList, Room};

use crate::support::*;

/// A room with these members beside the person: the name that the room has, and the id if it says one.
fn room_with(members: &[(&str, Option<&str>)]) -> Room {
    let named = members.iter().map(|(name, id)| {
        let mut member = json!({"identity": author(name), "displayName": name});
        if let Some(id) = id {
            member["agentId"] = (*id).into();
        }
        member
    });
    let mut all: Vec<Value> = named.collect();
    all.push(json!({"identity": person(), "displayName": "Robin"}));
    let mut answer = answer(0, &[]);
    answer["snapshot"]["members"] = all.into();
    let list = InList {
        head: 0,
        unread: None,
    };
    let mut room = Room::open(1, "rm".into(), key("mac"), None, list);
    let ask = room.next_read().expect("a question");
    assert_eq!(room.answer(ask.ticket, &bytes(&answer)), Ok(true));
    room
}

fn names(room: &Room, phone: impl Fn(&FonsoId) -> Option<Arc<str>>) -> Vec<String> {
    let all = room.mentionable(phone).into_iter();
    all.map(|one| {
        let fonso = one.fonso.map(|its| format!(" ({its})"));
        format!("{}{}", one.name, fonso.unwrap_or_default())
    })
    .collect()
}

/// The first thirteen cases are the same as in the iPhone's test of this rule, so that both apps promise the same. The others are what
/// two languages could easily read differently.
#[test]
fn whom_words_address_follows_the_rule_of_the_computer() {
    let room = room_with(&[("WREN", None), ("Athena", None), ("J\u{f6}rg", None)]);
    let cases = [
        ("@all please look", Addresses::Everybody),
        ("Heads up @ALL, now", Addresses::Everybody),
        ("(@all)", Addresses::Everybody),
        ("@all and @WREN", Addresses::Everybody),
        ("@wren can you check", Addresses::Members),
        ("thanks @Athena.", Addresses::Members),
        ("x@all", Addresses::Nobody),
        ("_@all", Addresses::Nobody),
        ("@all-hands", Addresses::Nobody),
        ("@allison", Addresses::Nobody),
        ("@all\u{301}", Addresses::Nobody),
        ("@WRENx", Addresses::Nobody),
        ("no mention here", Addresses::Nobody),
        ("", Addresses::Nobody),
        // The second one counts although the first doesn't.
        ("@allison and @all", Addresses::Everybody),
        ("mail x@all or call @WREN", Addresses::Members),
        ("@@all", Addresses::Everybody),
        ("@all_", Addresses::Nobody),
        ("@all7", Addresses::Nobody),
        ("7@all", Addresses::Nobody),
        ("-@all", Addresses::Everybody),
        ("@all\u{1F98A}", Addresses::Everybody),
        ("\u{1F98A}@all", Addresses::Everybody),
        ("\u{e9}@all", Addresses::Nobody),
        ("@all\u{e9}", Addresses::Nobody),
        // A mark that stands before the `@` belongs to the letter before it, and doesn't count.
        ("\u{301}@all", Addresses::Everybody),
        // Two units of 16 bits, neither of which is a letter.
        ("\u{1D400}@all", Addresses::Everybody),
        ("@all\u{24B6}", Addresses::Everybody),
        // Only the 26 letters are the same when they're large.
        ("@j\u{f6}rg", Addresses::Members),
        ("@J\u{d6}RG", Addresses::Nobody),
        ("@", Addresses::Nobody),
        ("@Robin", Addresses::Nobody),
    ];
    for (text, expected) in cases {
        assert_eq!(room.addresses(text, nobody), expected, "{text:?}");
    }
}

/// A room can still have a name that a Fonso had long ago. The computer wouldn't find anybody by it.
#[test]
fn a_fonso_is_called_by_the_name_that_the_phones_list_has() {
    let room = room_with(&[("WRENS", Some("ag_wren")), ("Bo", Some("ag_bo"))]);
    let phone = |fonso: &FonsoId| (fonso.as_str() == "ag_wren").then(|| Arc::<str>::from("WREN"));
    assert_eq!(names(&room, phone), ["Bo (ag_bo)", "WREN (ag_wren)"]);
    assert_eq!(room.addresses("@WREN, look", phone), Addresses::Members);
    assert_eq!(room.addresses("@WRENS, look", phone), Addresses::Nobody);
}

/// What is offered can always be found again in the post, and nothing is there twice.
#[test]
fn only_names_that_reach_somebody_are_offered() {
    let room = room_with(&[
        ("ada", None),
        ("Zoe", None),
        ("Ada", None),
        ("Bo Builder", None),
        ("Bob's", None),
        ("mira-2", None),
        ("ALL", None),
    ]);
    assert_eq!(names(&room, nobody), ["ada", "mira-2", "Zoe"]);
    for name in names(&room, nobody) {
        let text = format!("@{name} ");
        assert_eq!(room.addresses(&text, nobody), Addresses::Members, "{name}");
    }
    assert!(room.has_others());
    assert!(!room_with(&[]).has_others());
}
