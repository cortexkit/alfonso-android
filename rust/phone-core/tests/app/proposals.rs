//! A Fonso proposes to hire another one, or to retire one, and its page gets the names behind the ids: from the lists, and from the
//! computer that has the question.

use phone_core::{OnQuestion, OpenPage, PageInput, View};
use phone_hiring::{CannotHire, Proposed, ToHire, ToRetire};
use phone_question::Page;
use serde_json::{Value, json};

use crate::support::{MINUTE, SECOND};
use crate::truth::Truth;
use crate::world::World;

const SAMPLES: &str = include_str!("../../../phone-hiring/fixtures/hire-app-v1/samples.json");

const PLACES: &str = "enumerate";
const MODELS: &str = "display.model_names";
const DETAILS: &str = "agent.details";

/// What a recorded proposal has beside every other question.
fn members(place: usize) -> Value {
    let samples: Value = serde_json::from_str(SAMPLES).expect("it's JSON");
    let record = &samples["ask-list-open-proposals"]["reply"]["result"][place];
    json!({
        "purpose": record["purpose"], "options": record["options"],
        "hireDecision": record["hireDecision"], "whyItMatters": record["whyItMatters"],
    })
}

fn knows_all(truth: &mut Truth) {
    let places = json!({
        "workspaces": [], "projects": [{ "project_id": "project-reef", "name": "Harbour walk" }],
    });
    let models = json!({ "models": { "anthropic/claude-opus-4-7": { "name": "Opus 4.7" } } });
    truth.asked.names = [(PLACES, places), (MODELS, models)].into();
}

/// The first Fonso leads a project and proposes, and the second one is in the same project.
struct Harbour {
    world: World,
    question: String,
    head: String,
    other: String,
}

impl Harbour {
    fn new(recorded: usize, change: impl FnOnce(&mut Truth)) -> Self {
        let mut world = World::new(2, 5);
        let [mut question, mut head, mut other] = [const { String::new() }; 3];
        world.change_truth(|truth| {
            truth.paints = true;
            head = truth.hire(0);
            // It's at another computer than the question.
            other = truth.hire(1);
            question = truth.ask(&head);
            for fonso in [&head, &other] {
                let project = json!({ "id": "project-reef" });
                truth.projects.insert(fonso.clone(), project);
            }
            let mut members = members(recorded);
            if recorded == 1 {
                members["hireDecision"]["agentId"] = other.as_str().into();
            } else {
                members["hireDecision"]["placement"]["reports_to"] = head.as_str().into();
            }
            truth.asked.proposals.insert(question.clone(), members);
            truth
                .asked
                .purposes
                .insert(other.clone(), "The signs along the harbour.".into());
            change(truth);
        });
        Self {
            world,
            question,
            head,
            other,
        }
    }

    fn opens(&mut self) {
        self.world.open_page(OpenPage::Question {
            question: self.question.as_str().into(),
            sender: None,
        });
    }

    fn page(&self) -> &Page {
        &self.world.screens.question.as_ref().expect("it's open").1
    }

    fn proposed(&self) -> Proposed {
        let proposal = self.page().proposal.as_ref().expect("a proposal");
        proposal.proposed.clone()
    }

    fn to_hire(&self) -> ToHire {
        match self.proposed() {
            Proposed::Hire(hire) => *hire,
            Proposed::Retire(_) => panic!("it hires"),
        }
    }

    fn to_retire(&self) -> ToRetire {
        match self.proposed() {
            Proposed::Retire(retire) => retire,
            Proposed::Hire(_) => panic!("it retires"),
        }
    }

    fn asked_for(&self, operation: &str) -> u32 {
        let looks = &self.world.tally.looks;
        looks.get(operation).copied().unwrap_or_default()
    }

    fn name(&self, fonso: &str) -> String {
        self.world.truth.fonsos[fonso].name.clone()
    }
}

#[test]
fn a_recorded_hire_gets_all_its_names_and_can_be_approved() {
    let mut harbour = Harbour::new(0, knows_all);
    harbour.world.open();
    harbour.world.run(MINUTE);
    harbour.opens();
    harbour.world.run(5 * SECOND);
    let hire = harbour.to_hire();
    assert_eq!(hire.can_hire, Ok(()), "{hire:?}");
    let name = |it: Option<phone_hiring::Named>| it.and_then(|it| it.name).map(|it| it.to_string());
    assert_eq!(name(hire.place).as_deref(), Some("Harbour walk"));
    assert_eq!(name(hire.reports_to), Some(harbour.name(&harbour.head)));
    assert_eq!(name(hire.runner).as_deref(), Some("OpenCode 2"));
    assert_eq!(name(hire.model).as_deref(), Some("Opus 4.7"));
    assert_eq!([PLACES, MODELS].map(|it| harbour.asked_for(it)), [1, 1]);

    // Another name is another page. Nobody is asked for it once more.
    let before = harbour.page().number;
    let head = harbour.head.clone();
    harbour.world.change_truth(|truth| {
        let its = truth.fonsos.get_mut(&head).expect("it's there");
        its.name = "Juniper".into();
        truth.names_changed += 1;
    });
    harbour.world.run(MINUTE);
    assert_eq!(
        name(harbour.to_hire().reports_to).as_deref(),
        Some("Juniper")
    );
    assert!(harbour.page().number > before);
    assert_eq!([PLACES, MODELS].map(|it| harbour.asked_for(it)), [1, 1]);
}

#[test]
fn a_recorded_retirement_shows_who_would_go() {
    let mut harbour = Harbour::new(1, knows_all);
    harbour.world.open();
    harbour.world.run(MINUTE);
    harbour.opens();
    harbour.world.run(30 * SECOND);
    let retire = harbour.to_retire();
    assert!(retire.can_retire && !retire.is_reading, "{retire:?}");
    assert_eq!(*retire.name, *harbour.name(&harbour.other));
    let at_work = &retire.at_work;
    assert_eq!(at_work.place.as_deref(), Some("Harbour walk"));
    assert_eq!(at_work.is_busy, Some(false));
    let purpose = at_work.purpose.as_ref().expect("its own computer says it");
    assert_eq!(purpose.as_str(), "The signs along the harbour.");
    assert_eq!(harbour.asked_for(DETAILS), 1);
    let face = retire.fonso.expect("the phone knows it").face;
    assert!(face.file.is_some(), "its picture was drawn for this page");
}

#[test]
fn what_a_computer_refuses_is_asked_for_again_when_the_person_wants_it() {
    let mut harbour = Harbour::new(0, |_| {});
    harbour.world.open();
    harbour.world.run(MINUTE);
    harbour.opens();
    harbour.world.run(MINUTE);
    let hire = harbour.to_hire();
    assert_eq!(hire.can_hire, Err(CannotHire::NotAllShown));
    assert_eq!(&*hire.place.expect("one").id, "project-reef");
    assert_eq!([PLACES, MODELS].map(|it| harbour.asked_for(it)), [1, 1]);
    harbour.world.change_truth(knows_all);
    let page = harbour.world.screens.question.as_ref().expect("open").0;
    let again = PageInput::Question(OnQuestion::TryNow);
    harbour.world.command(phone_core::Kind::OnPage(page, again));
    harbour.world.run(5 * SECOND);
    assert_eq!(harbour.to_hire().can_hire, Ok(()));

    // Nobody is asked for a page that isn't open.
    harbour.world.show(View::Home);
    let before = harbour.asked_for(PLACES);
    harbour.world.run(10 * MINUTE);
    assert_eq!(harbour.asked_for(PLACES), before);
}
