//! What this phone may use on a computer, in the toy world.

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_all::{OnReach, OpenReach, Reach, ReachAt, ReachPage};
use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{Call, ComputerKey, Facts};
use phone_reach::{
    Because, GroupPage, GroupRow, Is, READ, ServicePage, ServiceRow, Stands, Thing, Title, Trouble,
    WATCH,
};
use serde_json::{Value, json};

/// Every toy service is the one of this sample, with other names and states.
const SAMPLE: &str = include_str!("../../../phone-reach/fixtures/made-up/read.json");

const SERVICES: [&str; 3] = ["notes", "board", "mail"];
const GROUP: &str = "writing";

/// A service with one thing in a group and one in none.
#[derive(Clone)]
struct Service {
    writes: bool,
    /// `None` when that thing isn't there because the service doesn't run.
    searches: Option<bool>,
}

impl Service {
    /// The words for the group, for the thing in no group, and for all of it.
    fn words(&self) -> [&'static str; 3] {
        let word = |is_on| if is_on { "on" } else { "off" };
        let searches = self.searches.map_or("unavailable", word);
        let all = match (self.writes, self.searches) {
            (true, Some(true)) => "on",
            (false, None | Some(false)) => "off",
            _ => "mixed",
        };
        [word(self.writes), searches, all]
    }

    fn body(&self, id: &str, sample: &Value) -> Value {
        let [writes, searches, all] = self.words();
        let mut body = sample.clone();
        (body["module"], body["display_name"]) = (json!(id), json!(title_of(id)));
        body["state"] = json!(all);
        let group = &mut body["groups"][0];
        (group["state"], group["operations"][0]["state"]) = (json!(writes), json!(writes));
        let thing = &mut body["operations"][0];
        thing["state"] = json!(searches);
        if self.searches.is_none() {
            thing["reason"] = json!("module_not_running");
        }
        body
    }

    fn row(&self, id: &str) -> ServiceRow {
        ServiceRow {
            id: id.into(),
            title: words(&title_of(id)),
            stands: Some(match self.words()[2] {
                "on" => Stands::AllOn,
                "off" => Stands::Off,
                _ => Stands::SomeOn,
            }),
        }
    }

    fn groups(&self) -> Arc<[GroupRow]> {
        let row = GroupRow {
            id: GROUP.into(),
            title: words("Write notes"),
            detail: Some("Make changes to notes on this computer.".into()),
            stands: Some(match self.writes {
                true => Stands::AllOn,
                false => Stands::Off,
            }),
        };
        [row].into()
    }

    fn in_group(&self) -> Arc<[Thing]> {
        let thing = Thing {
            id: "tool write".into(),
            title: Title::Code("write".into()),
            detail: None,
            is: is_on(self.writes),
        };
        [thing].into()
    }

    fn in_no_group(&self, id: &str) -> Arc<[Thing]> {
        let is_gone = || Is::NotThere(Because::NotRunning(words(&title_of(id))));
        let thing = Thing {
            id: "tool search".into(),
            title: words("Search notes"),
            detail: None,
            is: self.searches.map_or_else(is_gone, is_on),
        };
        [thing].into()
    }
}

fn is_on(is_on: bool) -> Is {
    if is_on { Is::On } else { Is::Off }
}

fn title_of(id: &str) -> String {
    format!("The {id}")
}

fn words(text: &str) -> Title {
    Title::Words(text.into())
}

/// What each computer has, and what is wrong with a call that has come.
struct Computers {
    sample: Value,
    services: BTreeMap<ComputerKey, BTreeMap<String, Service>>,
    wrong: Option<String>,
}

impl Computers {
    fn new(dice: &mut Dice) -> Self {
        let sample: Value = serde_json::from_str(SAMPLE).expect("it's JSON");
        let mut computers = Self {
            sample: sample["cases"][0]["body"]["modules"][0].clone(),
            services: BTreeMap::new(),
            wrong: None,
        };
        for _ in 0..6 {
            computers.moves(dice);
        }
        computers
    }

    fn body(&self, computer: &ComputerKey) -> Vec<u8> {
        let services = self.services.get(computer).into_iter().flatten();
        let services = services.map(|(id, its)| its.body(id, &self.sample));
        let body = json!({ "modules": services.collect::<Vec<_>>() });
        body.to_string().into()
    }

    fn looks_at(&mut self, call: &Call, operation: &str) {
        if (call.operation, call.params.as_str()) != (operation, "{}") {
            self.wrong = Some(format!("{} with {}", call.operation, call.params));
        }
    }
}

fn anywhere(dice: &mut Dice) -> ReachAt {
    // One of the ids is of a service that no computer has.
    let ids = ["notes", "board", "mail", "nothing"];
    let id: Arc<str> = ids[dice.below(ids.len())].into();
    match dice.below(3) {
        0 => ReachAt::Services,
        1 => ReachAt::Service(id),
        _ => ReachAt::Group(id, GROUP.into()),
    }
}

impl Toy for Computers {
    type Feature = Reach;

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<OpenReach> {
        let computer = dice.one_of(&facts.computers)?.key.clone();
        let at = anywhere(dice);
        Some(OpenReach { computer, at })
    }

