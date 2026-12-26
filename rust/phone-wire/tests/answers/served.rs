use phone_wire::read_served_time;
use serde_json::{Value, json};

use super::bytes;

/// The one moment stands in another place in each answer.
#[test]
fn every_answer_about_approvals_says_the_computers_time() {
    let card = |at: i64| json!({"elicitationId": "el_1", "servedAtMs": at});
    let time = |body: Value| read_served_time(&bytes(&body));
    assert_eq!(time(json!({"result": card(5)})), Some(5));
    assert_eq!(time(card(5)), Some(5));
    let answer = json!({"result": {"ok": true, "elicitation": card(6)}});
    assert_eq!(time(answer), Some(6));
    let notice = json!({"type": "changed", "card": card(7), "cursor": {}});
    assert_eq!(time(notice), Some(7));
    let strange = json!({"servedAtMs": "soon"});
    let list = json!({"records": [card(8), strange, card(9), {}], "revision": "r"});
    assert_eq!(time(json!({ "result": list })), Some(9));
    for nothing in [
        json!({"records": [], "revision": "r"}),
        json!({"type": "reread"}),
        json!({"unchanged": true}),
        strange,
        json!([1]),
    ] {
        assert_eq!(time(nothing.clone()), None, "{nothing}");
    }
}
