//! A chat that was imported from another program and didn't start, because its program can't use the chat's model here.

use phone_panel::{
    Below, End, Event, ImportIs, ImportedRow, Line, NotChanged, Offered, OnPanel, Order, Speed,
    Stands, read_details, retry_import,
};
use serde_json::{Value, json};

use crate::phone::{MOSS, Phone, choice, moss, there};

fn import(number: u32) -> ImportedRow {
    ImportedRow {
        import_id: format!("import-{number}"),
        row_id: format!("row-{number}"),
    }
}

fn stopped(number: u32) -> ImportIs {
    ImportIs::Stopped(import(number))
}

fn accepted() -> End {
    let recorded: Value = serde_json::from_str(ACCEPTED).unwrap();
    End::Answered(recorded["replies"][0].to_string().into())
}

const ACCEPTED: &str = include_str!("../../fixtures/import-retry-v1/retry-model-accepted.json");
const NOT_ALLOWED: &str =
    include_str!("../../fixtures/import-retry-v1/retry-model-not-allowed.json");
const STOPPED: &str = include_str!("../../fixtures/import-retry-v1/status-model-not-usable.json");

#[test]
fn a_choice_is_sent_as_it_was_recorded() {
    for recorded in [ACCEPTED, NOT_ALLOWED] {
        let recorded: Value = serde_json::from_str(recorded).unwrap();
        let params = &recorded["request"]["params"];
        let name = |name: &str| params[name].as_str().unwrap().to_owned();
        let import = ImportedRow {
            import_id: name("importId"),
            row_id: name("rowId"),
        };
        // The speed has no word there, so it stays behind.
        let gpt = choice("gpt-5", Some("low"), Some("fast"));
        let sent: Value = serde_json::from_str(&retry_import(&import, &gpt)).unwrap();
        assert_eq!(sent, *params);
    }
    let bare = retry_import(&import(1), &choice("sol", None, None));
    let bare: Value = serde_json::from_str(&bare).unwrap();
    assert_eq!(
        bare["model"],
        json!({"provider": "openai", "model": "sol"}),
        "an effort that nobody has chosen isn't sent"
    );
}

/// The import's own page isn't read here. What it says about the chat that stopped stands beside the Fonso, too.
#[test]
fn the_details_say_which_chat_has_stopped() {
    let recorded: Value = serde_json::from_str(STOPPED).unwrap();
    let whole = &recorded["replies"][0]["import"];
    let row = &whole["rows"][1];
    let status = json!({
        "state": "failed", "code": row["stopped"]["code"], "text": row["stopped"]["message"],
        "causes": row["stopped"]["causes"],
        "import": {"importId": whole["importId"], "rowId": row["rowId"]},
    });
    let read = |status: Value| {
        let body = json!({"result": {"runnerModule": "thalamus-pi", "status": status}});
        read_details(body.to_string().as_bytes()).unwrap().import
    };
    let its = ImportedRow {
        import_id: "import-04040404040404040404040404040404".to_owned(),
        row_id: "row-02020202020202020202020202020202".to_owned(),
    };
    assert_eq!(read(status), ImportIs::Stopped(its));
    assert_eq!(read(Value::Null), ImportIs::No);
    assert_eq!(read(json!("something new")), ImportIs::NotSaid);
}

