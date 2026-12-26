//! Whatever happens, the screen's copy ends as the page is.

use phone_views::{
    Asked, BellOrder, DockCommand, DockFilter, FilterValue, Input, Output, Part, Reach, Saved,
    StoreAction, ViewId,
};

use crate::support::*;

const COMPUTERS: [&str; 3] = ["studio", "workshop", "attic"];
const FONSOS: [&str; 6] = ["ada", "bo", "cy", "dot", "eve", "fay"];

/// A body that a computer could send for this part, and now and then one that no computer should.
fn body(random: &mut Random, part: Part, notice: bool) -> Value {
    if random.once_in(12) {
        return random
            .one_of(&[
                value!(null),
                value!([]),
                value!({}),
                value!({"agents": [7, {}, {"agentId": ""}, null]}),
                value!({"records": [{}, 3], "continuation": {"after": 1}}),
                value!([{"requestID": 3}, {"requestID": 3}, "x"]),
                value!({"kind": "resync"}),
            ])
            .clone();
    }
    let fonsos = random.some_of(&FONSOS);
    let mut rows = |make: &mut dyn FnMut(&mut Random, &str) -> Value| -> Vec<Value> {
        fonsos.iter().map(|fonso| make(random, fonso)).collect()
    };
    match part {
        Part::Names => {
            let rows = rows(&mut |random, fonso| match random.below(6) {
                0 => value!({"agentId": fonso, "displayName": 7}),
                2 => with(
                    name(fonso),
                    value!({"labels": [random.one_of(&["Work", "Home"])]}),
                ),
                1 => with(
                    name(fonso),
                    value!({"avatar": {"type": "creature.wild", "fingerprint": "f"}}),
                ),
                _ => name(fonso),
            });
            names(random.below(5) as i64, &rows)
        }
        Part::Places => places(&rows(&mut |random, fonso| {
            let epoch = random.below(4) as i64;
            let computer = *random.one_of(&COMPUTERS);
            let row = match random.below(6) {
                0 => place(fonso, "archived", epoch),
                1 => place(fonso, "unclaimed", 0),
                2 => value!({"agent_id": fonso, "status": 3}),
                3 => on(fonso, epoch, computer),
                _ => here(fonso, epoch),
            };
            with(row, value!({"stale": random.once_in(5)}))
        })),
        Part::Fleet => {
            let rows = rows(&mut |random, fonso| match random.below(6) {
                0 => busy(fonso),
                1 => idle(fonso, START - DAY + random.below(100) as i64 * SECOND),
                2 => value!({"agentId": fonso, "activity": 7}),
                3 => with(
                    runs(fonso),
                    value!({"unavailableGroups": ["board", "asks"]}),
                ),
                4 if notice => value!({"agentId": fonso, "removed": true}),
                5 => with(
                    runs(fonso),
                    value!({"workspace": {"id": "ws-1", "name": "Garden"}}),
                ),
                _ => with(
                    runs(fonso),
                    value!({"board": {"statusText": fonso, "lanes": []}}),
                ),
            });
            match (notice, random.once_in(3)) {
                (false, _) => fleet(&rows),
                (true, true) => resync(&rows),
                (true, false) => patch(&rows),
            }
        }
        Part::Questions => {
            let rows = rows(&mut |random, fonso| {
                let id = format!("q{}", random.below(8));
                let row = ask(&id, fonso, random.below(9) as i64);
                match random.below(6) {
                    0 => with(row, value!({"blocking": true})),
                    1 => with(row, value!({"kept_for_later": {}})),
                    2 => with(row, value!({"requestID": null})),
                    3 => with(
                        row,
                        value!({"askerAgentID": null, "askerSessionID": "ses-bo"}),
                    ),
                    _ => row,
                }
            });
            if !notice {
                return value!(rows);
            }
            let seq = random.below(20);
            let point = value!({"incarnation": "run", "scope": "s", "seq": seq});
            let ids: Vec<&Value> = rows.iter().map(|row| &row["requestID"]).collect();
            let ids: Vec<&&Value> = ids.iter().filter(|id| id.is_string()).collect();
            let changed: Vec<Value> = (rows.iter())
                .map(|row| value!({"row": row, "version": seq}))
                .collect();
            value!({
                "kind": random.one_of(&["changes", "changes", "resync"]), "asOf": point,
                "cursor": point, "changed": changed, "ids": ids,
            })
        }
        Part::Approvals => {
            let rows = rows(&mut |random, fonso| {
                let row = card(&format!("el_{}", random.below(6)), fonso);
                match random.below(6) {
                    0 => with(row, value!({"grant": {}})),
                    1 => with(row, value!({"elicitationId": 5})),
                    2 => with(row, value!({"state": "answered"})),
                    3 => with(
                        row,
                        value!({"expiresAtMs": START + random.below(9) as i64 * 10 * SECOND}),
                    ),
                    _ => row,
                }
            });
            match (notice, rows.first()) {
                (true, Some(card)) => value!({
                    "type": "changed", "card": card,
                    "cursor": {"instance": "i", "version": random.below(20)},
                }),
                (true, None) => value!({"type": "reread"}),
                (false, _) => cards(&rows),
            }
        }
        Part::Rooms => value!({"rooms": []}),
    }
}

