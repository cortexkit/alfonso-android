//! What stands in the list.

use phone_panel::{Event, ListIs, Listed, ModelsWhy, Name, OnPanel, Speed, read_models};

use crate::phone::{Phone, choice, models};

fn name(id: &str, name: &str, provider: Option<&str>) -> Name {
    Name {
        id: id.into(),
        name: name.into(),
        provider: provider.map(Into::into),
        variant: None,
    }
}

#[test]
fn the_list_keeps_the_computers_order_and_checks_the_current_model() {
    let mut phone = Phone::with(&choice("terra", Some("low"), Some("fast")));
    let page = phone.page();
    let order: Vec<_> = page.list.rows.iter().map(|row| &*row.model).collect();
    assert_eq!(order, ["sol", "terra", "plain"]);
    let filled = vec!["low".to_owned(), "Fast".to_owned()];
    assert_eq!(phone.checked(), Some(("terra".to_owned(), filled)));
    // Every row has its own chips, also when it isn't the current one.
    let sol = &page.list.rows[0];
    let efforts: Vec<_> = sol
        .efforts
        .iter()
        .map(|its| (&*its.effort, its.is_default))
        .collect();
    assert_eq!(efforts, [("low", false), ("medium", false), ("high", true)]);
    let speeds: Vec<_> = sol.speeds.iter().map(|its| &its.speed).collect();
    assert_eq!(speeds, [&Speed::Standard, &Speed::Fast]);
    assert!(
        !sol.efforts.iter().any(|its| its.is_chosen) && !sol.speeds.iter().any(|its| its.is_chosen)
    );
    // The standard speed alone is nothing to choose.
    assert!(page.list.rows[2].speeds.is_empty());
    // A model that the computer doesn't list has no row.
    phone.hears(Event::Closes);
    let phone = Phone::with(&choice("gone", None, None));
    assert_eq!((phone.checked(), phone.page().list.rows.len()), (None, 3));
}

#[test]
fn a_tap_on_a_row_closes_the_list_and_one_on_a_chip_doesnt() {
    let mut phone = Phone::with(&choice("sol", Some("high"), None));
    let is_open = |phone: &Phone| phone.page().list.is_open;
    assert!(!is_open(&phone));
    phone.hears(Event::Does(OnPanel::OpensList));
    phone.hears(Event::Does(OnPanel::Searches("sol".into())));
    phone.taps_effort("sol", "low");
    let speed = Speed::Fast;
    let (provider, model) = ("openai".into(), "sol".into());
    phone.hears(Event::Does(OnPanel::TapsSpeed {
        provider,
        model,
        speed,
    }));
    assert!(is_open(&phone));
    assert_eq!(phone.page().list.rows.len(), 1);
    // Also when it changes nothing.
    phone.taps("sol");
    assert!(!is_open(&phone));
    // The next opening begins without the search.
    assert_eq!(phone.page().list.rows.len(), 3);
}

#[test]
fn the_search_finds_names_and_providers() {
    let mut phone = Phone::with(&choice("sol", None, None));
    let names = vec![
        name("openai/sol", "GPT-6.1 Sol", Some("OpenAI")),
        name("openai/terra", "Térra", Some("OpenAI")),
        name("xai/plain", "Plain", Some("Musketeers")),
    ];
    phone.hears(Event::Names(names));
    let mut finds = |text: &str| {
        phone.hears(Event::Does(OnPanel::Searches(text.into())));
        let list = phone.page().list;
        let rows: Vec<_> = list.rows.iter().map(|row| row.model.to_string()).collect();
        (list.is, rows)
    };
    let here = |rows: &[&str]| {
        (
            ListIs::Here,
            rows.iter().map(|its| (*its).to_owned()).collect::<Vec<_>>(),
        )
    };
    assert_eq!(finds("TERRA"), here(&["terra"]));
    assert_eq!(finds(" gpt-6 "), here(&["sol"]));
    assert_eq!(finds("OPENAI"), here(&["sol", "terra"]));
    assert_eq!(finds("musket"), here(&["plain"]));
    assert_eq!(finds("xai"), here(&["plain"]));
    assert_eq!(finds("  "), here(&["sol", "terra", "plain"]));
    assert_eq!(
        finds("opuss "),
        (ListIs::NothingFound("opuss".into()), Vec::new())
    );
}