#[test]
fn a_choice_starts_the_import_again_and_never_changes_the_model() {
    let mut phone = Phone::with_a_stopped_import(&import(1));
    // Costs belong to a chat that runs, and this one doesn't.
    phone.hears(Event::Stands(
        moss(),
        Stands {
            costs: Offered::Yes,
            ..there(1)
        },
    ));
    assert!(phone.page().list.is_open);
    phone.taps_effort("terra", "high");
    let terra = choice("terra", Some("high"), None);
    assert_eq!(phone.retries(), [(import(1), terra.clone())]);
    assert!(phone.change().is_none());
    let costs = |order: &Order| matches!(order, Order::ReadCosts { .. });
    assert!(!phone.orders.iter().any(costs));

    // One choice is all there can be, so the list doesn't wait for a second tap as it does elsewhere.
    let page = phone.page();
    assert!(!page.list.is_open && page.sheet.is_none());
    assert_eq!(page.below, Below::Changing);
    assert!(matches!(page.line, Line::Fixed(Some(_))));
    assert!(phone.is_under_way());
    phone.taps("sol");
    phone.hears(Event::Does(OnPanel::OpensList));
    assert!(!phone.page().list.is_open);
    phone.taps("sol");
    assert_eq!(phone.retries().len(), 1);

    // The row goes on before the answer comes.
    phone.says_import(&ImportIs::Starting);
    assert!(phone.is_under_way());
    phone.ends_the_retry(accepted());
    assert!(!phone.is_under_way());
    assert_eq!(phone.page().below, Below::Nothing);
    phone.says_import(&ImportIs::No);
    phone.says_details(&terra);
    assert_eq!(phone.line().0, "openai/terra");
    assert!(matches!(phone.page().line, Line::Chosen(_)));

    // From here on it's an ordinary chat.
    phone.hears(Event::Does(OnPanel::OpensList));
    phone.taps("sol");
    assert!(phone.change().is_some());
    assert_eq!(phone.retries().len(), 1);
}

#[test]
fn the_same_model_once_more_is_a_choice_too() {
    let mut phone = Phone::with_a_stopped_import(&import(1));
    assert_eq!(
        phone.checked(),
        Some(("sol".to_owned(), vec!["low".to_owned()]))
    );
    phone.taps("sol");
    let sol = choice("sol", Some("low"), None);
    assert_eq!(phone.retries(), [(import(1), sol)]);
}

#[test]
fn a_speed_is_neither_offered_nor_taken() {
    let mut phone = Phone::with_a_stopped_import(&import(1));
    let rows = phone.page().list.rows;
    assert!(rows.iter().all(|row| row.speeds.is_empty()));
    assert!(rows.iter().any(|row| !row.efforts.is_empty()));
    phone.hears(Event::Does(OnPanel::TapsSpeed {
        provider: "openai".into(),
        model: "sol".into(),
        speed: Speed::Fast,
    }));
    assert!(phone.retries().is_empty() && phone.change().is_none());
    // Once the chat runs, it has speeds like any other.
    phone.says_import(&ImportIs::No);
    let rows = phone.page().list.rows;
    assert!(rows.iter().any(|row| !row.speeds.is_empty()));
}

#[test]
fn a_tap_for_an_import_that_has_gone_on_sends_nothing() {
    for (news, is_ordinary) in [
        (stopped(2), false),
        (ImportIs::Starting, false),
        (ImportIs::No, true),
    ] {
        let mut phone = Phone::with_a_stopped_import(&import(1));
        phone.says_import(&news);
        assert!(!phone.page().list.is_open, "{news:?}");
        // Both taps were made before the screen had heard of it.
        phone.taps("terra");
        phone.taps_effort("terra", "high");
        assert!(phone.retries().is_empty(), "{news:?}");
        assert!(phone.change().is_none(), "{news:?}");

        phone.hears(Event::Does(OnPanel::OpensList));
        phone.taps("terra");
        assert_eq!(phone.change().is_some(), is_ordinary, "{news:?}");
        let sent: Vec<_> = phone.retries().into_iter().map(|its| its.0).collect();
        let is_another = news == stopped(2);
        assert_eq!(sent, is_another.then(|| import(2)).as_slice(), "{news:?}");
    }
}

