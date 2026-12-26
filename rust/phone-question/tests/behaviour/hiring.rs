//! A question in which a Fonso proposes to hire another one, or to retire one.

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_hiring::{CannotHire, Ended, Names, Proposal, ProposalPage, Proposed, ToHire};
use phone_question::*;
use phone_views::Face;
use serde_json::{Value, json};

use crate::support::{
    Phone, Random, SECOND, STUDIO, answer, listed, opening, raw, recorded, refused, sample,
    unknown, with,
};

const SAMPLES: &str = "../../phone-hiring/fixtures/hire-app-v1/samples.json";

/// Two recorded proposals: one hires, and one retires.
fn recorded_ones() -> [Value; 2] {
    let list = sample(SAMPLES)["ask-list-open-proposals"]["reply"]["result"].clone();
    [list[0].clone(), list[1].clone()].map(|mut record| {
        record["requestID"] = crate::support::ID.into();
        record["revision"] = 1.into();
        record
    })
}

fn hire() -> Value {
    recorded_ones()[0].clone()
}

fn names_with(head: &str) -> Event {
    Event::Names(Arc::new(all_names(head)))
}

/// The names of the one that hires and of the one that would be retired.
fn all_names(head: &str) -> Names {
    let fonsos = [("agent_00000002", head), ("agent_00000004", "Kestrel")];
    let fonsos = fonsos.map(|(id, name)| {
        let asker = Asker {
            fonso: id.into(),
            name: Some(name.into()),
            face: Face::default(),
        };
        (asker.fonso.clone(), asker)
    });
    Names {
        projects: [("project-reef".into(), "Harbour walk".into())].into(),
        heads: [("project-reef".into(), "agent_00000002".into())].into(),
        fonsos: fonsos.into(),
        ..Names::default()
    }
}

/// The page of a proposal, with all names there.
fn opens(record: &Value) -> Phone {
    let mut phone = Phone::at(record);
    phone.does(names_with("Juniper"));
    phone
}

fn proposal(page: &Page) -> &ProposalPage {
    page.proposal.as_ref().expect("a proposal")
}

fn to_hire(page: &Page) -> &ToHire {
    match &proposal(page).proposed {
        Proposed::Hire(hire) => hire,
        Proposed::Retire(_) => panic!("it hires"),
    }
}

#[test]
fn a_recorded_proposal_has_a_name_but_the_avatar_is_in_the_hire_request() {
    let record = hire();
    let decision = &record["hireDecision"];
    assert!(decision.get("avatar").is_none());
    assert!(decision.get("creature").is_none());
    assert_eq!(&*to_hire(opens(&record).page()).name, "proposed-alfonso");

    let requests = sample(SAMPLES);
    let avatar = &requests["catalog-workspace-head-install-pending"]["request"]["params"]["avatar"];
    assert!(avatar["genome"].is_string());
    assert!(avatar["type"].is_string());
    assert!(avatar["version"].is_number());
}

fn says_yes(phone: &mut Phone) -> &mut Phone {
    let page = phone.page().number;
    phone.does(Event::Approve { page })
}

fn says_no(phone: &mut Phone) -> &mut Phone {
    let page = phone.page().number;
    phone.does(Event::Decline { page })
}

/// The proposal after a yes, and what has come of it.
fn approved(record: Value, resolution: Option<&str>) -> Value {
    let mut record = with(record, &json!({ "answer": "Approve", "answeredAt": 5_000 }));
    if let Some(resolution) = resolution {
        record["resolution"] = resolution.into();
        record["hireDecision"]["resultAgentId"] = "agent_9".into();
    }
    record
}

