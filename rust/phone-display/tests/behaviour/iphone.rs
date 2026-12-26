//! Rules that the iPhone's app has tests for, too. Each test has the name that it has in that app, where a "chip" is the plain row.

use std::collections::BTreeMap;
use std::sync::Arc;

use occipital_registry::view::tool_catalog_digest;
use phone_display::*;
use serde_json::{Value, json};

use crate::phone::{Fate, Phone, chat, want};
use crate::support::{command, recorded, template, template_with, view, words};

pub const PIN: &str = "tp1:bash:one:1";

/// The row of a command: its end needs the record, and its last lines need the end of what it began.
pub const ROW: &str = r#"
<ToolHeader icon="terminal" title={input.command}>
<Slot width="short" needs={view.record}>
<Badge text={view.record.exitCode == 0 ? "Done" : "Failed"} />
</Slot>
</ToolHeader>

<Slot width="fill" lines={2} box="code" needs={view.record}>
<ToolText text={Text(view.record.exitCode)} font="mono" size="small" maxLines={2} />
</Slot>
"#;

/// A phone whose computer has one view with this row.
pub fn phone_with(row: (String, Vec<u8>)) -> Phone {
    let views = [(PIN.to_owned(), view(1, Some(&row.0), None))].into();
    let mut phone = Phone::with(views, [row].into());
    phone.opens(&[PIN]);
    phone
}

fn ls() -> Call {
    command(json!({ "command": "ls" }))
}

fn done() -> Call {
    recorded(ls(), json!({ "exitCode": 0 }))
}

fn is_a_chip_with(mut phone: Phone, pin: Option<&str>, call: Call) {
    phone.shows_rows(vec![want("call", pin, call, true)]);
    phone.comes_to_rest();
    let row = phone.row("call");
    assert_eq!(row.card, None);
    assert_eq!(row.form, Form::default());
}

fn is_a_chip(row: (String, Vec<u8>)) {
    is_a_chip_with(phone_with(row), Some(PIN), done());
}

/// A computer that says this about the pin.
fn says(answer: Value) -> Phone {
    let mut phone = Phone::with([(PIN.to_owned(), answer)].into(), BTreeMap::new());
    phone.opens(&[PIN]);
    phone
}

#[test]
fn a_good_template_draws_the_row() {
    let mut phone = phone_with(template("tool_row", ROW));
    phone.comes_to_rest();
    phone.shows_rows(vec![want("call", Some(PIN), done(), true)]);
    let card = phone.card("call");
    assert_eq!(card.title, "ls");
    assert_eq!(words(&card.end.as_ref().unwrap().parts), "Done");
    assert_eq!(words(card.below.as_ref().unwrap()), "0");
    assert_eq!(phone.row("call").form.below, Below::Code { lines: 2 });
}

#[test]
fn no_schema_pin_is_a_chip() {
    is_a_chip_with(phone_with(template("tool_row", ROW)), None, done());
}

#[test]
fn no_input_is_a_chip() {
    let call = Call {
        input: None,
        ..done()
    };
    is_a_chip_with(phone_with(template("tool_row", ROW)), Some(PIN), call);
}

#[test]
fn unknown_view_is_a_chip() {
    is_a_chip_with(says(json!("unknown")), Some(PIN), done());
}

#[test]
fn unavailable_view_is_a_chip() {
    is_a_chip_with(says(json!("unavailable")), Some(PIN), done());
}

