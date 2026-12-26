//! Two or three computers whose sign-ins come, change and go, with copies, keys that they share and conflicts, with lists
//! and answers that come late or never, and with a person who taps on pages that may be old.
//!
//! The test keeps the truth on each computer, and what the phone was told, as the JSON that was sent. After each step it
//! compares the pages with that, by rules of its own. Every call is held against the row that was on the screen when the
//! person tapped.

use std::collections::{BTreeMap, BTreeSet};

use crate::support::*;

const IDS: [&str; 5] = ["a", "b", "k", "l", "m"];

/// The truth on one computer.
#[derive(Default)]
struct World {
    rows: BTreeMap<String, Value>,
    /// This one of its rows can't be read by the phone.
    broken: Option<String>,
    /// What somebody has replaced or deleted here since it was kept.
    let_go: BTreeSet<String>,
    is_silent: bool,
    /// Under which trust the prices stand, and which edition of them. Zero is withdrawn.
    trust: usize,
    edition: i64,
}

impl World {
    fn list(&self) -> Vec<u8> {
        let sent = |(id, row): (&String, &Value)| {
            if self.broken.as_ref() == Some(id) {
                without(row.clone(), "status")
            } else {
                row.clone()
            }
        };
        list(&self.rows.iter().map(sent).collect::<Vec<_>>())
    }

    fn prices(&self) -> Vec<u8> {
        if self.trust == 0 {
            return br#"{"code": "catalog_withdrawn", "message": "m"}"#.to_vec();
        }
        let of = |provider| {
            [
                price(provider, "plus", 20 + self.edition),
                price(provider, "pro", 100),
            ]
        };
        let all = [of("openai"), of("anthropic")].concat();
        prices(&format!("trust-{}", self.trust), &all)
    }

    /// Does what the vault does with a change, as the description of its calls says, and returns its answer. A call with a
    /// member too much or too few ends the test.
    fn change(&mut self, operation: &str, sent: &Value, random: &mut Random) -> Value {
        let sent = sent.as_object().expect("an object");
        let names: BTreeSet<&str> = sent.keys().map(String::as_str).collect();
        let refused = |code: &str| json!({"error": {"code": code, "class": "permanent"}});
        if operation == "manage.revoke_grant" {
            assert_eq!(names, BTreeSet::from(["grant_id"]));
            let grant = &sent["grant_id"];
            if random.once_in(6) {
                return refused("approval_declined");
            }
            let mut was_there = false;
            for row in self.rows.values_mut() {
                for (list, member) in [("permissions", None), ("permission_labels", Some("id"))] {
                    let all = row[list].as_array_mut().expect("a list");
                    let before = all.len();
                    all.retain(|one| member.map_or(one, |member| &one[member]) != grant);
                    was_there |= all.len() != before;
                }
            }
            return if was_there {
                json!({"outcome": "revoked"})
            } else {
                refused("not_found")
            };
        }
        let (id_member, extra) = match operation {
            "manage.logout" | "manage.reactivate" | "manage.remove" => ("id", None),
            "manage.clear_condition" => ("credential_id", None),
            "manage.set_plan" => ("credential_id", Some("plan_tier")),
            "manage.set_charge_basis" => ("credential_id", Some("charge_basis")),
            "manage.sync_resolve" => ("id", None),
            "manage.set_this_computer_only" => ("credential_id", Some("this_computer_only")),
            other => panic!("{other} isn't a change"),
        };
        let id = sent[id_member].as_str().expect("an id");
        let is_choice = operation == "manage.sync_resolve";
        let id = if is_choice {
            id.strip_prefix("credential:").expect("its prefix")
        } else {
            id
        };
        let Some(row) = self.rows.get_mut(id) else {
            return refused("not_found");
        };
        if is_choice {
            assert_eq!(names, BTreeSet::from(["id", "keep", "candidates"]));
            if row.get("sync_conflict").is_none()
                || named(&row["sync_conflict"]["candidates"]) != sent["candidates"]
            {
                return refused("not_found");
            }
            let all = row["sync"]["items"].as_array().expect("versions").clone();
            let mut kept: Vec<Value> = all
                .into_iter()
                .filter(|one| one["item_id"] == sent["keep"])
                .collect();
            assert_eq!(kept.len(), 1);
            if random.once_in(2) {
                // It came from another computer, and the vault writes it as a new one of its own.
                kept[0]["item_id"] = json!(format!("new-{}", random.below(1_000_000)));
                kept[0]["version"] = json!(1);
            }
            row["sync"]["items"] = kept.into();
            row.as_object_mut().expect("a row").remove("sync_conflict");
            return json!({"status": "resolved"});
        }
        let mut wanted: BTreeSet<&str> = [id_member, "incarnation"]
            .into_iter()
            .chain(extra)
            .collect();
        let takes_items = matches!(
            operation,
            "manage.remove" | "manage.set_plan" | "manage.set_charge_basis"
        ) || sent.get("this_computer_only") == Some(&json!(true));
        if row.get("home_computer").is_some() {
            return refused("manage_home_elsewhere");
        }
        if row["incarnation"] != sent["incarnation"] {
            return refused("row_changed");
        }
        if let Some(only) = sent.get("this_computer_only") {
            assert_ne!(row["kind"], "account", "it's never offered for one");
            if row["status"]["state"] == "damaged" {
                return refused("this_computer_only_not_applicable");
            }
            if row.get("this_computer_only").is_some() == (*only == json!(true)) {
                // It says so already, and nobody is asked.
                return json!({"this_computer_only": only});
            }
        }
        // Another computer can have begun to share the key since the row was shown.
        if takes_items && row.get("sync").is_some() != names.contains("items") {
            let is_keeping = operation == "manage.set_this_computer_only";
            return refused(match is_keeping && !names.contains("items") {
                true => "statement_outdated",
                false => "invalid_params",
            });
        }
        if names.contains("items") {
            wanted.insert("items");
            if named(&row["sync"]["items"]) != sent["items"] {
                return refused("not_found");
            }
            if row.get("sync_conflict").is_some() {
                return refused("sync_conflict_unresolved");
            }
        }
        assert_eq!(names, wanted, "{operation}");
        if operation != "manage.set_plan" && random.once_in(6) {
            return refused(random.one_of(&[
                "approval_declined",
                "approval_unavailable",
                "store_error",
            ]));
        }
        match operation {
            "manage.logout" => {
                row["status"] = json!({"state": "signed_out"});
                json!({"handles_revoked": 0, "intent_cleared": false, "state_changed": true})
            }
            "manage.reactivate" => {
                row["status"] = json!({"state": "ok"});
                json!({"state_changed": true})
            }
            "manage.set_this_computer_only" => {
                let is_only = sent["this_computer_only"] == true;
                *row = match is_only {
                    true => with(
                        without(row.clone(), "sync"),
                        json!({"this_computer_only": true}),
                    ),
                    false => synced(
                        without(row.clone(), "this_computer_only"),
                        &[version(&format!("own-{}", random.below(1_000_000)), 1, 0)],
                    ),
                };
                json!({"this_computer_only": is_only})
            }
            "manage.clear_condition" => {
                let was_there = row
                    .as_object_mut()
                    .expect("a row")
                    .remove("condition")
                    .is_some();
                json!({"cleared": was_there})
            }
            "manage.set_plan" => {
                row["plan"] = match &sent["plan_tier"] {
                    Value::Null => json!({"tier": "free", "source": "detected"}),
                    tier => json!({"tier": tier, "source": "operator"}),
                };
                json!({"plan_tier": sent["plan_tier"]})
            }
            "manage.set_charge_basis" => {
                let (basis, source) = match &sent["charge_basis"] {
                    Value::Null => (json!("metered_api"), "method"),
                    basis => (basis.clone(), "override"),
                };
                row["charge_basis"] = basis;
                row["charge_basis_source"] = source.into();
                json!({"charge_basis": sent["charge_basis"]})
            }
            _ => {
                self.let_go.insert(id.to_owned());
                self.rows.remove(id);
                json!({"handles_deleted": 0, "removed": true})
            }
        }
    }
}

