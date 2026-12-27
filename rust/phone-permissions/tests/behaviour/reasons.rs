//! A newer computer also says why something was refused (`causes`). Until the page shows that, it changes nothing.

use crate::{
    recorded::{page, revoked},
    support::*,
};

fn sample(name: &str) -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/causes-cingulate-v1")
        .join(name);
    serde_json::from_slice(&std::fs::read(path).expect("a sample")).expect("JSON")
}

fn without_causes(of: &Value) -> Value {
    match of {
        Value::Object(members) => (members.iter())
            .filter(|(name, _)| *name != "causes")
            .map(|(name, value)| (name.clone(), without_causes(value)))
            .collect(),
        Value::Array(all) => all.iter().map(without_causes).collect(),
        other => other.clone(),
    }
}

#[test]
fn a_module_that_says_why_it_keeps_a_permission_gives_the_same_row() {
    let cases = sample("module-removals.json");
    let cases = cases.as_array().expect("cases");
    assert!(cases.len() > 3);
    for case in cases {
        let request = &case["request"]["params"];
        let with = &case["reply"]["result"];
        let before = without_causes(with);
        assert_ne!(*with, before, "{}", case["case"]);
        assert_eq!(
            revoked(request, with),
            revoked(request, &before),
            "{}",
            case["case"]
        );
    }
}

#[test]
fn a_module_that_says_why_its_list_is_missing_gives_the_same_page() {
    let sample = sample("module-list-unread.json");
    let with = &sample["reply"]["result"];
    let before = without_causes(with);
    assert_ne!(*with, before);
    assert_eq!(page(with), page(&before));
}
