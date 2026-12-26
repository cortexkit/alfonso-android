//! Computers that answer, and the pages that come out.

pub use phone_signins::*;
pub use serde_json::{Value, json};

/// The moment at which most tests look.
pub const NOW: Millis = 1_800_000_000_000;
pub const MINUTE: Millis = 60_000;

pub const NAMES: [&str; 3] = ["studio", "mbp", "attic"];

/// A vault that no test pairs.
pub const STRANGER: &str = "fed-computer:ffffffffffffffffffffffffffffffff";

pub fn key(computer: usize) -> ComputerKey {
    ComputerKey::from(format!("key-of-{}", NAMES[computer]))
}

pub fn vault(computer: usize) -> String {
    format!("fed-computer:{}", owner(computer))
}

/// How the vaults name each other beside the version of a key.
pub fn owner(computer: usize) -> String {
    ["a", "b", "c"][computer].repeat(32)
}

pub fn everything() -> Offers {
    let changes = ChangeKind::ALL.into_iter().map(ChangeKind::operation);
    Offers::of(
        ["connectors.list", "plan.prices"]
            .into_iter()
            .chain(changes),
    )
}

pub fn computer(index: usize) -> Computer {
    Computer {
        key: key(index),
        name: NAMES[index].into(),
        vault: Some(vault(index).into()),
        offers: Some(everything()),
    }
}

/// `value` with the members of `more` put over its own.
pub fn with(mut value: Value, more: Value) -> Value {
    let members = value.as_object_mut().expect("an object");
    for (name, member) in more.as_object().expect("an object") {
        members.insert(name.clone(), member.clone());
    }
    value
}

pub fn without(mut value: Value, name: &str) -> Value {
    value.as_object_mut().expect("an object").remove(name);
    value
}

/// A key that works and that no other computer has.
pub fn api_key(id: &str) -> Value {
    json!({
        "id": id, "incarnation": format!("born-{id}"), "kind": "api_key", "name": "OpenAI", "label": id,
        "category": "ai_models", "fusiform_provider_id": "openai", "added_at_ms": 1, "groups": [], "permissions": [],
        "permission_labels": [], "setup": [{"step": "key", "state": "done", "where": "computer"}],
        "status": {"state": "ok"},
    })
}

/// An account that this computer keeps itself.
pub fn account(id: &str) -> Value {
    with(
        api_key(id),
        json!({"kind": "account", "name": "Claude", "fusiform_provider_id": "anthropic",
            "setup": [{"step": "sign_in", "state": "done", "where": "computer"}]}),
    )
}

/// A copy of an account that this vault keeps.
pub fn copy_of(id: &str, home: &str) -> Value {
    with(
        account(id),
        json!({"home_computer": home, "setup": [
            {"step": "sign_in", "state": "done", "where": "computer"},
            {"step": "home", "state": "done", "where": "computer"},
        ]}),
    )
}

pub fn in_state(row: Value, state: &str) -> Value {
    with(row, json!({"status": {"state": state}}))
}

pub fn version(item: &str, version: i64, computer: usize) -> Value {
    json!({"item_id": item, "version": version, "owner": owner(computer), "created_at_ms": 5, "in_use": true})
}

/// How a call names the versions of a list: in the order of their ids. The vault refuses any other one.
pub fn named(list: &Value) -> Value {
    let mut all: Vec<&Value> = list.as_array().into_iter().flatten().collect();
    all.sort_by_key(|one| one["item_id"].as_str().expect("an id"));
    let name = |one: &Value| json!({"item_id": one["item_id"], "version": one["version"]});
    all.into_iter().map(name).collect()
}

/// The key with these versions on all computers.
pub fn synced(row: Value, versions: &[Value]) -> Value {
    with(row, json!({"sync": {"items": versions}}))
}

/// The key with these versions, among which the person has to choose.
pub fn in_conflict(row: Value, versions: &[Value]) -> Value {
    with(
        synced(row, versions),
        json!({"sync_conflict": {"candidates": versions}}),
    )
}

pub fn allowed(row: Value, grants: &[(&str, &str)]) -> Value {
    let ids: Vec<&str> = grants.iter().map(|(id, _)| *id).collect();
    let label = |(id, label): &(&str, &str)| json!({"id": id, "label": label});
    let labels: Vec<Value> = grants.iter().map(label).collect();
    with(
        row,
        json!({"permissions": ids, "permission_labels": labels}),
    )
}

pub fn list(rows: &[Value]) -> Vec<u8> {
    json!({"result": {"version": "v", "watch": true, "rows": rows}})
        .to_string()
        .into_bytes()
}