/// A computer has deleted these versions everywhere, or has kept them for itself, and this one hasn't heard of it yet.
struct News {
    on: usize,
    id: String,
    items: Value,
    /// The computer that keeps the key, if it was that.
    kept_by: Option<usize>,
}

impl News {
    fn arrives(&self, worlds: &mut [World; 3]) {
        let is_theirs = |row: &Value| {
            let all = row.get("sync").and_then(|sync| sync["items"].as_array());
            let named = self.items.as_array().expect("versions");
            all.is_some_and(|all| {
                (all.iter()).any(|one| named.iter().any(|its| its["item_id"] == one["item_id"]))
            })
        };
        if !worlds[self.on].rows.get(&self.id).is_some_and(is_theirs) {
            return;
        }
        if let Some(by) = self.kept_by {
            let keeper = &worlds[by];
            assert!(
                keeper.rows.contains_key(&self.id) || keeper.let_go.contains(&self.id),
                "the last {} is deleted",
                self.id
            );
        }
        worlds[self.on].rows.remove(&self.id);
    }
}

/// What the phone was told last by one computer.
#[derive(Default)]
struct Told {
    rows: Vec<Value>,
    is_whole: bool,
    has_list: bool,
    is_silent: bool,
    newest: Option<AskId>,
}

struct Reading {
    computer: usize,
    ask: Ask,
    answer: Option<Vec<u8>>,
}

struct Sending {
    computer: usize,
    call: Call,
    answer: Option<Value>,
    /// The phone has heard that nobody knows how it ended.
    is_lost: bool,
}

/// One page of a sign-in as it stood on the screen, with the JSON that it was made of.
#[derive(Clone)]
struct Screen {
    computer: usize,
    row: Value,
    details: Details,
}

/// A key that the person has kept on a computer, as the phone knows of it.
struct Kept {
    computer: usize,
    id: Value,
    born: Value,
    items: Value,
    call: CallId,
    /// The newest reading at its end. Only a later one says anything about it.
    after: Option<AskId>,
}

/// What the person has asked for with one tap.
struct Wanted {
    screen: Screen,
    operation: &'static str,
    /// The member that the choice puts into the call.
    chosen: Value,
    is_sent: bool,
    /// The reading of prices that has to come before the call. Without one, the call goes out at once or not at all.
    waits_for: Option<AskId>,
}

