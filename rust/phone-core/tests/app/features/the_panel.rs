//! The panel beside the message field, as the app opens it: three pages of three features at once. The one with the model was opened last and
//! lies uppermost, and the other two are read all the same.

use std::fmt::Debug;

use phone_all::{
    ContextView, Input, OnSetup, Open, OpenContext, OpenPanel, OpenSetup, Page, SetupPage,
};

use super::*;

const DETAILS: &str = "agent.details";
const PLAN: &str = "runner_head.pending_changes";
const FILLS: &str = "session_data.read";
/// Which program runs the chat. The context is read under its name.
const RUNNER: &str = "agent.session_for_harness";

/// The Fonso that is there from the beginning.
const FONSO: &str = "agent_0001";

/// The features whose pages make the panel.
pub fn its_pages() -> Vec<Boxed> {
    let names = [
        phone_all::Panel::NAME,
        phone_all::Setup::NAME,
        phone_all::Context::NAME,
    ];
    let all = phone_all::all().into_iter();
    all.filter(|its| names.contains(&its.name)).collect()
}

/// The three pages in the order in which the app opens them.
pub fn opens(scene: &mut Scene, fonso: &str) -> [PageNumber; 3] {
    let fonso = || fonso.into();
    let its = [
        Open::Setup(OpenSetup {
            fonso: fonso(),
            place: phone_setup::Place::Panel,
            zone: phone_setup::Zone {
                offset: 0,
                changes: Vec::new(),
            },
        }),
        Open::Context(OpenContext {
            fonso: fonso(),
            view: ContextView::Panel,
        }),
        Open::Panel(OpenPanel { fonso: fonso() }),
    ];
    let pages = its.map(|open| {
        let (feature, what) = open.addressed();
        let page = scene.command(Kind::Feature(OnFeature::Open { feature, what }), None);
        assert_eq!(scene.screens.ends[&page], End::Done);
        page
    });
    scene.on_top(Some(pages[2]));
    pages
}

/// Its computer offers everything that the three can ask.
fn with_the_panel() -> (Scene, [PageNumber; 3]) {
    let mut scene = Scene::with_a_fonso();
    scene.registered = its_pages;
    let mut truth = Truth::default();
    truth.paints = true;
    assert_eq!(truth.hire(0), FONSO);
    let computers = (0..2).map(|at| Computer::new(at, &truth)).collect();
    scene.begins(Some((truth, computers)));
    let offers = [
        ("prefrontal", DETAILS),
        ("prefrontal", PLAN),
        ("prefrontal", "agent.switch_targets"),
        ("prefrontal", "agent.switch_status"),
        ("prefrontal", "agent.switch_status_watch"),
        ("magic-context", FILLS),
        ("astrocyte", "usage.steps.read"),
    ];
    let announced = Announced {
        offers: Offers::new(offers, true),
        ..Announced::default()
    };
    scene.says(Report::Offers(SessionId(scene.session(0)), announced));
    scene.asked();
    let pages = opens(&mut scene, FONSO);
    (scene, pages)
}

fn recorded(text: &str) -> Value {
    serde_json::from_str(text).expect("it's JSON")
}

/// Answers everything that is asked in the next minute, and says what that was.
fn answers(scene: &mut Scene) -> Vec<&'static str> {
    let mut plan = recorded(include_str!(
        "../../../../phone-setup/fixtures/runner-head-flush-v1/pending-tools-only.json"
    ))["reply"]
        .take();
    plan["agent_id"] = FONSO.into();
    let waits = recorded(include_str!(
        "../../../../phone-context/fixtures/mc-app-read-waiting-v1/token-breakdown-waits.json"
    ))["response"]["error"]
        .take();
    let mut asked = Vec::new();
    for _ in 0..60 {
        for order in scene.asked() {
            let ChatOrder::Call { call, .. } = &order else {
                panic!("nothing here lives: {order:?}");
            };
            asked.push(call.operation);
            let answer = match call.operation {
                PLAN => Ok(plan.to_string().into_bytes()),
                FILLS => Err(ChatRefusal::Service {
                    code: waits["code"].as_str().expect("a code").into(),
                    message: String::new(),
                    detail: Some(waits["detail"].clone()),
                }),
                RUNNER => Ok(br#"{"result": {"runner": "thalamus-harness"}}"#.to_vec()),
                _ => Ok(b"{}".to_vec()),
            };
            scene.says(answered(&order, answer));
        }
        scene.clock.advance(SECOND);
        scene.settle();
    }
    asked
}

fn count(asked: &[&str], operation: &str) -> usize {
    asked.iter().filter(|its| **its == operation).count()
}

fn is_there(what: &impl Debug, word: &str) {
    let text = format!("{what:?}");
    assert!(text.contains(word), "no {word}: {text}");
}

fn setup(scene: &Scene) -> &SetupPage {
    let Page::Setup(page) = &scene.registered_pages[phone_all::Setup::NAME] else {
        panic!("the row \"New plan\"");
    };
    page
}