    fn does(&mut self, _: &ReachPage, dice: &mut Dice) -> Option<OnReach> {
        Some(match dice.once_in(4) {
            true => OnReach::Look,
            false => OnReach::GoTo(anywhere(dice)),
        })
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        self.looks_at(call, READ);
        Said::Body(self.body(computer))
    }

    /// A notice has the whole answer in it, as in the samples.
    fn frame(&mut self, computer: &ComputerKey, call: &Call) -> Option<Vec<u8>> {
        self.looks_at(call, WATCH);
        Some(self.body(computer))
    }

    fn changes(&mut self, _: &ComputerKey, call: &Call) -> Said {
        self.wrong = Some(format!("{} changes something", call.operation));
        Said::Refused("fed_not_exposed")
    }

    fn moves(&mut self, dice: &mut Dice) {
        let computer = format!("{:064x}", dice.below(3) + 1);
        let its = self.services.entry(computer.as_str().into()).or_default();
        let id = SERVICES[dice.below(SERVICES.len())];
        if dice.once_in(4) {
            its.remove(id);
            return;
        }
        let service = Service {
            writes: dice.once_in(2),
            searches: [None, Some(true), Some(false)][dice.below(3)],
        };
        its.insert(id.to_owned(), service);
    }

    fn holds(&self, page: Option<&ReachPage>, _: &Facts) -> Result<(), String> {
        if let Some(wrong) = &self.wrong {
            return Err(wrong.clone());
        }
        let Some(page) = page else { return Ok(()) };
        let trouble = page.its.reading.trouble;
        match page.is_starting && !matches!(trouble, Some(Trouble::NotOffered)) {
            true => Err(format!(
                "its services are starting, and it says {trouble:?}"
            )),
            false => Ok(()),
        }
    }

    fn is_right(&self, open: &OpenReach, page: &ReachPage, facts: &Facts) -> Result<(), String> {
        let Some(computer) = facts.computer_with_key(&open.computer) else {
            return Err("the computer isn't paired any more, and its page is open".to_owned());
        };
        let reading = page.its.reading;
        let couldnt = reading.trouble == Some(Trouble::NoAnswer);
        if reading.is_under_way || (reading.trouble.is_some() && !couldnt) {
            return Err(format!("it's still reading: {reading:?}"));
        }
        let here = (&page.on, page.is_starting, &page.its.computer);
        if here != (&computer.name, false, &open.computer) {
            return Err(format!("{here:?} isn't {computer:?}"));
        }
        let its = BTreeMap::new();
        let its = self.services.get(&open.computer).unwrap_or(&its);
        // A computer that nobody could ask since the page was opened has said nothing. Everything else is as it was said.
        let was_heard = match &page.its.services {
            Some(rows) => {
                let there = its.iter().map(|(id, its)| its.row(id));
                let there: Vec<ServiceRow> = there.collect();
                if rows[..] != there[..] {
                    return Err(format!("{there:?} are there, and the page has {rows:?}"));
                }
                true
            }
            None if couldnt => false,
            None => return Err("it says nothing and why not".to_owned()),
        };
        let (service, group) = match &page.at {
            ReachAt::Services => (None, None),
            ReachAt::Service(id) => (Some(id), None),
            ReachAt::Group(id, group) => (Some(id), Some(group)),
        };
        let is_there = |id: &Arc<str>| its.get(&**id).filter(|_| was_heard);
        // The page of something that has gone keeps the title that it had, if there was one.
        let title = |id: &Arc<str>, title: Title, shown: &Option<Title>| match is_there(id) {
            Some(_) => Some(title),
            None => shown.clone().filter(|shown| *shown == title),
        };
        let expected = service.map(|id| ServicePage {
            title: title(
                id,
                words(&title_of(id)),
                &page.service.as_ref().and_then(|its| its.title.clone()),
            ),
            is_gone: was_heard && is_there(id).is_none(),
            groups: is_there(id).map(Service::groups).unwrap_or_default(),
            things: (is_there(id).map(|its| its.in_no_group(id))).unwrap_or_default(),
            reading,
        });
        if page.service.as_deref() != expected.as_ref() {
            return Err(format!("{:?} isn't {expected:?}", page.service));
        }
        let expected = service.zip(group).map(|(id, _)| GroupPage {
            title: title(
                id,
                words("Write notes"),
                &page.group.as_ref().and_then(|its| its.title.clone()),
            ),
            is_gone: was_heard && is_there(id).is_none(),
            things: is_there(id).map(Service::in_group).unwrap_or_default(),
            reading,
        });
        match page.group.as_deref() == expected.as_ref() {
            true => Ok(()),
            false => Err(format!("{:?} isn't {expected:?}", page.group)),
        }
    }
}

#[test]
fn reach_keeps_every_promise() {
    run(Computers::new, 0..1_000);
}

#[test]
#[ignore = "it takes minutes"]
fn reach_does_so_in_many_lives() {
    run(Computers::new, 0..200_000);
}