impl Wanted {
    /// The parameters that the vault expects for this tap, made from the row that was on the screen.
    fn params(&self) -> Value {
        let row = &self.screen.row;
        let (id, born) = (&row["id"], &row["incarnation"]);
        let mut sent = match self.operation {
            "manage.revoke_grant" => return json!({"grant_id": self.chosen}),
            "manage.sync_resolve" => {
                let id = format!("credential:{}", id.as_str().unwrap());
                let candidates = named(&row["sync_conflict"]["candidates"]);
                return json!({"id": id, "keep": self.chosen, "candidates": candidates});
            }
            "manage.logout" | "manage.reactivate" => return json!({"id": id, "incarnation": born}),
            "manage.clear_condition" => return json!({"credential_id": id, "incarnation": born}),
            "manage.remove" => json!({"id": id, "incarnation": born}),
            "manage.set_plan" => {
                json!({"credential_id": id, "incarnation": born, "plan_tier": self.chosen})
            }
            "manage.set_charge_basis" => {
                json!({"credential_id": id, "incarnation": born, "charge_basis": self.chosen})
            }
            "manage.set_this_computer_only" => {
                json!({"credential_id": id, "incarnation": born, "this_computer_only": self.chosen})
            }
            other => panic!("{other}"),
        };
        if let Some(sync) = row.get("sync")
            && self.chosen != json!(false)
        {
            sent["items"] = named(&sync["items"]);
        }
        sent
    }
}

fn index_of(computer: &ComputerKey) -> usize {
    (0..3)
        .find(|index| key(*index) == *computer)
        .expect("one of the three")
}

/// Whether two rows of two computers are the same sign-in: for an account its home and its id, for a key its id and its
/// versions.
fn is_same(one: (usize, &Value), other: (usize, &Value)) -> bool {
    if one.1["id"] != other.1["id"] || one.1["kind"] != other.1["kind"] {
        return false;
    }
    if one.1["kind"] == "account" {
        let home = |(computer, row): (usize, &Value)| {
            row.get("home_computer")
                .map_or_else(|| vault(computer), |home| home.as_str().unwrap().to_owned())
        };
        return home(one) == home(other);
    }
    let versions = |row: &Value| -> Option<BTreeSet<(String, i64)>> {
        if row.get("this_computer_only").is_some() || row.get("sync_conflict").is_some() {
            return None;
        }
        let all = row.get("sync")?["items"].as_array()?.iter();
        Some(
            all.map(|one| {
                (
                    one["item_id"].as_str().unwrap().to_owned(),
                    one["version"].as_i64().unwrap(),
                )
            })
            .collect(),
        )
    };
    versions(one.1).is_some() && versions(one.1) == versions(other.1)
}

struct Phone {
    all: SignIns,
    told: [Told; 3],
    paired: usize,
    readings: Vec<Reading>,
    sendings: Vec<Sending>,
    wanted: Vec<Wanted>,
    /// The page that the person sees. It can be an old one.
    screen: Option<Screen>,
    /// The page from which the open sheet comes.
    sheet: Option<Screen>,
    sent: u32,
    last_ask: Option<AskId>,
    kept: Vec<Kept>,
    /// The last change of each row. An answer to an earlier one says nothing any more.
    newest: BTreeMap<(usize, String), CallId>,
}

impl Phone {
    /// Takes what is to be done. A call has to be what a tap asked for, on the row that was on the screen and is still there.
    fn does(&mut self, orders: Orders) {
        for ask in orders.asks {
            let computer = index_of(&ask.computer);
            assert!(computer < self.paired);
            self.last_ask = self.last_ask.max(Some(ask.id));
            self.readings.push(Reading {
                computer,
                ask,
                answer: None,
            });
        }
        for call in orders.calls {
            let computer = index_of(&call.computer);
            let sent = params(&call);
            let is_it = |wanted: &&mut Wanted| {
                !wanted.is_sent
                    && wanted.screen.computer == computer
                    && wanted.operation == call.kind.operation()
                    && wanted.params() == sent
            };
            let wanted = self.wanted.iter_mut().find(is_it);
            let wanted = wanted.unwrap_or_else(|| panic!("nobody has asked for {call:?}"));
            wanted.is_sent = true;
            let told = &self.told[computer];
            assert!(
                told.rows.contains(&wanted.screen.row),
                "the row was another one: {call:?}"
            );
            assert!(!told.is_silent);
            // Nothing else is under way for the same thing.
            let about = |call: &Call| {
                let sent = params(call);
                let id = sent
                    .get("id")
                    .or_else(|| sent.get("credential_id"))
                    .unwrap_or(&sent["grant_id"]);
                id.as_str()
                    .unwrap()
                    .trim_start_matches("credential:")
                    .to_owned()
            };
            for other in self
                .sendings
                .iter()
                .filter(|other| other.computer == computer && !other.is_lost)
            {
                assert_ne!(about(&other.call), about(&call), "two changes at once");
            }
            let is_keeping = sent.get("this_computer_only") == Some(&json!(true));
            if is_keeping || wanted.operation == "manage.remove" {
                let row = &wanted.screen.row;
                let is_elsewhere = |one: &Kept| {
                    let is_it = one.id == row["id"] && Some(&one.items) == sent.get("items");
                    is_it && one.computer != computer && row.get("this_computer_only").is_none()
                };
                assert!(
                    !self.kept.iter().any(is_elsewhere),
                    "another computer keeps it, and this one hasn't heard of it: {call:?}"
                );
                if is_keeping {
                    assert_ne!(row["status"]["state"], "damaged");
                    assert!(row.get("sync_conflict").is_none());
                    self.kept.push(Kept {
                        computer,
                        id: row["id"].clone(),
                        born: row["incarnation"].clone(),
                        items: sent.get("items").cloned().unwrap_or_default(),
                        call: call.id,
                        after: None,
                    });
                }
            }
            self.newest.insert((computer, about(&call)), call.id);
            self.sent += 1;
            self.sendings.push(Sending {
                computer,
                call,
                answer: None,
                is_lost: false,
            });
        }
    }

