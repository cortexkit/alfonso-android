//! The folders of a computer and their approvals, in the toy world.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use phone_all::{Folders, FoldersPage, OnFolders};
use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{Call, Computer, ComputerKey, Facts, Offer};
use phone_folders::{Kind, Part, PathStep, Row, SheetState, State, TappedState, Trouble};
use serde_json::{Value, json};

/// Every toy list has the form of this sample.
const LISTS: &str = include_str!("../../../phone-folders/fixtures/projects-place-v1.16/list.json");
/// And every answer to a toy approval has the form of one in here.
const APPROVALS: &str =
    include_str!("../../../phone-folders/fixtures/projects-place-v1.16/approve-confirmed.json");

#[derive(Clone, Debug)]
struct Place {
    kind: Kind,
    /// A number that no other folder has. Its workspace or project and its registration are named by it.
    number: usize,
    name: String,
    path: String,
    is_approved: bool,
}

impl Place {
    fn owner(&self) -> String {
        match self.kind {
            Kind::Workspace => format!("wk-{}", self.number),
            Kind::Project => format!("pj-{}", self.number),
        }
    }

    fn registration(&self) -> String {
        match self.kind {
            Kind::Workspace => format!("unix:1:{}", self.number),
            Kind::Project => format!("{:032x}", self.number),
        }
    }
}

/// The answers of the samples, to be filled in.
struct Samples {
    list: Value,
    workspace: Value,
    project: Value,
    workspace_approved: Value,
    project_approved: Value,
}

impl Samples {
    fn new() -> Self {
        let cases = |text| serde_json::from_str::<Vec<Value>>(text).expect("it's a list of cases");
        let lists = cases(LISTS);
        let mut list = lists[0]["reply"].clone();
        let approvals = cases(APPROVALS);
        let approved = |name: &str| {
            let case = approvals.iter().find(|its| its["case"] == name);
            case.expect("there is such a case")["reply"].clone()
        };
        Self {
            workspace: list["result"]["workspaces"][0].take(),
            project: list["result"]["projects"][0].take(),
            list,
            workspace_approved: approved("workspace-checked-match-phone"),
            project_approved: approved("root-checked-match-phone"),
        }
    }

    fn list(&self, places: &[Place]) -> Value {
        let of = |kind| {
            let places = places.iter().filter(move |its| its.kind == kind);
            places.map(|its| self.entry(its)).collect::<Vec<Value>>()
        };
        let mut list = self.list.clone();
        list["result"]["workspaces"] = json!(of(Kind::Workspace));
        list["result"]["projects"] = json!(of(Kind::Project));
        list
    }

    fn entry(&self, place: &Place) -> Value {
        let state = if place.is_approved {
            "approved"
        } else {
            "unapproved"
        };
        let mut entry = match place.kind {
            Kind::Workspace => self.workspace.clone(),
            Kind::Project => self.project.clone(),
        };
        entry["name"] = json!(place.name);
        match place.kind {
            Kind::Workspace => {
                entry["workspaceId"] = json!(place.owner());
                entry["root"] = json!(place.path);
                entry["fileId"] = json!(place.registration());
                entry["approval"]["state"] = json!(state);
            }
            Kind::Project => {
                entry["projectId"] = json!(place.owner());
                entry["roots"] = json!([place.path]);
                let record = &mut entry["rootRecords"][0];
                record["root"] = json!(place.path);
                record["registrationEpoch"] = json!(place.registration());
                record["approval"]["state"] = json!(state);
            }
        }
        entry
    }

    fn approved(&self, place: &Place) -> Value {
        let mut answer = match place.kind {
            Kind::Workspace => self.workspace_approved.clone(),
            Kind::Project => self.project_approved.clone(),
        };
        let its = &mut answer["result"];
        match place.kind {
            Kind::Workspace => {
                its["workspaceId"] = json!(place.owner());
                its["root"] = json!(place.path);
            }
            Kind::Project => {
                its["canonicalRoot"] = json!(place.path);
                its["registrationEpoch"] = json!(place.registration());
            }
        }
        answer
    }
}

/// Which folder somebody means: on which computer, whose, and where.
type Meant = (ComputerKey, Kind, String);

/// What has happened in any of the lives. A world in which something never happens proves nothing about it.
type Reached = Rc<RefCell<BTreeMap<String, usize>>>;

/// What the computers have. The first of them is older, and refuses the path of a workspace's folder.
struct Computers {
    samples: Samples,
    places: BTreeMap<ComputerKey, Vec<Place>>,
    last: usize,
    /// For which folders the person has said yes on a sheet.
    wished: BTreeSet<Meant>,
    wrong: Option<String>,
    reached: Reached,
}

fn key(number: usize) -> ComputerKey {
    format!("{number:064x}").into()
}

fn words(parts: &[Part]) -> String {
    let one = |part: &Part| match part {
        Part::Words(words) => words.clone(),
        Part::Code(code) => format!("[{code}]"),
        Part::Lookalike(text) => text.clone(),
    };
    parts.iter().map(one).collect()
}

