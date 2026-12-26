//! The approvals page through the real outgoing queue, its storage and the service readers.

mod list;
mod random;
mod signed_world;

// Use the same cards and app harness as the page tests. Only some of their helpers are needed here.
#[allow(dead_code)]
#[path = "../../../phone-approval/tests/behaviour/choice_support.rs"]
mod choice_support;
#[allow(dead_code)]
#[path = "../../../phone-approval/tests/behaviour/signed_support.rs"]
mod signed_support;
#[allow(dead_code)]
#[path = "../../../phone-approval/tests/behaviour/support.rs"]
mod support;

const APPROVAL_FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../phone-approval/fixtures");