#[test]
fn one_press_says_yes_and_names_the_version_on_the_page() {
    for record in recorded_ones() {
        let mut phone = opens(&record);
        assert_eq!(phone.page().can.send, Ok(()));
        assert_eq!(phone.page().armed, None);
        let (_, command) = says_yes(&mut phone).sent();
        let params: Value = serde_json::from_str(&command.params()).expect("it's JSON");
        assert_eq!(command.operation(), "ask.persist_answer");
        let expected = json!({
            "requestID": "ask-1", "expectedRevision": 1, "answer": "Approve", "answeredAt": phone.now.real,
        });
        assert_eq!(params, expected);
        // The second press finds the first one on its way.
        says_yes(&mut phone);
        says_no(&mut phone);
        assert_eq!(phone.actions, []);
        assert_eq!(*phone.state(), State::Sending);
    }
}

#[test]
fn a_no_takes_the_reply_along_and_the_recorded_one_is_ours() {
    let sample = sample(SAMPLES)["ask-decline-with-reply"].clone();
    let reply = sample["request"]["params"]["reply"]
        .as_str()
        .expect("a reply");
    let mut phone = opens(&hire());
    phone.types(Field::Reply, reply);
    let (tap, command) = says_no(&mut phone).sent();
    let params: Value = serde_json::from_str(&command.params()).expect("it's JSON");
    assert_eq!(
        (&params["answer"], &params["reply"]),
        (&json!("Decline"), &json!(reply.trim()))
    );

    let mut answered = sample["reply"]["result"]["request"].clone();
    answered["requestID"] = "ask-1".into();
    phone.ends(tap, recorded(&answered));
    assert_eq!(phone.page().notice, Some(Notice::AnswerSent));
    let reply = Some(reply.trim().into());
    assert_eq!(
        proposal(phone.page()).ended,
        Some(Ended::Declined { reply })
    );
    assert_eq!(phone.stored, None, "nothing is half written any more");
}

#[test]
fn a_yes_leaves_the_reply_where_it_is() {
    let mut phone = opens(&hire());
    phone.types(Field::Reply, "Not now.");
    let (tap, command) = says_yes(&mut phone).sent();
    assert!(!command.params().contains("Not now"));
    phone.ends(tap, TapEnd::NotSent(NotSent::Unreachable));
    assert_eq!(phone.text(&Field::Reply), "Not now.");
}

#[test]
fn a_reply_can_be_2000_characters_long() {
    let mut phone = opens(&hire());
    let Some(Answering::Proposal { reply_limit, .. }) = phone.page().answering else {
        panic!("the proposal has no reply field");
    };
    assert_eq!(reply_limit, 2_000);
    phone.types(Field::Reply, &"é".repeat(2_001));
    let is_too_long = |phone: &Phone| {
        matches!(
            phone.page().answering,
            Some(Answering::Proposal {
                reply_is_too_long: true,
                ..
            })
        )
    };
    assert!(is_too_long(&phone));
    assert_eq!(says_no(&mut phone).actions, []);
    phone.types(Field::Reply, &"é".repeat(2_000));
    assert!(!is_too_long(&phone));
    says_no(&mut phone).sent();
}

#[test]
fn without_the_names_nobody_can_say_yes() {
    let mut phone = Phone::at(&hire());
    assert_eq!(to_hire(phone.page()).can_hire, Err(CannotHire::NotAllShown));
    assert_eq!(says_yes(&mut phone).actions, []);
    let page = phone.page().number;
    // The names come while the finger comes down.
    phone
        .does(names_with("Juniper"))
        .does(Event::Approve { page });
    assert_eq!(phone.actions, []);
    says_yes(&mut phone).sent();
}

#[test]
fn a_page_that_waits_for_names_says_so_and_offers_nothing() {
    let told = |names: Names| Event::Names(Arc::new(names));
    let without = |is_reading| Names {
        projects: BTreeMap::new(),
        is_reading,
        ..all_names("Juniper")
    };
    let mut phone = Phone::at(&hire());
    phone.does(told(without(true)));
    let can = to_hire(phone.page()).can_hire;
    assert_eq!(can, Err(CannotHire::StillReading));
    assert_eq!(says_yes(&mut phone).actions, []);
    // Nobody could say it.
    phone.does(told(without(false)));
    let can = to_hire(phone.page()).can_hire;
    assert_eq!(can, Err(CannotHire::NotAllShown));
    assert_eq!(says_yes(&mut phone).actions, []);
    phone.does(names_with("Juniper"));
    says_yes(&mut phone).sent();
}