    /// Remembers how a change has ended that keeps a key. `None`: nobody knows it.
    fn has_ended(&mut self, sending: &Sending, is_done: Option<bool>) {
        let its = self.kept.iter().position(|one| one.call == sending.call.id);
        let sent = params(&sending.call);
        if sent.get("this_computer_only") != Some(&json!(true)) {
            return;
        }
        let id = &sent["credential_id"];
        let state = change(&self.all, &place(sending.computer, id.as_str().unwrap()));
        // A list may have settled it before a late answer came, and then that one says nothing any more.
        let of_the_row = (sending.computer, id.as_str().unwrap().to_owned());
        let is_the_newest = self.newest.get(&of_the_row) == Some(&sending.call.id);
        let is_heard = match is_done {
            None => true,
            Some(true) => state == Some(ChangeState::Done),
            Some(false) => matches!(state, Some(ChangeState::NotDone(_))),
        };
        let counts = !sending.is_lost || is_the_newest && is_heard;
        if !counts {
            return;
        }
        if let Some(its) = its {
            self.kept.remove(its);
        }
        if is_done != Some(false) {
            self.kept.push(Kept {
                computer: sending.computer,
                id: id.clone(),
                born: sent["incarnation"].clone(),
                items: sent.get("items").cloned().unwrap_or_default(),
                call: sending.call.id,
                after: self.last_ask,
            });
        }
    }

    fn looks(&mut self, random: &mut Random) {
        let rows = rows(&self.all);
        let lines: Vec<&Line> = rows.iter().flat_map(|row| &row.lines).collect();
        if lines.is_empty() {
            return;
        }
        let place = random.one_of(&lines).place.clone();
        let orders = self.all.visit(&place);
        self.does(orders);
        self.sheet = None;
        self.screen = self.screen_of(&place);
    }

    fn screen_of(&self, place: &Place) -> Option<Screen> {
        let computer = index_of(&place.computer);
        let Shows::Row(details) = self.all.sign_in(place).shows else {
            return None;
        };
        let mut rows = self.told[computer].rows.iter();
        let row = rows
            .find(|row| row["id"] == *place.id)
            .expect("the phone was told of it")
            .clone();
        Some(Screen {
            computer,
            row,
            details: *details,
        })
    }

    fn wants(&mut self, screen: Screen, operation: &'static str, chosen: Value) {
        self.wanted.push(Wanted {
            screen,
            operation,
            chosen,
            is_sent: false,
            waits_for: None,
        });
    }

    /// Taps anywhere on the page, also on things that it doesn't offer.
    fn taps(&mut self, random: &mut Random) {
        let Some(screen) = self.screen.clone() else {
            return;
        };
        let seen = screen.details.seen.clone();
        match random.below(8) {
            what @ 0..=2 => {
                let before = self.all.sheet().map(|sheet| sheet.id);
                let orders = match what {
                    0 => self.all.open_plans(&seen),
                    1 => {
                        self.all.open_cost(&seen);
                        Orders::default()
                    }
                    _ => {
                        self.all.open_versions(&seen);
                        Orders::default()
                    }
                };
                // One that isn't offered leaves the old sheet as it is.
                if self.all.sheet().map(|sheet| sheet.id) != before {
                    self.sheet = Some(screen);
                }
                self.does(orders);
            }
            3 => {
                let grant = random.one_of(&["cg_1", "cg_2"]);
                let is_offered = screen
                    .details
                    .access
                    .iter()
                    .any(|one| *one.grant == **grant);
                if is_offered {
                    self.wants(screen, "manage.revoke_grant", json!(grant));
                }
                let orders = self.all.tap(&seen, &Action::RemoveAccess((*grant).into()));
                self.does(orders);
            }
            _ => {
                let (action, operation) = random.one_of(&[
                    (Action::SignOut, "manage.logout"),
                    (Action::Delete, "manage.remove"),
                    (Action::TurnBackOn, "manage.reactivate"),
                    (
                        Action::ClearCondition { confirmed: true },
                        "manage.clear_condition",
                    ),
                    (Action::KeepOnlyHere, "manage.set_this_computer_only"),
                    (Action::ShareAgain, "manage.set_this_computer_only"),
                ]);
                let is_offered = (screen.details.actions.iter())
                    .any(|one| std::mem::discriminant(one) == std::mem::discriminant(action));
                if is_offered {
                    let chosen = match action {
                        Action::KeepOnlyHere => json!(true),
                        Action::ShareAgain => json!(false),
                        _ => Value::Null,
                    };
                    self.wants(screen, operation, chosen);
                }
                let orders = self.all.tap(&seen, action);
                self.does(orders);
            }
        }
    }