#[test]
fn what_tells_a_model_apart_counts_the_whole_list() {
    let mut phone = Phone::with(&choice("sol", None, None));
    let apart = |phone: &Phone| {
        let rows = phone.page().list.rows;
        let words = rows.iter().map(|row| {
            let its = row.apart.as_ref()?;
            let provider = its
                .provider
                .as_ref()
                .map(|its| (its.name.to_string(), its.is_named));
            Some((provider, its.per_token))
        });
        words.collect::<Vec<_>>()
    };
    assert_eq!(apart(&phone), [None, None, Some((None, true))]);
    let names = vec![
        name("openai/sol", "Sol", Some("OpenAI")),
        name("xai/plain", "Sol", None),
    ];
    phone.hears(Event::Names(names));
    let openai = Some((Some(("OpenAI".to_owned(), true)), false));
    let xai = Some((Some(("Xai".to_owned(), false)), true));
    assert_eq!(apart(&phone), [openai.clone(), None, xai]);
    // The other one is still there when the search hides it.
    phone.hears(Event::Does(OnPanel::Searches("openai".into())));
    assert_eq!(apart(&phone), [openai, None]);
}

#[test]
fn unknown_efforts_and_speeds_stand_behind_the_known_ones() {
    let mut phone = Phone::new();
    phone.opens(crate::phone::MOSS, 1);
    phone.says_details(&choice("sol", None, None));
    let answer = br#"{"models": [
        {"provider": "openai", "model": "sol", "variants": ["wild", "max", "none", "calm", "xhigh", "max"],
            "service_tiers": ["warp", "ultrafast", "standard", "drift", "warp"]},
        {"provider": "openai", "model": "sol", "billing": "per_token"},
        {"provider": "openai"}]}"#;
    phone.says_models(read_models(answer));
    let rows = phone.page().list.rows;
    assert_eq!(
        rows.len(),
        1,
        "a tap couldn't tell two rows with the same names apart"
    );
    let efforts: Vec<_> = rows[0].efforts.iter().map(|its| &*its.effort).collect();
    assert_eq!(efforts, ["none", "xhigh", "max", "wild", "calm"]);
    let speeds: Vec<_> = rows[0].speeds.iter().map(|its| its.speed.clone()).collect();
    let other = |word: &str, name: &str| Speed::Other {
        word: word.into(),
        name: name.into(),
    };
    let all = [
        Speed::Standard,
        Speed::Ultrafast,
        other("warp", "Warp"),
        other("drift", "Drift"),
    ];
    assert_eq!(speeds, all);
}

#[test]
fn eight_lists_stay() {
    let mut phone = Phone::new();
    let details = |at: usize| {
        let (model, module) = (choice("sol", None, None), format!("runner-{at}"));
        serde_json::json!({"runnerHeadModel": model, "runnerModule": module}).to_string()
    };
    let one: Vec<Listed> = models().into_iter().take(1).collect();
    for at in 0..9 {
        phone.opens(&format!("agent_{at}"), 1);
        phone.read(Some(details(at).into()));
        phone.says_models(Some(one.clone()));
        phone.hears(Event::Closes);
    }
    let mut is_there = |at: usize| {
        phone.hears(Event::Opens(format!("agent_{at}").into()));
        let is = phone.page().list.is;
        phone.hears(Event::Closes);
        is == ListIs::Here
    };
    assert!(is_there(8) && is_there(1) && !is_there(0));
}

#[test]
fn a_list_that_is_still_to_come_is_read_every_ten_seconds_while_its_open() {
    let mut phone = Phone::new();
    phone.opens(crate::phone::MOSS, 1);
    phone.says_details(&choice("sol", None, None));
    phone.says_none(ModelsWhy::Pending);
    let why = |phone: &Phone| match phone.page().list.is {
        ListIs::NothingToChoose(its) => its.map(|its| (its.why, its.program.to_string())),
        is => panic!("{is:?}"),
    };
    let pending = Some((ModelsWhy::Pending, "OpenCode 2".to_owned()));
    assert_eq!(
        (why(&phone), phone.panel.wake_at()),
        (pending.clone(), None)
    );

    let asked = phone.now;
    phone.now += 4_000;
    phone.hears(Event::Does(OnPanel::OpensList));
    assert_eq!(phone.panel.wake_at(), Some(asked + 10_000));
    phone.now = asked + 10_000;
    phone.hears(Event::Tick);
    // One that fails doesn't end it, and the sentence stays.
    phone.says_models(None);
    assert_eq!(why(&phone), pending);
    phone.now += 10_000;
    phone.hears(Event::Tick);
    phone.says_none(ModelsWhy::Pending);
    phone.hears(Event::InFront(false));
    assert_eq!(phone.panel.wake_at(), None);
    phone.hears(Event::InFront(true));
    phone.now += 10_000;
    phone.hears(Event::Tick);
    // Now waiting doesn't help any more.
    phone.says_none(ModelsWhy::NoLoginFits);
    let no_login = Some((ModelsWhy::NoLoginFits, "OpenCode 2".to_owned()));
    assert_eq!((why(&phone), phone.panel.wake_at()), (no_login, None));
    phone.now += 100_000;
    phone.hears(Event::Tick);
    assert_eq!(phone.asks_for_models(), None);
}