#[test]
fn a_mood_takes_nothing_from_a_yes() {
    let mut phone = opens(&recorded_ones()[1]);
    let seen = phone.page().number;
    let mut names = all_names("Juniper");
    let its = names.fonsos.get_mut(&"agent_00000004".into());
    its.expect("it's there").face.file = Some("asleep".into());
    phone.does(Event::Names(Arc::new(names)));
    assert!(phone.page().number > seen, "it's drawn anew");
    phone.does(Event::Approve { page: seen }).sent();
}

#[test]
fn a_yes_to_what_stood_there_before_isnt_sent() {
    let revised = with(
        hire(),
        &json!({ "revision": 2, "hireDecision": with(hire()["hireDecision"].clone(), &json!({ "name": "Kestrel" })) }),
    );
    let mut phone = opens(&hire());
    let seen = phone.page().number;
    phone.is_listed(&revised);
    phone.does(Event::Approve { page: seen });
    assert_eq!(
        (phone.actions.len(), phone.page().notice.clone()),
        (0, Some(Notice::Updated))
    );
    phone.does(Event::Decline { page: seen });
    assert_eq!(phone.actions, []);
    let (_, command) = says_yes(&mut phone).sent();
    assert!(matches!(command, Command::Answer { revision: 2, .. }));

    // The version is the same, but the head has another name now.
    let mut phone = opens(&hire());
    let seen = phone.page().number;
    phone
        .does(names_with("Tally"))
        .does(Event::Approve { page: seen });
    assert_eq!(
        (phone.actions.len(), phone.page().notice.clone()),
        (0, Some(Notice::Updated))
    );
}

#[test]
fn a_text_that_is_typed_makes_no_other_proposal() {
    let mut phone = opens(&hire());
    let seen = phone.page().number;
    phone.types(Field::Reply, "Not now.");
    phone.does(Event::Decline { page: seen }).sent();
}

#[test]
fn the_two_taps_of_other_questions_do_nothing_here() {
    let mut phone = opens(&hire());
    for _ in 0..3 {
        phone.taps_send();
        phone.passes(SECOND);
        phone.chooses("Approve");
    }
    assert_eq!((phone.actions.len(), phone.page().armed), (0, None));
    // And a yes does nothing on another question.
    let mut phone = Phone::at(&crate::support::plain(1));
    assert_eq!(says_yes(&mut phone).actions, []);
}

#[test]
fn after_a_yes_the_page_asks_until_it_can_say_what_has_come_of_it() {
    let mut phone = opens(&hire());
    let (tap, _) = says_yes(&mut phone).sent();
    let under_way = approved(hire(), None);
    phone.ends(tap, recorded(&under_way)).does(Event::NotListed);
    assert_eq!(proposal(phone.page()).ended, Some(Ended::UnderWay));
    phone.actions.clear();
    for pause in [5, 10, 20, 50, 50] {
        phone.waits(pause * SECOND - 1);
        assert_eq!(phone.actions, [], "{pause}");
        phone.waits(1).reads(Some(&under_way));
    }
    // In the back nobody is asked, and after the return at once.
    phone.does(Event::Back).waits(600 * SECOND);
    assert_eq!(phone.actions, []);
    phone
        .does(Event::Front)
        .reads(Some(&approved(hire(), Some("started"))));
    let fonso = Some("agent_9".into());
    assert_eq!(proposal(phone.page()).ended, Some(Ended::Hired { fonso }));
    phone.waits(3_600 * SECOND);
    assert_eq!(phone.actions, []);
}