/// A choice can wait for a connection, and the chat can have gone on by the time it's there.
#[test]
fn a_choice_that_still_waits_leaves_only_for_the_import_that_it_was_for() {
    for (news, may_leave) in [
        (stopped(1), true),
        (stopped(2), false),
        (ImportIs::Starting, false),
        (ImportIs::No, false),
    ] {
        let mut phone = Phone::with_a_stopped_import(&import(1));
        phone.taps("terra");
        let Some(Order::Retry { id, .. }) = phone.orders.last().cloned() else {
            panic!("{:?}", phone.orders);
        };
        phone.says_import(&news);
        assert_eq!(phone.panel.may_leave(id), may_leave, "{news:?}");
        phone.ends_the_retry(End::NotSent);
        assert!(!phone.is_under_way());
        // Nobody reads that the computer couldn't be reached when that isn't why nothing has left.
        let below = match may_leave {
            true => Below::NotChanged(NotChanged::NotSent),
            false => Below::Nothing,
        };
        assert_eq!(phone.page().below, below, "{news:?}");
    }

    // The same for an ordinary change, if the chat turns out to be an import that has stopped.
    let mut phone = Phone::with(&choice("sol", None, None));
    phone.taps("terra");
    let (id, _) = phone.change().expect("a change is out");
    assert!(phone.panel.may_leave(id));
    phone.says_import(&stopped(1));
    assert!(!phone.panel.may_leave(id));
    // And what was chosen after it doesn't follow.
    phone.taps("sol");
    phone.ends(End::NotSent);
    assert!(phone.change().is_none() && phone.retries().is_empty());
}

/// The panel is closed, as it is when somebody goes back to the chat to see what becomes of their choice.
fn lost_with_a_closed_panel() -> Phone {
    let mut phone = Phone::with_a_stopped_import(&import(1));
    phone.taps("terra");
    phone.hears(Event::Closes);
    assert_eq!(phone.panel.follows(), [moss()]);
    assert_eq!(phone.panel.wake_at(), None);
    phone
        .orders
        .retain(|order| matches!(order, Order::Retry { .. }));
    phone.ends_the_retry(End::MayHaveRun);
    assert!(phone.is_under_way());
    phone
}

#[test]
fn after_a_lost_answer_the_computer_says_what_came_of_it() {
    let sol = choice("sol", Some("low"), None);
    // It never arrived, or it failed again so fast that the row stays as it was.
    let mut phone = lost_with_a_closed_panel();
    phone.says_details_of_import(&sol, &stopped(1));
    assert!(!phone.is_under_way());
    assert_eq!(phone.panel.follows(), []);
    assert_eq!(phone.panel.wake_at(), None);
    assert_eq!(phone.retries().len(), 1, "nothing goes out by itself");
    // The panel says it once, and then the person may choose again.
    phone.opens(MOSS, 1);
    phone.says_details_of_import(&sol, &stopped(1));
    phone.hears(Event::Does(OnPanel::OpensList));
    phone.taps("terra");
    assert_eq!(phone.retries().len(), 2);

    // It has arrived, and the row says it first.
    let mut phone = lost_with_a_closed_panel();
    phone.says_import(&ImportIs::Starting);
    assert!(!phone.is_under_way());
    assert_eq!(phone.asks_for_details(), None, "nobody needs them any more");
}

/// The row can stay behind what the details say, or come back to the same words. Then only another look ends the waiting.
#[test]
fn a_row_that_says_nothing_new_doesnt_keep_the_person_waiting_for_ever() {
    let sol = choice("sol", Some("low"), None);
    let mut phone = lost_with_a_closed_panel();
    for _ in 0..3 {
        phone.says_details_of_import(&sol, &ImportIs::Starting);
        assert!(phone.is_under_way());
        phone.now = phone.panel.wake_at().expect("it looks again");
        phone.hears(Event::Tick);
    }
    phone.says_details_of_import(&sol, &stopped(1));
    assert!(!phone.is_under_way());

    // Details that can't be read are asked for again, with a longer pause each time, and with the next connection.
    let mut phone = lost_with_a_closed_panel();
    phone.read(None);
    let first = phone.panel.wake_at().expect("it tries again") - phone.now;
    phone.now += first;
    phone.hears(Event::Tick);
    phone.read(None);
    assert!(phone.panel.wake_at().expect("it tries again") - phone.now > first);
    phone.hears(Event::Stands(moss(), there(2)));
    phone.says_details_of_import(&sol, &stopped(1));
    assert!(!phone.is_under_way());

    // A computer that doesn't say them to this phone, and a Fonso that has gone to another one.
    for stands in [
        Stands {
            details: Offered::No,
            ..there(1)
        },
        Stands {
            computer: Some("attic".into()),
            ..there(1)
        },
    ] {
        let mut phone = lost_with_a_closed_panel();
        phone.hears(Event::Stands(moss(), stands));
        assert!(!phone.is_under_way());
    }
}