fn input(random: &mut Random, phone: &mut Phone, open: &mut Vec<(String, Part, Asked)>) -> Input {
    let computer = *random.one_of(&COMPUTERS);
    let part = *random.one_of(&Part::ALL);
    let last_answer = Some(START - random.below(3) as i64 * HOUR);
    match random.below(21) {
        20 => Input::Alerts {
            computer: computer.into(),
            on: random.once_in(2),
        },
        0 => {
            let computers = random.some_of(&COMPUTERS);
            Input::Computers(computers.iter().map(|key| paired(key)).collect())
        }
        1 => Input::Reach {
            computer: computer.into(),
            reach: match random.below(8) {
                0 => Reach::Silent { last_answer },
                1 => Reach::Connecting { last_answer },
                2 => Reach::Updating,
                3 => Reach::Refused { last_answer },
                _ => Reach::Answering,
            },
        },
        2 => {
            let fonso = (*random.one_of(&FONSOS)).into();
            Input::Dock(match random.below(3) {
                0 => DockCommand::Chosen(fonso),
                more => DockCommand::Touched(more == 1),
            })
        }
        3 => Input::Front {
            away: random.below(20) as i64 * 60 * SECOND,
        },
        4 => Input::BellOrder(*random.one_of(&[BellOrder::OldestFirst, BellOrder::NewestFirst])),
        5 => random
            .one_of(&[Input::Tick, Input::Leaving, Input::Offline(true)])
            .clone(),
        6 => Input::Restored {
            computer: computer.into(),
            part,
            body: body(random, part, false).to_string().into_bytes(),
            last_answer: START - HOUR,
        },
        7..=9 if !open.is_empty() => {
            // An older reading as well as the last one, or an answer that comes a second time.
            let (computer, part, asked) = random.one_of(open).clone();
            if random.once_in(5) {
                return Input::Failed {
                    computer: computer.as_str().into(),
                    part,
                    asked,
                };
            }
            Input::Answer {
                computer: computer.as_str().into(),
                part,
                asked,
                bodies: (0..random.below(3))
                    .map(|_| body(random, part, false).to_string().into_bytes())
                    .collect(),
            }
        }
        10..=13 => Input::Notice {
            computer: computer.into(),
            part,
            body: body(random, part, true).to_string().into_bytes(),
        },
        _ => {
            if let Some(begun) = phone.views.begin(&computer.into(), part) {
                open.push((computer.to_owned(), part, begun.asked));
                return Input::Answer {
                    computer: computer.into(),
                    part,
                    asked: begun.asked,
                    bodies: vec![body(random, part, false).to_string().into_bytes()],
                };
            }
            Input::Tick
        }
    }
}

/// What has to be true of every output.
fn check(phone: &Phone, output: &Output) {
    let mut parts = output.read_anew.clone();
    parts.sort();
    parts.dedup();
    assert_eq!(parts.len(), output.read_anew.len(), "a part is named twice");
    if let Some(wake_at) = output.wake_at {
        assert!(wake_at > phone.now.steady, "it would wake for ever");
    }
    assert!(output.unreadable.len() <= 1, "one input has one body");
    for unread in &output.unreadable {
        let part = (unread.computer.clone(), unread.part);
        assert!(parts.contains(&part), "nobody reads it again: {unread:?}");
        assert!(!unread.reason.is_empty() && !unread.reason.contains('\n'));
    }
    for action in &output.store {
        if let StoreAction::Part { part, .. } = action {
            assert!(!matches!(part, Part::Questions | Part::Approvals));
        }
    }
}