#[test]
fn somebody_has_answered_on_another_device() {
    let mut phone = opens(&hire());
    phone.types(Field::Reply, "Not now.");
    let (tap, _) = says_no(&mut phone).sent();
    // The same word with another reply isn't ours.
    let mut theirs = with(hire(), &json!({ "answer": "Decline", "answeredAt": 5_000 }));
    theirs["hireDecision"]["reply"] = "Never.".into();
    phone.ends(tap, refused("conflict", Some(&theirs)));
    assert_eq!(phone.page().notice, Some(Notice::AlreadyAnswered));
    assert_eq!(
        proposal(phone.page()).ended,
        Some(Ended::Declined {
            reply: Some("Never.".into())
        })
    );
    let own: Vec<_> = phone
        .page()
        .own_words
        .iter()
        .map(|own| (own.what.clone(), &*own.text))
        .collect();
    assert_eq!(own, [(OwnWordsFor::Reply, "Not now.")]);
}

#[test]
fn a_reply_that_is_typed_outlives_the_app() {
    let mut phone = opens(&hire());
    phone.types(Field::Reply, "Not now.").waits(SECOND);
    phone.starts_again(Some(listed(STUDIO, &hire())));
    assert_eq!(phone.text(&Field::Reply), "Not now.");
}

#[test]
fn a_proposal_that_cant_be_read_can_only_be_read_as_a_question() {
    let strange = with(
        hire(),
        &json!({ "hireDecision": { "action": "promote", "name": "Wren" } }),
    );
    let mut phone = opens(&strange);
    assert_eq!(phone.page().proposal, None);
    assert_eq!(
        phone.page().answering,
        Some(Answering::Cannot(CannotAnswer::Hiring))
    );
    assert_eq!(says_yes(&mut phone).actions, []);
    assert_eq!(says_no(&mut phone).actions, []);
}

#[test]
fn a_proposal_takes_no_photos() {
    let phone = opens(&hire());
    assert_eq!(hire()["answerPhotos"], true, "although the service says so");
    assert_eq!(phone.page().answer_photos, None);
}

/// The computer, the Fonso that changes its proposal, and a second device.
struct World {
    random: Random,
    phone: Phone,
    /// The question as it is.
    truth: Value,
    /// Every version that there was.
    versions: BTreeMap<u64, Value>,
    /// The rows that are still on their way.
    rows: Vec<Value>,
    /// The pages that the person has had in front of them lately.
    seen: Vec<Page>,
    /// The page that the person has pressed on.
    pressed: Option<Page>,
    out: Vec<(TapId, Command)>,
    /// What this phone has sent.
    sent: Vec<(u64, bool)>,
    head: &'static str,
}

impl World {
    fn new(case: u64) -> Self {
        let mut random = Random::new(case);
        let truth = recorded_ones()[random.below(2)].clone();
        let mut phone = Phone::opens(opening(Some(listed(STUDIO, &truth))));
        phone.does(names_with("Juniper"));
        let seen = vec![phone.page().clone()];
        Self {
            random,
            phone,
            versions: [(1, truth.clone())].into(),
            truth,
            rows: Vec::new(),
            seen,
            pressed: None,
            out: Vec::new(),
            sent: Vec::new(),
            head: "Juniper",
        }
    }

    fn revision(&self) -> u64 {
        self.truth["revision"].as_u64().expect("a revision")
    }

    fn is_open(&self) -> bool {
        self.truth.get("answeredAt").is_none()
    }

    fn is_now(&mut self, truth: Value) {
        self.truth = truth;
        self.rows.push(self.truth.clone());
    }

    fn does(&mut self, event: Event) {
        self.phone.does(event);
        for action in std::mem::take(&mut self.phone.actions) {
            match action {
                Action::Send { tap, command, .. } => self.sends(tap, command),
                action => self.phone.actions.push(action),
            }
        }
        let page = self.phone.page().clone();
        self.is_true(&page);
        self.seen.push(page);
        if self.seen.len() > 3 {
            self.seen.remove(0);
        }
    }