    fn chooses(&mut self, random: &mut Random) {
        let (Some(sheet), Some(screen)) = (self.all.sheet(), self.sheet.clone()) else {
            return;
        };
        assert_eq!(sheet.place, *screen.details.seen.place());
        let orders = match sheet.shows {
            SheetShows::Over(_) => {
                let orders = self.all.choose_cost(sheet.id, Cost::PayPerUse);
                assert_eq!(orders, Orders::default());
                orders
            }
            SheetShows::Plans {
                plans, can_find, ..
            } => {
                if can_find && random.once_in(2) {
                    self.wants(screen, "manage.set_plan", Value::Null);
                    self.all.choose_plan(sheet.id, None)
                } else {
                    let plan = random.one_of(&plans);
                    self.wants(screen, "manage.set_plan", json!(&*plan.tier));
                    let orders = self.all.choose_plan(sheet.id, Some(&plan.tier));
                    assert!(orders.calls.is_empty(), "the prices come first");
                    orders
                }
            }
            SheetShows::Cost { choices } => {
                let choice = random.one_of(&choices);
                let word = match choice.cost {
                    Cost::Default => Value::Null,
                    Cost::PayPerUse => json!("metered_api"),
                    Cost::CoveredByPlan => json!("subscription_included"),
                };
                self.wants(screen, "manage.set_charge_basis", word);
                self.all.choose_cost(sheet.id, choice.cost)
            }
            SheetShows::Versions { versions } => {
                let kept = random.one_of(&versions);
                self.wants(screen, "manage.sync_resolve", json!(&*kept.item));
                self.all.choose_version(sheet.id, &kept.item)
            }
        };
        if let (Some(ask), Some(wanted)) = (orders.asks.first(), self.wanted.last_mut()) {
            wanted.waits_for = Some(ask.id);
        }
        self.does(orders);
    }

    /// Brings an answer, or that there is none.
    fn hears(&mut self, reading: Reading, is_lost: bool) {
        let Reading {
            computer,
            ask,
            answer,
        } = reading;
        let answer = answer.filter(|_| !is_lost);
        let came = answer.as_deref().map_or(Came::NoAnswer, Came::Answer);
        let told = &mut self.told[computer];
        if ask.what == Asked::List && told.newest.is_none_or(|newest| newest < ask.id) {
            told.newest = Some(ask.id);
            told.is_silent = answer.is_none();
            if let Some(answer) = &answer {
                let body: Value = serde_json::from_slice(answer).expect("JSON");
                let all = body["result"]["rows"].as_array().expect("rows");
                told.rows = all
                    .iter()
                    .filter(|row| row.get("status").is_some())
                    .cloned()
                    .collect();
                told.is_whole = told.rows.len() == all.len();
                told.has_list = true;
                let told = &self.told[computer];
                self.kept.retain(|one| {
                    if one.computer != computer || one.after.is_none_or(|after| ask.id <= after) {
                        return true;
                    }
                    match told.rows.iter().find(|row| row["id"] == one.id) {
                        Some(row) => {
                            row.get("this_computer_only").is_some()
                                && row["incarnation"] == one.born
                        }
                        None => !told.is_whole,
                    }
                });
            }
        }
        let heard = self.all.heard(ask.id, came, NOW);
        assert_eq!(heard.unexpected, None);
        self.does(heard.orders);
    }