fn path(steps: &[PathStep]) -> String {
    steps.iter().map(|step| words(&step.parts)).collect()
}

fn rows(page: &FoldersPage) -> impl Iterator<Item = (Kind, &Row)> {
    let workspaces = page.its.workspaces.iter();
    let projects = page.its.projects.iter();
    let workspaces = workspaces.map(|row| (Kind::Workspace, row));
    workspaces.chain(projects.map(|row| (Kind::Project, row)))
}

impl Computers {
    fn new(dice: &mut Dice, reached: &Reached) -> Self {
        let mut computers = Self {
            samples: Samples::new(),
            places: BTreeMap::new(),
            last: 0,
            wished: BTreeSet::new(),
            wrong: None,
            reached: reached.clone(),
        };
        for _ in 0..10 {
            computers.moves(dice);
        }
        computers
    }

    fn reaches(&self, what: String) {
        *self.reached.borrow_mut().entry(what).or_default() += 1;
    }

    fn of(&self, computer: &ComputerKey) -> &[Place] {
        self.places
            .get(computer)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }
}

impl Toy for Computers {
    type Feature = Folders;

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<ComputerKey> {
        // An approval takes several steps, so they mostly stay on the page that they have.
        if !dice.once_in(4) {
            return None;
        }
        let approves = |its: &&Computer| {
            let its = its.offers.of("entorhinal", "approve_root_confirmed");
            its == Offer::Yes
        };
        let all: Vec<&Computer> = facts.computers.iter().collect();
        let able: Vec<&Computer> = all.iter().copied().filter(approves).collect();
        // And mostly they go where they can do something.
        let from = match able.is_empty() || dice.once_in(4) {
            true => &all,
            false => &able,
        };
        Some(dice.one_of(from)?.key.clone())
    }

    fn does(&mut self, page: &FoldersPage, dice: &mut Dice) -> Option<OnFolders> {
        if let Some(sheet) = &page.its.sheet {
            if dice.once_in(5) {
                return Some(OnFolders::Dismiss);
            }
            if sheet.state == SheetState::Ready {
                let folder = (page.its.computer.clone(), sheet.kind, path(&sheet.path));
                self.wished.insert(folder);
                return Some(OnFolders::Approve(sheet.id));
            }
            return None;
        }
        if dice.once_in(6) {
            return Some(OnFolders::Look);
        }
        let rows = rows(page).map(|(_, row)| row);
        // Mostly one that has the button.
        let is_any = dice.once_in(5);
        let rows: Vec<&Row> = rows
            .filter(|row| is_any || row.state == State::ToApprove)
            .collect();
        Some(OnFolders::Press(dice.one_of(&rows)?.key.clone()))
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        if (call.operation, call.params.as_str()) != ("enumerate", "{}") {
            self.wrong = Some(format!("{} with {}", call.operation, call.params));
        }
        let list = self.samples.list(self.of(computer));
        Said::Body(list.to_string().into())
    }

    fn frame(&mut self, _: &ComputerKey, _: &Call) -> Option<Vec<u8>> {
        None
    }

    fn changes(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let mut params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let params = params.as_object_mut().expect("they have members");
        let mut take = |name: &str| {
            let value = params.remove(name)?;
            Some(value.as_str().expect("it's a text").to_owned())
        };
        let (kind, owner, path, registration) = match call.operation {
            "approve_root_confirmed" => {
                let number = take("expected_registration_epoch");
                (Kind::Project, None, take("root"), number)
            }
            _ => {
                let (id, file) = (take("workspaceId"), take("expected_file_id"));
                (Kind::Workspace, id, take("expected_root"), file)
            }
        };
        let is_older = *computer == key(1);
        if !params.is_empty() || (is_older && kind == Kind::Workspace && path.is_some()) {
            self.reaches("a path that it doesn't take".to_owned());
            return Said::Refused("invalid_params");
        }
        let places = self.places.entry(computer.clone()).or_default();
        let place = places.iter_mut().find(|its| {
            its.kind == kind
                && registration.as_ref() == Some(&its.registration())
                && owner.as_ref().is_none_or(|owner| *owner == its.owner())
                && path.as_ref().is_none_or(|path| *path == its.path)
        });
        let Some(place) = place else {
            return Said::Refused("operator_approval_stale");
        };
        place.is_approved = true;
        let names_path = path.is_some();
        let folder = (computer.clone(), kind, place.path.clone());
        if !self.wished.contains(&folder) {
            self.wrong = Some(format!("nobody has approved {folder:?}"));
        }
        let answer = self.samples.approved(place).to_string();
        self.reaches(format!("{kind:?} with its path: {names_path}"));
        Said::Body(answer.into())
    }

