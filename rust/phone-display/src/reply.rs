//! The two questions, `display.views` and `display.template`, and their answers.

use std::collections::BTreeMap;

use alfonso_chat::tool_display::{PinView, View, ViewAnswer, views};
use phone_wire::services::OCCIPITAL;
use serde::Deserialize;
use serde_json::{json, value::RawValue};

use crate::events::{Ask, Body, Digest, Pin};
use crate::limits::ANSWER;
use crate::template::Document;

/// Asks for the views of these pins. `held` has the revisions that the phone has already: a view that isn't better is left out
/// of the answer.
pub(crate) fn ask_views(pins: &[Pin], held: &BTreeMap<Pin, u64>) -> Ask {
    let mut params = json!({ "pins": pins.iter().map(|pin| &**pin).collect::<Vec<_>>() });
    if !held.is_empty() {
        let held = held
            .iter()
            .map(|(pin, revision)| (pin.to_string(), json!(revision)));
        params["held"] = serde_json::Value::Object(held.collect());
    }
    Ask {
        service: OCCIPITAL,
        operation: "display.views",
        params: params.to_string(),
    }
}

pub(crate) fn ask_template(digest: &Digest) -> Ask {
    Ask {
        service: OCCIPITAL,
        operation: "display.template",
        params: json!({ "digest": &**digest }).to_string(),
    }
}

/// What the answer says about a pin.
#[derive(Debug)]
pub(crate) enum Said {
    View(Box<View>),
    /// Its maker has no card for it.
    None,
    /// The computer doesn't know yet, or what it says can't be read.
    Nothing,
}

/// What the answer says about each of these pins. One that isn't in it has nothing better than the phone. `None` if it isn't an
/// answer at all.
pub(crate) fn read_views(body: &Body, pins: &[Pin]) -> Option<Vec<(Pin, Said)>> {
    let body = enveloped(body)?;
    let mut answer = views(&body).ok()?;
    let unread = std::mem::take(&mut answer.skipped);
    let said = pins.iter().filter_map(|pin| {
        let said = match answer.values.remove(&**pin) {
            Some(ViewAnswer::Kept(PinView::View(view))) => Said::View(view.into()),
            Some(ViewAnswer::Kept(PinView::Unknown)) => Said::None,
            Some(ViewAnswer::Unavailable) => Said::Nothing,
            None if unread.iter().any(|line| is_about(line, pin)) => Said::Nothing,
            None => return None,
        };
        Some((pin.clone(), said))
    });
    Some(said.collect())
}

/// The shared reader says what it couldn't read as `pin: why`.
fn is_about(line: &str, pin: &Pin) -> bool {
    line.strip_prefix(&**pin)
        .is_some_and(|rest| rest.starts_with(": "))
}

/// The template with this digest. `None` for a refusal, and for any other bytes than those that the digest names.
pub(crate) fn read_template(body: &Body, digest: &Digest) -> Option<Document> {
    /// The document has to be read where it stands: a member that comes twice in it is a fault, and any other reader would
    /// hide it.
    #[derive(Deserialize)]
    struct Answer<'a> {
        #[serde(borrow)]
        template: &'a RawValue,
    }
    #[derive(Deserialize)]
    struct Whole<'a> {
        #[serde(borrow)]
        result: Answer<'a>,
    }
    let body = enveloped(body)?;
    let whole: Whole<'_> = serde_json::from_slice(&body).ok()?;
    Document::read(whole.result.template.get().as_bytes(), digest)
}

/// The body comes bare or inside `{"result": ...}`. The shared reader knows only the second form.
fn enveloped(body: &Body) -> Option<std::borrow::Cow<'_, [u8]>> {
    #[derive(Deserialize)]
    struct Form<'a> {
        #[serde(borrow)]
        result: Option<&'a RawValue>,
        #[serde(borrow)]
        code: Option<&'a RawValue>,
    }
    if body.0.len() > ANSWER {
        return None;
    }
    let form: Form<'_> = serde_json::from_slice(&body.0).ok()?;
    if form.code.is_some() {
        return None;
    }
    Some(match form.result {
        Some(_) => body.0.as_slice().into(),
        None => [br#"{"result":"#, body.0.as_slice(), b"}"].concat().into(),
    })
}