/// What the person does with the filter, and which of the two phones below hears of it.
fn on_the_filter(random: &mut Random) -> DockCommand {
    if random.once_in(5) {
        return DockCommand::ClearFilter;
    }
    let value = match random.below(4) {
        0 => FilterValue::Program("opencode2".into()),
        1 => FilterValue::Computer((*random.one_of(&COMPUTERS)).into()),
        2 => FilterValue::Label((*random.one_of(&["Work", "Home"])).into()),
        _ => FilterValue::Workspace("ws-1".into()),
    };
    DockCommand::Filter {
        value,
        is_chosen: !random.once_in(3),
    }
}

/// Two phones hear the same, and the person filters only on one of them.
#[test]
fn whatever_happens_no_question_is_hidden_and_the_chosen_fonso_is_there() {
    let mut narrowed = 0;
    cases(300, |random| {
        let mut phones = [(); 2].map(|()| Phone::starts(Saved::default(), &COMPUTERS));
        let mut open = Vec::new();
        for _ in 0..80 {
            if random.once_in(6) {
                let command = on_the_filter(random);
                phones[0].handle(Input::Dock(command));
            } else {
                // Both have begun the same readings, so their numbers are the same.
                let kept = random.0;
                let mut again = open.clone();
                let input = input(random, &mut phones[0], &mut open);
                let here = random.0;
                random.0 = kept;
                let other = self::input(random, &mut phones[1], &mut again);
                assert_eq!((&input, random.0), (&other, here));
                for phone in &mut phones {
                    phone.handle(input.clone());
                }
            }
            check(&phones[0], &phones[0].output);
            for phone in &mut phones {
                phone.draws();
            }
            let [phone, all] = &phones;
            assert_same_rows(&phone.bell.rows, &all.bell.rows, "the bell");
            assert_eq!(phone.bell.facts, all.bell.facts);

            let facts = &phone.home.facts;
            let ids = |phone: &Phone| {
                phone
                    .home
                    .rows
                    .iter()
                    .map(|row| row.fonso.clone())
                    .collect::<Vec<_>>()
            };
            let (dock, everybody) = (ids(phone), ids(all));
            assert!(
                dock.iter().all(|fonso| everybody.contains(fonso)),
                "{dock:?}"
            );
            match &facts.chosen {
                Some(chosen) => assert!(dock.contains(chosen)),
                // It's one of a computer whose names weren't read yet.
                None => assert!(
                    dock.is_empty() || phone.views.chosen().is_some_and(|its| !dock.contains(its))
                ),
            }
            match facts.filter {
                DockFilter::Off => assert_eq!(dock.len(), everybody.len()),
                DockFilter::FitsNobody => assert!(dock.is_empty() && !everybody.is_empty()),
                DockFilter::On => narrowed += usize::from(dock.len() < everybody.len()),
            }
        }
    });
    assert!(narrowed > 1_000, "only {narrowed}");
}

#[test]
fn whatever_happens_the_screens_copy_ends_as_the_page_is() {
    cases(300, |random| {
        let mut phone = Phone::starts(Saved::default(), &COMPUTERS);
        let mut open = Vec::new();
        for _ in 0..80 {
            let input = input(random, &mut phone, &mut open);
            if random.once_in(4) {
                let span = random.below(40) as i64 * SECOND;
                phone.now.steady += span;
                phone.now.real += span;
            }
            if random.once_in(30) {
                phone.now.real -= DAY;
            }
            phone.handle(input);
            check(&phone, &phone.output);
            if random.once_in(5) {
                phone.draws();
            }
        }
        phone.draws();
        let copies = (phone.home.clone(), phone.bell.clone());
        phone.views.start_over(ViewId::Home);
        phone.views.start_over(ViewId::NeedsYou);
        assert_eq!(phone.draws(), 2);
        assert_same_rows(&copies.0.rows, &phone.home.rows, "the home page");
        assert_same_rows(&copies.1.rows, &phone.bell.rows, "the bell");
        assert_eq!(copies.0.facts, phone.home.facts);
        assert_eq!(copies.1.facts, phone.bell.facts);
    });
}