/// It reads which plan waits and what the Fonso runs on, and nothing of a move, which only a tab shows.
#[test]
fn the_row_new_plan_is_read_below_the_uppermost_page_of_the_panel() {
    let (mut scene, [below, ..]) = with_the_panel();
    let asked = answers(&mut scene);
    assert_eq!(count(&asked, PLAN), 1, "{asked:?}");
    assert!(count(&asked, DETAILS) >= 1, "{asked:?}");
    let only = [DETAILS, PLAN, FILLS, RUNNER];
    assert!(asked.iter().all(|its| only.contains(its)), "{asked:?}");
    let its = setup(&scene).its.as_ref().expect("it was seen");
    assert_eq!(its.setup.plan, Some(phone_setup::PlanRow::Waits));

    // In the back nothing is read. Coming back it is, as when the panel is opened.
    scene.core().signal(Signal::Back);
    scene.settle();
    scene.clock.advance(60 * SECOND);
    scene.settle();
    assert_eq!(scene.asked(), []);
    // The same page as a tab is one that has to be uppermost.
    scene.core().signal(Signal::Front(Vec::new()));
    scene.settle();
    let turn = Input::Setup(OnSetup::Turn(phone_setup::Place::Setup)).parcel();
    scene.command(Kind::Feature(OnFeature::Input(below, turn)), None);
    let asked = answers(&mut scene);
    assert_eq!(count(&asked, PLAN), 0, "{asked:?}");
}

/// Its one reading goes out as soon as it's open, and there's no second one.
#[test]
fn the_bar_of_the_context_is_read_below_the_uppermost_page_of_the_panel() {
    let (mut scene, _) = with_the_panel();
    let asked = answers(&mut scene);
    assert_eq!(count(&asked, FILLS), 1, "{asked:?}");
    let Page::Context(page) = &scene.registered_pages[phone_all::Context::NAME] else {
        panic!("the bar");
    };
    is_there(&page.shown, "StartsWithNextMessage");
}

/// The card stands in the chat and the list in the panel. The panel tells the card what the model is called, and that a choice is on its way.
#[test]
fn a_choice_in_the_panel_takes_the_link_from_the_card_until_its_end() {
    use phone_core::phone_chat::{Admission, Aim};
    use phone_core::{OpenChat, OpenPage};
    use phone_panel::OnPanel;

    let status = json!({"state": "failed", "code": "invalid_params", "text": "It didn't start.",
        "causes": [{"code": "import_model_not_usable", "group": "limit", "values": {"model": {"id": "a-head"}}}],
        "import": {"importId": "import-1", "rowId": "row-1"}});
    let mut scene = Scene::with_a_fonso();
    scene.registered = its_pages;
    let mut truth = Truth::default();
    truth.paints = true;
    assert_eq!(truth.hire(0), FONSO);
    truth.fonsos.get_mut(FONSO).unwrap().status = Some(status.clone());
    let computers = (0..2).map(|at| Computer::new(at, &truth)).collect();
    scene.begins(Some((truth, computers)));
    let offers = [
        ("prefrontal", DETAILS),
        ("prefrontal", "import.retry"),
        ("striatum", "route.head_choices"),
        ("occipital", "display.model_names"),
    ];
    let announced = Announced {
        offers: Offers::new(offers, true),
        ..Announced::default()
    };
    scene.says(Report::Offers(SessionId(scene.session(0)), announced));
    let chat = OpenChat {
        fonso: FONSO.into(),
        aim: Aim::Usual,
    };
    scene.command(Kind::Open(OpenPage::Chat(chat)), None);
    let card = |scene: &Scene| {
        let facts = &scene.screens.chat.as_ref().expect("the chat").facts;
        match facts.admission.as_deref() {
            Some(Admission::ImportStopped {
                says,
                offers_models,
            }) => (sentences::text(says), *offers_models),
            other => panic!("the card: {other:?}"),
        }
    };
    let by_id = "The chat’s program can’t use a-head here.".to_owned();
    assert_eq!(card(&scene), (by_id, true));

    scene.asked();
    let [.., page] = opens(&mut scene, FONSO);
    for _ in 0..5 {
        for order in scene.asked() {
            let ChatOrder::Call { call, .. } = &order else {
                panic!("nothing here lives: {order:?}");
            };
            let answer = match call.operation {
                DETAILS => json!({"runnerHeadModel": {"provider": "openai", "model": "a-head"},
                    "runnerModule": "thalamus-pi", "status": status}),
                "route.head_choices" => {
                    json!({"models": [{"provider": "openai", "model": "a-head"}]})
                }
                "display.model_names" => json!({"models": {"openai/a-head": {"name": "Head 6"}}}),
                _ => json!({}),
            };
            scene.says(answered(&order, Ok(answer.to_string().into_bytes())));
        }
    }
    let by_name = "The chat’s program can’t use Head 6 here.".to_owned();
    assert_eq!(card(&scene), (by_name.clone(), true));

    for does in [
        OnPanel::OpensList,
        OnPanel::TapsRow {
            provider: "openai".into(),
            model: "a-head".into(),
        },
    ] {
        let input = Input::Panel(does).parcel();
        scene.command(Kind::Feature(OnFeature::Input(page, input)), None);
    }
    let out = |scene: &Scene| {
        let driver = scene.driver();
        let changes = driver.orders.iter().filter_map(|order| match order {
            Order::Change { change, call, .. } => Some((*change, call.operation)),
            _ => None,
        });
        changes.collect::<Vec<_>>()
    };
    let [(change, "import.retry")] = out(&scene)[..] else {
        panic!("{:?}", out(&scene));
    };
    assert_eq!(card(&scene), (by_name.clone(), false));
    let refused = Said::Refused {
        code: "import_running".to_owned(),
        message: None,
        detail: None,
    };
    scene.says(Report::ChangeEnded(change, ChangeEnd::Ran(refused)));
    assert_eq!(card(&scene), (by_name, true));
    assert_eq!(out(&scene).len(), 1, "nothing goes out by itself");
}