#[test]
fn page_without_row_is_a_chip() {
    let page = template("tool_page", r#"<Hint text="Nothing" />"#);
    let views = [(PIN.to_owned(), view(1, None, Some(&page.0)))].into();
    let mut phone = Phone::with(views, [page].into());
    phone.opens(&[PIN]);
    is_a_chip_with(phone, Some(PIN), done());
}

#[test]
fn no_row_digest_is_a_chip() {
    is_a_chip_with(says(view(1, None, None)), Some(PIN), done());
}

#[test]
fn uncached_template_is_a_chip() {
    let (digest, _) = template("tool_row", ROW);
    is_a_chip_with(says(view(1, Some(&digest), None)), Some(PIN), done());
}

#[test]
fn wrong_schema_is_a_chip() {
    is_a_chip(template_with("tool_row", ROW, |document| {
        document.insert("schema".into(), json!("occipital.template/2"));
    }));
}

#[test]
fn wrong_catalog_is_a_chip() {
    is_a_chip(template_with("tool_row", ROW, |document| {
        document["catalog"]["version"] = json!("1.9");
    }));
}

#[test]
fn wrong_tool_catalog_digest_is_a_chip() {
    is_a_chip(template_with("tool_row", ROW, |document| {
        document["catalog"]["digest"] = json!(format!("sha256:{}", "0".repeat(64)));
    }));
}

#[test]
fn reply_catalog_alias_cannot_admit_a_tool_row() {
    is_a_chip(template_with("tool_row", ROW, |document| {
        document["catalog"] = json!({ "version": "1.0", "digest": tool_catalog_digest() });
    }));
}

#[test]
fn wrong_profile_is_a_chip() {
    is_a_chip(template(
        "tool_page",
        r#"<Hint text="A page in the place of a row" />"#,
    ));
}

#[test]
fn unknown_dialect_is_a_chip() {
    is_a_chip(template_with("tool_row", ROW, |document| {
        document.insert("executionDialect".into(), json!("1.7"));
    }));
}

#[test]
fn nonempty_reads_are_a_chip() {
    is_a_chip(template_with("tool_row", ROW, |document| {
        document.insert("reads".into(), json!(["session.list"]));
    }));
}

#[test]
fn mismatched_canonical_digest_is_a_chip() {
    let (digest, _) = template("tool_row", ROW);
    let (_, other) = template("tool_row", &ROW.replace("Done", "All is well"));
    let phone = phone_with((digest, other));
    is_a_chip_with(phone, Some(PIN), done());
}

#[test]
fn rejected_evaluation_is_a_chip() {
    // It needs a title, and this call has none.
    let call = recorded(command(json!({})), json!({ "exitCode": 0 }));
    is_a_chip_with(phone_with(template("tool_row", ROW)), Some(PIN), call);
}

#[test]
fn a_call_without_a_key_draws_rich_with_needs_not_kept_and_makes_no_reads() {
    let mut phone = phone_with(template("tool_row", ROW));
    phone.comes_to_rest();
    let asked = phone.asked.len();
    phone.shows_rows(vec![want("call", Some(PIN), ls(), true)]);
    phone.comes_to_rest();
    let card = phone.card("call");
    assert_eq!((&*card.title, &card.end), ("ls", &None));
    assert_eq!(phone.asked.len(), asked);
}

#[test]
fn identical_rich_calls_never_share_their_filled_tree() {
    let mut phone = phone_with(template("tool_row", ROW));
    phone.comes_to_rest();
    phone.shows_rows(vec![
        want("one", Some(PIN), done(), true),
        want("two", Some(PIN), ls(), true),
    ]);
    assert!(phone.card("one").end.is_some());
    assert_eq!(phone.card("two").end, None);
}

#[test]
fn a_late_record_with_schema_field_fills_without_changing_height() {
    let mut phone = phone_with(template("tool_row", ROW));
    phone.comes_to_rest();
    phone.shows_rows(vec![want("call", Some(PIN), ls(), true)]);
    let before = phone.row("call").form;
    phone.shows_rows(vec![want("call", Some(PIN), done(), true)]);
    assert!(phone.card("call").end.is_some());
    assert_eq!(phone.row("call").form, before);
}

#[test]
fn undeclared_record_field_does_not_change_the_drawn_row_or_height() {
    let mut phone = phone_with(template("tool_row", ROW));
    phone.comes_to_rest();
    phone.shows_rows(vec![want("call", Some(PIN), done(), true)]);
    let (before, shows) = (phone.row("call").clone(), phone.shows);
    let call = recorded(ls(), json!({ "exitCode": 0, "surprise": "new" }));
    phone.shows_rows(vec![want("call", Some(PIN), call, true)]);
    assert_eq!((phone.row("call"), phone.shows), (&before, shows));
}

#[test]
fn a_start_record_alone_refills_a_prepared_row_at_the_same_frames() {
    let source = r#"<ToolHeader icon="terminal" title={input.command}>
<Slot width="short" needs={view.start}>
<Badge text="Under way" />
</Slot>
</ToolHeader>"#;
    let mut phone = phone_with(template("tool_row", source));
    phone.comes_to_rest();
    let mut call = ls();
    (call.end, call.runs) = (None, true);
    phone.shows_rows(vec![want("call", Some(PIN), call.clone(), true)]);
    let made = phone.cards.made();
    call.start = Some(Arc::new(json!({ "path": "src" })));
    phone.shows_rows(vec![want("call", Some(PIN), call, true)]);
    // Without a result the end of the line stays with the plain word, whatever the start says.
    assert_eq!(phone.cards.made(), made + 1);
    assert_eq!(phone.card("call").end, None);
}

#[test]
fn a_new_revision_keeps_the_displayed_row_until_it_is_made_anew() {
    let mut phone = phone_with(template("tool_row", ROW));
    phone.comes_to_rest();
    phone.shows_rows(vec![want("call", Some(PIN), done(), true)]);

    let better = template("tool_row", &ROW.replace("Done", "All is well"));
    let computer = phone.computers.values_mut().next().unwrap();
    computer
        .views
        .insert(PIN.into(), view(2, Some(&better.0), None));
    computer.templates.extend([better]);
    // Another chat is opened, and its question names what the phone has.
    let other = ChatId("other".into());
    phone.opens_at(other, crate::phone::studio(), &[PIN]);
    phone.comes_to_rest();
    let end = |phone: &Phone| words(&phone.card("call").end.as_ref().unwrap().parts);
    assert_eq!(end(&phone), "Done");
    // Also when something about the call changes while the person looks at it.
    let mut call = done();
    call.output_bytes = Some(99);
    phone.shows_rows(vec![want("call", Some(PIN), call.clone(), true)]);
    assert_eq!(end(&phone), "Done");
    phone.shows_rows(vec![want("call", Some(PIN), call.clone(), false)]);
    phone.shows_rows(vec![want("call", Some(PIN), call, true)]);
    assert_eq!(end(&phone), "All is well");
}

#[test]
fn held_and_out_of_order_views_keep_the_newest_revision() {
    let mut phone = phone_with(template("tool_row", ROW));
    phone.comes_to_rest();
    let old = template("tool_row", &ROW.replace("Done", "Long ago"));
    let computer = phone.computers.values_mut().next().unwrap();
    computer
        .views
        .insert(PIN.into(), view(0, Some(&old.0), None));
    computer.templates.extend([old]);
    phone.opens(&[PIN]);
    phone.comes_to_rest();
    phone.shows_rows(vec![want("call", Some(PIN), done(), true)]);
    assert_eq!(
        words(&phone.card("call").end.as_ref().unwrap().parts),
        "Done"
    );
    assert_eq!(phone.store.views[0].revision, 1);
}

#[test]
fn unavailable_and_unknown_codes_never_immediately_retry() {
    for fate in [Fate::Nothing, Fate::Nonsense] {
        let mut phone = phone_with(template("tool_row", ROW));
        phone.answer(0, fate);
        phone.shows_rows(vec![want("call", Some(PIN), done(), true)]);
        phone.waits(3_600_000);
        assert_eq!(phone.asked.len(), 1);
        // A fresh opening of the chat asks again.
        phone.opens(&[PIN]);
        assert_eq!(phone.asked.len(), 2);
    }
}

#[test]
fn templates_are_cached_only_after_the_published_canonical_hash_matches() {
    let (digest, _) = template("tool_row", ROW);
    let (_, other) = template("tool_row", &ROW.replace("Done", "All is well"));
    let mut phone = phone_with((digest, other));
    phone.comes_to_rest();
    assert!(phone.store.templates.is_empty());
}

#[test]
fn bad_disk_entries_are_discarded_and_unreferenced_templates_are_dropped() {
    let row = template("tool_row", ROW);
    let mut phone = phone_with(row.clone());
    phone.comes_to_rest();
    phone
        .store
        .templates
        .insert(row.0, b"{\"broken\":".to_vec());
    phone
        .store
        .templates
        .insert("sha256:nobody".into(), Vec::new());
    phone.starts_again();
    assert_eq!(phone.deleted, ["sha256:nobody"]);
    phone.event(Event::Answers(crate::phone::studio()));
    phone.opens(&[PIN]);
    phone.comes_to_rest();
    phone.shows_rows(vec![want("call", Some(PIN), done(), true)]);
    assert!(phone.row("call").card.is_some());
}

#[test]
fn disk_restores_first_paint_data() {
    let mut phone = phone_with(template("tool_row", ROW));
    phone.comes_to_rest();
    phone.starts_again();
    // No computer answers.
    phone.opens(&[PIN]);
    phone.shows_rows(vec![want("call", Some(PIN), done(), true)]);
    assert!(!phone.screen().is_ready);
    assert!(phone.screen().rows.is_empty());
    while phone.reading.is_some() {
        phone.reads();
    }
    assert!(phone.screen().is_ready);
    assert_eq!(phone.shows, 1);
    assert!(phone.row("call").card.is_some());
}

/// The chat isn't kept waiting by a slow store, and the row that came first keeps its height.
#[test]
fn live_to_stored_stays_a_chip_until_there_is_room() {
    let mut phone = phone_with(template("tool_row", ROW));
    phone.comes_to_rest();
    phone.starts_again();
    phone.opens(&[PIN]);
    phone.shows_rows(vec![want("call", Some(PIN), done(), true)]);
    phone.waits(49);
    assert!(!phone.screen().is_ready);
    phone.waits(1);
    assert!(phone.screen().is_ready);
    assert_eq!(phone.row("call").card, None);
    phone.comes_to_rest();
    // It gets the line of the card, and the box below it has no place.
    assert_eq!(phone.row("call").form, Form::default());
    assert_eq!(phone.card("call").below, None);
    assert!(phone.card("call").end.is_some());
    phone.event(Event::Closed(chat()));
}