    /// What goes out is what stood on the page under the finger.
    fn sends(&mut self, tap: TapId, command: Command) {
        let Command::Answer {
            revision,
            answer: Answer::Proposal { yes, .. },
            ..
        } = &command
        else {
            panic!("{command:?}");
        };
        let page = self.pressed.take().expect("somebody has pressed");
        let sent = Proposal::read(&self.versions[revision]).expect("a proposal");
        let Event::Names(names) = names_with(self.head) else {
            unreachable!();
        };
        let shown = proposal(&page);
        if *yes {
            assert_eq!(*shown, sent.page(&names), "it wasn't on the page");
            match &shown.proposed {
                Proposed::Hire(hire) => assert_eq!(hire.can_hire, Ok(())),
                Proposed::Retire(retire) => assert!(retire.can_retire),
            }
        }
        self.sent.push((*revision, *yes));
        self.out.push((tap, command));
    }

    fn is_true(&self, page: &Page) {
        let Some(shown) = &page.proposal else {
            return;
        };
        if let Some(Ended::Hired { fonso: Some(_) }) = &shown.ended {
            assert_eq!(self.truth["resolution"], "started", "nobody was hired");
        }
        if page.notice == Some(Notice::AnswerSent) {
            let answer = &self.truth["answer"];
            let is_ours = self
                .sent
                .iter()
                .any(|(_, yes)| answer == if *yes { "Approve" } else { "Decline" });
            assert!(is_ours, "{answer} isn't ours");
        }
    }

    /// The computer gets an answer, from here or from the other device.
    fn answers(&mut self, revision: u64, yes: bool, reply: Option<&str>) -> TapEnd {
        if !self.is_open() {
            let is_same = self.truth["answer"] == if yes { "Approve" } else { "Decline" }
                && self.truth["hireDecision"]["reply"].as_str() == reply;
            return match is_same {
                true => recorded(&self.truth),
                false => refused("conflict", Some(&self.truth)),
            };
        }
        if revision != self.revision() {
            return refused("ask_revised", Some(&self.truth));
        }
        let word = if yes { "Approve" } else { "Decline" };
        let mut next = with(
            self.truth.clone(),
            &json!({ "answer": word, "answeredAt": 5_000 }),
        );
        if let Some(reply) = reply {
            next["hireDecision"]["reply"] = reply.into();
        }
        self.is_now(next);
        recorded(&self.truth)
    }

    fn one_ends(&mut self) {
        if self.out.is_empty() {
            return;
        }
        let (tap, command) = self.out.remove(0);
        let Command::Answer {
            revision,
            answer: Answer::Proposal { yes, reply },
            ..
        } = command
        else {
            unreachable!("nothing else goes out");
        };
        let end = match self.random.below(5) {
            0 => TapEnd::NotSent(NotSent::Unreachable),
            1 => unknown(None),
            2 => {
                self.answers(revision, yes, reply.as_deref());
                unknown(None)
            }
            _ => self.answers(revision, yes, reply.as_deref()),
        };
        self.does(Event::Ended(tap, end));
    }

    fn reads(&mut self) {
        let is_reading = |action: &Action| matches!(action, Action::Read { .. });
        if let Some(place) = self.phone.actions.iter().position(is_reading)
            && let Action::Read { reading, .. } = self.phone.actions.remove(place)
        {
            let end = match self.random.once_in(5) {
                true => ReadEnd::Failed,
                false => answer(Some(&self.truth)),
            };
            self.does(Event::Read(reading, end));
        }
    }

    fn row_comes(&mut self) {
        if !self.rows.is_empty() {
            let row = self.rows.remove(0);
            self.does(match row.get("answeredAt") {
                None => Event::Listed(Listed {
                    computer: STUDIO.into(),
                    record: raw(&row),
                    moving: false,
                }),
                Some(_) => Event::NotListed,
            });
        }
    }

    /// The Fonso changes what it proposes, sometimes into something that this phone can't show.
    fn proposes_anew(&mut self) {
        if !self.is_open() {
            return;
        }
        let revision = self.revision() + 1;
        let mut next = with(self.truth.clone(), &json!({ "revision": revision }));
        let decision = &mut next["hireDecision"];
        match self.random.below(4) {
            0 => decision["name"] = self.random.one_of(&["Kestrel", "Dunlin", "Wren"]).into(),
            1 => decision["purpose"] = self.random.one_of(&["The signs.", "The boats."]).into(),
            2 => decision["salary"] = 3.into(),
            _ => drop(
                decision
                    .as_object_mut()
                    .expect("an object")
                    .remove("salary"),
            ),
        }
        self.versions.insert(revision, next.clone());
        self.is_now(next);
    }

