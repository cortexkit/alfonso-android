use phone_wire::services::PREFRONTAL;

use super::{json, sample};

/// The service has had another id before, and a call to that one reaches nobody.
#[test]
fn a_call_names_the_service_as_a_computer_does() {
    let recorded = json(sample!("agent-archive-v1/roundtrip.json"));
    assert_eq!(recorded[0]["principal"]["module_id"], PREFRONTAL);
}