    /// The pages say what the phone was told, and nothing else.
    fn is_right(&self) {
        let rows = rows(&self.all);
        let mut shown: BTreeMap<(usize, String), usize> = BTreeMap::new();
        for (at, row) in rows.iter().enumerate() {
            let mut computers = BTreeSet::new();
            for line in &row.lines {
                let computer = index_of(&line.computer.key);
                assert!(
                    computers.insert(computer),
                    "two rows of one computer are one"
                );
                let is_new = shown
                    .insert((computer, line.place.id.to_string()), at)
                    .is_none();
                assert!(is_new, "one is there twice");
            }
        }
        let mut told = Vec::new();
        for (computer, its) in self.told.iter().enumerate() {
            told.extend(its.rows.iter().map(|row| (computer, row)));
        }
        assert_eq!(told.len(), shown.len());
        let at = |(computer, row): (usize, &Value)| {
            shown[&(computer, row["id"].as_str().unwrap().to_owned())]
        };
        for (index, one) in told.iter().enumerate() {
            for other in &told[index + 1..] {
                let is_one = one.0 != other.0 && is_same(*one, *other);
                assert_eq!(at(*one) == at(*other), is_one, "{one:?} and {other:?}");
            }
        }
        for (computer, row) in told {
            let its = place(computer, row["id"].as_str().unwrap());
            let page = self.all.sign_in(&its);
            let Shows::Row(details) = page.shows else {
                panic!("{its:?} is gone")
            };
            // "Signed out" and "deleted" only come from a list.
            let is_off = row["status"]["state"] == "signed_out";
            assert_eq!(details.standing == Standing::SignedOut, is_off);
            if row.get("home_computer").is_some() || self.told[computer].is_silent {
                assert!(!details.can_change);
            }
            if row.get("home_computer").is_some() {
                assert!(details.actions.is_empty());
                continue;
            }
            let (is_only, is_key) = (
                row.get("this_computer_only").is_some(),
                row["kind"] != "account",
            );
            let is_clear =
                row.get("sync_conflict").is_none() && row["status"]["state"] != "damaged";
            let is_elsewhere = |one: &&Kept| {
                let items = row.get("sync").map(|sync| named(&sync["items"]));
                one.computer != computer
                    && one.id == row["id"]
                    && Some(&one.items) == items.as_ref()
            };
            let elsewhere = self.kept.iter().find(is_elsewhere).filter(|_| !is_only);
            let kept_on = details.kept_on.map(|on| index_of(&on.computer.key));
            assert_eq!(kept_on, elsewhere.map(|one| one.computer));
            let offers = |action| details.actions.contains(&action);
            assert_eq!(offers(Action::ShareAgain), is_only && is_key);
            assert_eq!(
                offers(Action::KeepOnlyHere),
                is_key && !is_only && is_clear && elsewhere.is_none()
            );
            assert_eq!(offers(Action::Delete), elsewhere.is_none());
        }
        for computer in 0..self.paired {
            let its = &self.told[computer];
            for id in IDS
                .iter()
                .filter(|id| !shown.contains_key(&(computer, (**id).to_owned())))
            {
                let page = self.all.sign_in(&place(computer, id));
                let expected = if its.has_list && its.is_whole {
                    Shows::Gone
                } else {
                    Shows::NotKnown
                };
                assert_eq!(page.shows, expected);
            }
        }
    }
}

/// Everything that the pages say about the changes of the computers, for looking at it once.
fn states(all: &SignIns, paired: usize) -> Vec<(usize, Changing, String)> {
    let mut states = Vec::new();
    for computer in 0..paired {
        for id in IDS {
            let its = place(computer, id);
            states.extend(
                all.sign_in(&its)
                    .change
                    .map(|change| (computer, change, id.to_owned())),
            );
        }
        for grant in ["cg_1", "cg_2"] {
            let page = all.access(&place(computer, "a"), grant);
            states.extend(
                page.change
                    .map(|change| (computer, change, grant.to_owned())),
            );
        }
    }
    states
}

fn born(random: &mut Random, id: &str, number: u32, computer: usize) -> Value {
    let row = match id {
        "a" | "b" => match random.below(4) {
            0 | 1 => account(id),
            // The home is one of the three, paired or not, or nobody that the phone knows.
            _ => match random.below(4) {
                home if home == computer || home == 3 => copy_of(id, STRANGER),
                home => copy_of(id, &vault(home)),
            },
        },
        _ => match random.below(5) {
            0 => api_key(id),
            1 => with(
                synced(api_key(id), &[version("i", 1, 0)]),
                json!({"this_computer_only": true}),
            ),
            2 => in_conflict(api_key(id), &[version("j", 1, 1), version("i", 1, 0)]),
            _ => synced(
                api_key(id),
                &[version("i", 1 + i64::from(random.once_in(4)), 0)],
            ),
        },
    };
    let row = with(row, json!({"incarnation": format!("born-{number}")}));
    match random.below(4) {
        0 => allowed(row, &[("cg_1", "Pi")]),
        1 => allowed(row, &[("cg_1", "Pi"), ("cg_2", "Bo")]),
        _ => row,
    }
}

fn moves(world: &mut World, random: &mut Random, number: u32, computer: usize) {
    let id = *random.one_of(&IDS);
    match random.below(10) {
        0..=2 => {
            world.let_go.insert(id.to_owned());
            world
                .rows
                .insert(id.to_owned(), born(random, id, number, computer));
        }
        3 => {
            world.let_go.insert(id.to_owned());
            world.rows.remove(id);
        }
        4 => world.is_silent = !world.is_silent,
        5 => world.broken = random.once_in(2).then(|| id.to_owned()),
        6 => match random.below(3) {
            0 => world.trust = random.below(3),
            _ => world.edition = random.below(2) as i64,
        },
        _ => {
            if let Some(row) = world.rows.get_mut(id) {
                match random.below(4) {
                    0 => {
                        let states = [
                            "ok",
                            "ok",
                            "signed_out",
                            "key_refused",
                            "needs_sign_in",
                            "damaged",
                        ];
                        row["status"] = json!({"state": random.one_of(&states)});
                    }
                    1 => {
                        row["condition"] =
                            json!({"reason": "provider_ineligible", "since_ms": number})
                    }
                    2 => {
                        row["plan"] =
                            json!({"tier": random.one_of(&["plus", "pro"]), "source": "detected"})
                    }
                    _ if row.get("sync").is_some() => {
                        // Another computer has saved another value.
                        let versions = [version("j", number.into(), 1), version("i", 1, 0)];
                        *row = in_conflict(row.clone(), &versions);
                    }
                    _ => {}
                }
            }
        }
    }
}