    /// The finger comes down on a page that the person has seen a moment ago.
    fn presses(&mut self) {
        let page = self.random.below(self.seen.len());
        let page = self.seen[page].clone();
        let number = page.number;
        self.pressed = Some(page);
        let is_no = self.random.once_in(3);
        self.does(match is_no {
            false => Event::Approve { page: number },
            true => Event::Decline { page: number },
        });
        self.pressed = None;
    }

    fn step(&mut self) {
        match self.random.below(16) {
            0 | 1 => self.presses(),
            2..=4 => self.one_ends(),
            5..=7 => self.row_comes(),
            8 | 9 => self.reads(),
            10 => self.proposes_anew(),
            11 if self.random.once_in(8) => {
                let (revision, yes) = (self.revision(), self.random.once_in(2));
                self.answers(revision, yes, None);
            }
            12 => {
                let reply = self.random.one_of(&["Not now.", "Later.", ""]);
                if let Some(Answering::Proposal { reply: field, .. }) = &self.phone.page().answering
                {
                    let number = field.number;
                    self.does(Event::Typed {
                        field: Field::Reply,
                        number,
                        text: reply.into(),
                    });
                }
            }
            13 if self.random.once_in(4) => {
                self.head = self.random.one_of(&["Juniper", "Tally"]);
                self.does(names_with(self.head));
            }
            14 if self.truth["answer"] == "Approve" && self.truth.get("resolution").is_none() => {
                let is_hire = self.truth["hireDecision"]["action"] == "hire";
                let ends: &[&str] = if is_hire {
                    &["started", "start_failed"]
                } else {
                    &["retired", "store_error"]
                };
                let end = self.random.one_of(ends);
                self.truth = approved(self.truth.clone(), Some(end));
            }
            _ => {
                let end = self.phone.now.steady + self.random.below(20_000) as i64;
                while let Some(at) = self.phone.question.wake_at().filter(|at| *at <= end) {
                    self.phone.passes(at - self.phone.now.steady);
                    self.does(Event::Tick);
                }
                self.phone.passes(end - self.phone.now.steady);
            }
        }
    }

    /// Whatever has happened, in the end the page shows what the computer has.
    fn ends_well(&mut self) {
        if self.is_open() {
            let revision = self.revision();
            self.answers(revision, true, None);
        }
        if self.truth["answer"] == "Approve" && self.truth.get("resolution").is_none() {
            self.truth = approved(self.truth.clone(), Some("started"));
        }
        for _ in 0..200 {
            while !self.rows.is_empty() {
                self.row_comes();
            }
            self.one_ends();
            self.reads();
            if let Some(at) = self.phone.question.wake_at() {
                self.phone.passes(at - self.phone.now.steady);
                self.does(Event::Tick);
            }
        }
        let ended = proposal(self.phone.page()).ended.clone();
        let Event::Names(names) = names_with(self.head) else {
            unreachable!();
        };
        let truth = Proposal::read(&self.truth)
            .expect("a proposal")
            .page(&names);
        assert_eq!(ended, truth.ended);
        assert!(ended.is_some_and(|ended| ended != Ended::UnderWay));
        assert!(
            matches!(self.phone.state(), State::Settled(_)),
            "{:?}",
            self.phone.state()
        );
    }
}

#[test]
fn nobody_says_yes_to_something_that_wasnt_on_the_page() {
    let mut sent = [0, 0];
    for case in 0..3_000 {
        let mut world = World::new(case);
        for _ in 0..150 {
            world.step();
        }
        world.ends_well();
        for (_, yes) in &world.sent {
            sent[usize::from(*yes)] += 1;
        }
    }
    assert!(sent.iter().all(|times| *times > 500), "{sent:?}");
}