    fn moves(&mut self, dice: &mut Dice) {
        self.last += 1;
        let number = self.last;
        let places = self.places.entry(key(dice.below(3) + 1)).or_default();
        let what = dice.below(5);
        let count = places.len();
        if what > 2 && count > 0 {
            let at = dice.below(count);
            match what {
                3 => drop(places.remove(at)),
                _ => {
                    let its = &mut places[at];
                    its.is_approved = !its.is_approved;
                }
            }
            return;
        }
        // Few paths, so that a folder is registered again where another one was.
        let kind = [Kind::Workspace, Kind::Project][dice.below(2)];
        let path = format!("/work/{}", dice.below(4));
        places.retain(|its| (its.kind, &its.path) != (kind, &path));
        places.push(Place {
            kind,
            number,
            name: format!("Garden {}", number % 3),
            path,
            is_approved: dice.once_in(3),
        });
    }

    fn holds(&self, page: Option<&FoldersPage>, _: &Facts) -> Result<(), String> {
        if let Some(wrong) = &self.wrong {
            return Err(wrong.clone());
        }
        let Some(page) = page else { return Ok(()) };
        for row in rows(page).map(|(_, row)| row) {
            self.reaches(format!("{:?}", row.state));
        }
        for its in &page.its.tapped {
            self.reaches(format!("tapped {:?}", its.state));
        }
        if let Some(sheet) = &page.its.sheet {
            self.reaches(format!("sheet {:?}", sheet.state));
        }
        if page.is_starting {
            self.reaches("starting".to_owned());
        }
        let mut keys: Vec<_> = rows(page).map(|(_, row)| &row.key).collect();
        let count = keys.len();
        keys.sort();
        keys.dedup();
        match keys.len() == count {
            true => Ok(()),
            false => Err("two rows have the same key".to_owned()),
        }
    }

    fn is_right(
        &self,
        computer: &ComputerKey,
        page: &FoldersPage,
        facts: &Facts,
    ) -> Result<(), String> {
        let Some(its) = facts.computer_with_key(computer) else {
            return Err("the computer isn't paired any more, and its page is open".to_owned());
        };
        let here = (&page.on, page.is_starting, &page.its.computer);
        if here != (&its.name, false, computer) {
            return Err(format!("{here:?} isn't {its:?}"));
        }
        if page.its.is_reading {
            return Err("it's still reading".to_owned());
        }
        match page.its.trouble {
            None => {}
            // The page says that it couldn't be read, and has a button for that.
            Some(Trouble::NoAnswer) => return Ok(()),
            Some(trouble) => return Err(format!("{trouble:?}")),
        }
        let places = self.of(computer);
        let mut there: Vec<_> = places
            .iter()
            .map(|its| {
                let state = match its.is_approved {
                    true => State::Approved,
                    false => State::ToApprove,
                };
                (its.kind, its.name.clone(), its.path.clone(), state)
            })
            .collect();
        // The workspaces stand first, each kind in the order of the computer.
        there.sort_by_key(|its| its.0);
        let shown =
            rows(page).map(|(kind, row)| (kind, words(&row.name), path(&row.path), row.state));
        let shown: Vec<_> = shown.collect();
        if shown != there {
            return Err(format!("{there:?} are there, and the page has {shown:?}"));
        }
        if page.its.nothing != there.is_empty() || page.its.unreadable != 0 {
            return Err("it counts wrongly".to_owned());
        }
        let mut tapped = page.its.tapped.iter();
        if tapped.any(|its| !matches!(its.state, TappedState::Ended(_))) {
            return Err("an approval never ends".to_owned());
        }
        let Some(sheet) = &page.its.sheet else {
            return Ok(());
        };
        let mut waiting = there.iter().filter(|its| its.3 == State::ToApprove);
        let its = (sheet.kind, words(&sheet.name), path(&sheet.path));
        let is_there =
            waiting.any(|(kind, name, path, _)| (*kind, name, path) == (its.0, &its.1, &its.2));
        match sheet.state {
            // The folder on it can be another one at the same place by now.
            SheetState::Changed => Ok(()),
            SheetState::Ready if is_there => Ok(()),
            state => Err(format!("a sheet for {its:?} is {state:?}")),
        }
    }
}

#[test]
fn folders_keep_every_promise() {
    run(|dice| Computers::new(dice, &Reached::default()), 0..1_000);
}

/// Sessions with everything offered are rare in the toy world, so it takes many lives until each of these has happened. A world in which
/// something never happens proves nothing about it.
#[test]
#[ignore = "it takes minutes"]
fn folders_do_so_in_many_lives() {
    let reached = Reached::default();
    run(|dice| Computers::new(dice, &reached), 0..200_000);
    let reached = reached.borrow();
    let expected = [
        "starting",
        "Approved",
        "ToApprove",
        "Waiting",
        "Reading",
        "NotNow(Away)",
        "NotNow(NotOffered)",
        "sheet Reading",
        "sheet Ready",
        "sheet NotRead",
        "sheet Changed",
        "tapped Ended(Changed)",
        "a path that it doesn't take",
        "Workspace with its path: true",
        "Workspace with its path: false",
        "Project with its path: true",
    ];
    let never: Vec<_> = expected
        .iter()
        .filter(|its| !reached.contains_key(**its))
        .collect();
    assert!(never.is_empty(), "never seen: {never:?} in {reached:?}");
}