#[test]
fn whatever_happens_a_change_is_the_one_that_was_tapped_and_the_pages_say_what_was_told() {
    let mut counts: BTreeMap<String, u32> = BTreeMap::new();
    cases(800, |random| {
        let mut worlds: [World; 3] = Default::default();
        for world in &mut worlds {
            world.trust = 1;
        }
        let mut phone = Phone {
            all: SignIns::new(),
            told: Default::default(),
            paired: 2 + random.below(2),
            readings: Vec::new(),
            sendings: Vec::new(),
            wanted: Vec::new(),
            screen: None,
            sheet: None,
            sent: 0,
            last_ask: None,
            kept: Vec::new(),
            newest: BTreeMap::new(),
        };
        let mut news: Vec<News> = Vec::new();
        let computers = (0..phone.paired).map(computer).collect();
        let orders = phone.all.set_computers(computers);
        phone.does(orders);
        let orders = phone.all.open();
        phone.does(orders);
        for number in 1..=200 {
            let on = random.below(phone.paired);
            match random.below(20) {
                0..=4 => moves(&mut worlds[on], random, number, on),
                7 => {
                    let orders = phone.all.comes_back();
                    phone.does(orders);
                }
                8 => {
                    let orders = phone.all.connected(&key(on));
                    phone.does(orders);
                }
                9 | 10 => phone.looks(random),
                5 | 6 | 11 => {
                    if let Some(old) = &phone.screen {
                        let its = old.details.seen.place().clone();
                        phone.screen = phone.screen_of(&its);
                    }
                }
                12..=15 => phone.taps(random),
                16 | 17 => phone.chooses(random),
                18 => phone.all.asks_person(&key(on), random.once_in(2)),
                _ if random.once_in(3) => {
                    phone.all.close();
                    (phone.screen, phone.sheet) = (None, None);
                    let orders = phone.all.open();
                    phone.does(orders);
                }
                _ if random.once_in(4) && phone.paired == 3 => {
                    // The last one is unpaired, and maybe paired anew. Whatever was meant for it means nothing any more.
                    phone.told[2] = Told::default();
                    phone.readings.retain(|reading| reading.computer != 2);
                    phone.sendings.retain(|sending| sending.computer != 2);
                    phone.kept.retain(|one| one.computer != 2);
                    let orders = phone.all.set_computers((0..2).map(computer).collect());
                    phone.paired = 2;
                    phone.does(orders);
                    if random.once_in(2) {
                        phone.paired = 3;
                        let orders = phone.all.set_computers((0..3).map(computer).collect());
                        phone.does(orders);
                    }
                }
                _ => {}
            }
            // The computers work and the network carries, each at its own pace.
            for reading in &mut phone.readings {
                let world = &worlds[reading.computer];
                if reading.answer.is_none() && !world.is_silent && random.once_in(2) {
                    let is_list = reading.ask.what == Asked::List;
                    reading.answer = Some(if is_list {
                        world.list()
                    } else {
                        world.prices()
                    });
                }
            }
            for one in std::mem::take(&mut news) {
                match random.once_in(12) {
                    true => one.arrives(&mut worlds),
                    false => news.push(one),
                }
            }
            for sending in &mut phone.sendings {
                let world = &mut worlds[sending.computer];
                // What the phone has given up doesn't arrive later: the vault drops it with its session.
                if sending.answer.is_none()
                    && !sending.is_lost
                    && !world.is_silent
                    && random.once_in(2)
                {
                    let answer = world.change(
                        sending.call.kind.operation(),
                        &params(&sending.call),
                        random,
                    );
                    let sent = params(&sending.call);
                    let kind = sending.call.kind;
                    let spreads = matches!(kind, ChangeKind::Delete | ChangeKind::KeepOnlyHere);
                    if let Some(items) = sent.get("items").filter(|_| spreads)
                        && answer.get("error").is_none()
                    {
                        let id = sent.get("id").unwrap_or(&sent["credential_id"]);
                        let id = id.as_str().expect("an id").to_owned();
                        let is_kept = kind == ChangeKind::KeepOnlyHere;
                        if is_kept {
                            world.let_go.remove(&id);
                        }
                        assert_eq!(world.rows.contains_key(&id), is_kept);
                        let others = (0..3).filter(|on| *on != sending.computer);
                        news.extend(others.map(|on| News {
                            on,
                            id: id.clone(),
                            items: items.clone(),
                            kept_by: is_kept.then_some(sending.computer),
                        }));
                        *counts.entry(format!("{kind:?} spreads")).or_default() += 1;
                    }
                    sending.answer = Some(answer);
                }
            }
            if !phone.readings.is_empty() && random.once_in(2) {
                let reading = phone
                    .readings
                    .swap_remove(random.below(phone.readings.len()));
                let is_lost = random.once_in(6);
                phone.hears(reading, is_lost);
            }
            if !phone.sendings.is_empty() && random.once_in(3) {
                let at = random.below(phone.sendings.len());
                let sending = &mut phone.sendings[at];
                let id = sending.call.id;
                let heard = match &sending.answer {
                    None if sending.is_lost => {
                        phone.sendings.swap_remove(at);
                        Heard::default()
                    }
                    None => {
                        let end = if random.once_in(2) {
                            End::NotSent
                        } else {
                            End::NotKnown
                        };
                        let sending = phone.sendings.swap_remove(at);
                        let heard = phone.all.ended(id, end);
                        phone.has_ended(&sending, (end == End::NotSent).then_some(false));
                        heard
                    }
                    Some(_) if !sending.is_lost && random.once_in(3) => {
                        sending.is_lost = true;
                        let heard = phone.all.ended(id, End::NotKnown);
                        let sending = phone.sendings.swap_remove(at);
                        phone.has_ended(&sending, None);
                        phone.sendings.push(sending);
                        heard
                    }
                    Some(answer) => {
                        let body = json!({"result": answer}).to_string();
                        let is_done = answer.get("error").is_none();
                        let is_late = sending.is_lost;
                        let sending = phone.sendings.swap_remove(at);
                        let heard = phone.all.ended(id, End::Answer(body.as_bytes()));
                        // "Done" is said at once, and only on this word.
                        let states = states(&phone.all, phone.paired);
                        let its = states.iter().filter(|(computer, change, _)| {
                            *computer == sending.computer
                                && change.kind == sending.call.kind
                                && change.state == ChangeState::Done
                        });
                        assert!(is_late || !is_done || its.count() > 0);
                        phone.has_ended(&sending, Some(is_done));
                        heard
                    }
                };
                assert_eq!(heard.unexpected, None);
                phone.does(heard.orders);
            }
            // A tap without a call goes out later only if it waits for prices. Any other is forgotten here, so that a call
            // that came later would have nobody who asked for it.
            let readings = &phone.readings;
            phone.wanted.retain(|wanted| {
                !wanted.is_sent
                    && readings
                        .iter()
                        .any(|one| Some(one.ask.id) == wanted.waits_for)
            });
            phone.is_right();
            let has_a_copy = |one: &&Kept| {
                (phone.told.iter().enumerate()).any(|(computer, told)| {
                    computer != one.computer
                        && (told.rows.iter()).any(|row| {
                            let sync = row.get("sync").map(|sync| named(&sync["items"]));
                            row["id"] == one.id && sync.as_ref() == Some(&one.items)
                        })
                })
            };
            let unheard = phone.kept.iter().filter(has_a_copy).count();
            *counts.entry("unheard elsewhere".to_owned()).or_default() += unheard as u32;
            let is_answered: BTreeSet<_> = (phone.sendings.iter())
                .filter(|sending| !sending.is_lost)
                .map(|sending| (sending.computer, sending.call.kind))
                .collect();
            for (computer, change, _) in states(&phone.all, phone.paired) {
                let name = format!("{:?}", change.state);
                *counts
                    .entry(name.split([' ', '(']).next().unwrap().to_owned())
                    .or_default() += 1;
                if change.state == ChangeState::Done {
                    *counts.entry(format!("{:?} done", change.kind)).or_default() += 1;
                }
                if matches!(change.state, ChangeState::UnderWay { .. }) {
                    assert!(
                        is_answered.contains(&(computer, change.kind)),
                        "it has ended"
                    );
                }
            }
        }
        // Everything answers in the end, and then nothing is in the way any more.
        for world in &mut worlds {
            (world.is_silent, world.broken) = (false, None);
        }
        for _ in 0..3 {
            for sending in std::mem::take(&mut phone.sendings) {
                let answer = sending
                    .answer
                    .clone()
                    .unwrap_or_else(|| json!({"error": {"code": "approval_unavailable"}}));
                let body = answer.to_string();
                let heard = phone
                    .all
                    .ended(sending.call.id, End::Answer(body.as_bytes()));
                phone.has_ended(&sending, Some(answer.get("error").is_none()));
                phone.does(heard.orders);
            }
            let orders = phone.all.comes_back();
            phone.does(orders);
            for mut reading in std::mem::take(&mut phone.readings) {
                let world = &worlds[reading.computer];
                let is_list = reading.ask.what == Asked::List;
                reading.answer = Some(if is_list {
                    world.list()
                } else {
                    world.prices()
                });
                phone.hears(reading, false);
            }
        }
        phone.is_right();
        for (computer, world) in worlds.iter().enumerate().take(phone.paired) {
            for (id, row) in &world.rows {
                let shown = details(&phone.all, &place(computer, id));
                assert_eq!(
                    shown.can_change,
                    row.get("home_computer").is_none(),
                    "{id} on {computer}"
                );
            }
        }
        *counts.entry("sent".to_owned()).or_default() += phone.sent;
    });
    for (what, least) in [
        ("sent", 1_000),
        ("CheckingPrices", 100),
        ("UnderWay", 1_000),
        ("Done", 1_000),
        ("NotKnown", 1_000),
        ("Happened", 100),
        ("DidNotHappen", 100),
        ("NotDone", 1_000),
        ("KeepOnlyHere spreads", 30),
        ("KeepOnlyHere done", 100),
        ("ShareAgain done", 100),
        ("unheard elsewhere", 100),
    ] {
        let count = counts.get(what).copied().unwrap_or_default();
        assert!(
            count >= least,
            "{what} came {count} times, and the cases have to happen: {counts:?}"
        );
    }
}