#[test]
fn the_connection_breaks_between_the_choice_and_the_answer() {
    let mut phone = Phone::with_a_stopped_import(&import(1));
    phone.taps("terra");
    let gone = Stands {
        session: None,
        details: Offered::NotKnownYet,
        models: Offered::NotKnownYet,
        costs: Offered::NotKnownYet,
        retry: Offered::NotKnownYet,
        ..there(1)
    };
    phone.hears(Event::Stands(moss(), gone));
    phone.ends_the_retry(End::MayHaveRun);
    assert_eq!(phone.page().below, Below::Checking);
    assert!(phone.is_under_way());
    phone.hears(Event::Stands(moss(), there(2)));
    let sol = choice("sol", Some("low"), None);
    phone.says_details_of_import(&sol, &stopped(1));
    assert!(!phone.is_under_way());
    phone.is_not_changed(NotChanged::NotKnown);
    assert_eq!(phone.retries().len(), 1);
}

/// A short drop of the connection doesn't close a list in which somebody is just choosing.
#[test]
fn the_list_stays_open_without_a_connection() {
    let mut phone = Phone::with_a_stopped_import(&import(1));
    let gone = Stands {
        session: None,
        retry: Offered::NotKnownYet,
        ..there(1)
    };
    phone.hears(Event::Stands(moss(), gone));
    assert!(phone.page().list.is_open);
    phone.taps("terra");
    assert_eq!(phone.retries().len(), 1);
}

#[test]
fn a_refusal_lets_the_person_choose_again_at_once() {
    let recorded: Value = serde_json::from_str(NOT_ALLOWED).unwrap();
    let mut phone = Phone::with_a_stopped_import(&import(1));
    phone.taps("terra");
    phone.ends_the_retry(End::Refused {
        code: recorded["replies"][0]["code"].as_str().unwrap().to_owned(),
        detail: None,
    });
    phone.is_not_changed(NotChanged::Refused);
    assert!(!phone.is_under_way());
    phone.hears(Event::Does(OnPanel::OpensList));
    phone.taps("sol");
    assert_eq!(phone.retries().len(), 2);
}

#[test]
fn a_computer_that_doesnt_offer_it_has_the_list_as_ever() {
    let mut phone = Phone::new();
    phone.opens(MOSS, 1);
    let stands = |retry| Stands { retry, ..there(1) };
    phone.hears(Event::Stands(moss(), stands(Offered::No)));
    phone.says_import(&stopped(1));
    let sol = choice("sol", None, None);
    phone.says_details_of_import(&sol, &stopped(1));
    phone.says_models(Some(crate::phone::models()));
    phone.hears(Event::Does(OnPanel::OpensList));
    phone.taps("terra");
    assert!(phone.change().is_some() && phone.retries().is_empty());
}

/// After the start of the app the panel can be faster than the list of the Fonsos, and what this computer offers can come last.
#[test]
fn nothing_can_be_chosen_until_its_known_what_a_choice_would_do() {
    let sol = choice("sol", None, None);
    for import in [stopped(1), ImportIs::Starting] {
        let mut phone = Phone::new();
        phone.opens(MOSS, 1);
        phone.says_details_of_import(&sol, &import);
        phone.says_models(Some(crate::phone::models()));
        for _ in 0..2 {
            phone.hears(Event::Does(OnPanel::OpensList));
            assert!(!phone.page().list.is_open);
            phone.taps("terra");
            assert!(phone.change().is_none() && phone.retries().is_empty());
            let stands = Stands {
                retry: Offered::NotKnownYet,
                computer: Some("studio".into()),
                ..there(1)
            };
            phone.hears(Event::Stands(moss(), stands));
        }
        phone.says_import(&stopped(1));
        phone.hears(Event::Does(OnPanel::OpensList));
        phone.taps("terra");
        assert_eq!(phone.retries().len(), 1);
    }
}