pub fn price(provider: &str, tier: &str, dollars: i64) -> Value {
    json!({"provider_id": provider, "provider_name": "The provider", "tier": tier, "name": format!("Plan {tier}"),
        "price": {"currency": "USD", "exponent": 2, "minor_units": dollars * 100, "period": "month"}})
}

pub fn prices(trust: &str, rows: &[Value]) -> Vec<u8> {
    json!({"trust_id": trust, "prices": rows})
        .to_string()
        .into_bytes()
}

/// So many paired computers, and the page is open. Nobody has answered yet.
pub fn paired(computers: usize) -> (SignIns, Vec<Ask>) {
    let mut all = SignIns::new();
    let orders = all.set_computers((0..computers).map(computer).collect());
    assert_eq!(orders, Orders::default(), "nobody is looking yet");
    let orders = all.open();
    assert_eq!(orders.asks.len(), computers);
    (all, orders.asks)
}

/// A computer for each of these lists, each with what it has answered.
pub fn with_lists(lists: &[&[Value]]) -> SignIns {
    let (mut all, asks) = paired(lists.len());
    for (ask, rows) in asks.iter().zip(lists) {
        let heard = all.heard(ask.id, Came::Answer(&list(rows)), NOW);
        assert_eq!(heard, Heard::default());
    }
    all
}

pub fn one_with(rows: &[Value]) -> SignIns {
    with_lists(&[rows])
}

/// The person pulls the page anew, and only this computer has something to say.
pub fn hears(all: &mut SignIns, computer: usize, body: &[u8]) -> Heard {
    let orders = all.comes_back();
    let ask = the_list_of(&orders, computer);
    all.heard(ask, Came::Answer(body), NOW)
}

pub fn the_list_of(orders: &Orders, computer: usize) -> AskId {
    let is_it = |ask: &&Ask| ask.computer == key(computer) && ask.what == Asked::List;
    orders.asks.iter().find(is_it).expect("a list is read").id
}

pub fn the_prices_of(orders: &Orders) -> AskId {
    let is_it = |ask: &&Ask| ask.what == Asked::Prices;
    orders.asks.iter().find(is_it).expect("prices are read").id
}

pub fn place(computer: usize, id: &str) -> Place {
    Place::new(key(computer), id)
}

/// What stands on the page of this sign-in.
pub fn details(all: &SignIns, place: &Place) -> Details {
    match all.sign_in(place).shows {
        Shows::Row(details) => *details,
        other => panic!("{place:?} shows {other:?}"),
    }
}

pub fn rows(all: &SignIns) -> Vec<Row> {
    let groups = all.page(NOW).groups;
    groups.into_iter().flat_map(|group| group.rows).collect()
}

/// The only row.
pub fn only(all: &SignIns) -> Row {
    let mut rows = rows(all);
    assert_eq!(rows.len(), 1, "{rows:#?}");
    rows.remove(0)
}

/// The names of the computers of each row.
pub fn on(all: &SignIns) -> Vec<Vec<String>> {
    let names = |row: Row| {
        (row.lines.iter())
            .map(|line| line.computer.name.to_string())
            .collect()
    };
    rows(all).into_iter().map(names).collect()
}

pub fn the_call(orders: Orders) -> Call {
    let Orders { asks, mut calls } = orders;
    assert!(asks.is_empty() && calls.len() == 1, "{asks:?} {calls:?}");
    calls.remove(0)
}

pub fn params(call: &Call) -> Value {
    serde_json::from_str(&call.params).expect("JSON")
}

/// How far the last change of this sign-in is.
pub fn change(all: &SignIns, place: &Place) -> Option<ChangeState> {
    all.sign_in(place).change.map(|change| change.state)
}

/// The page of this sign-in is open, and its computer offers these plans.
pub fn visited(all: &mut SignIns, place: &Place, body: &[u8]) {
    let orders = all.visit(place);
    let ask = the_prices_of(&orders);
    assert_eq!(all.heard(ask, Came::Answer(body), NOW), Heard::default());
}

/// Random numbers that are the same in every run (SplitMix64).
pub struct Random(pub u64);

impl Random {
    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    pub fn one_of<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

/// Runs a test with many random cases. A failing one says which it was.
pub fn cases(count: u64, mut run: impl FnMut(&mut Random)) {
    struct Name(u64);
    impl Drop for Name {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!("this was case {}", self.0);
            }
        }
    }
    for case in 0..count {
        let _name = Name(case);
        run(&mut Random(case.wrapping_mul(0xD6E8_FEB8_6659_FD93)));
    }
}
