//! Small readers of JSON that take what they can and never stop at the rest.

use serde_json::{Map, Value};

/// A text that isn't blank.
pub(crate) fn text(from: &Value, name: &str) -> Option<String> {
    let text = from.get(name)?.as_str()?;
    (!text.trim().is_empty()).then(|| text.to_owned())
}

/// The items of a member that is a list, or none.
pub(crate) fn list<'a>(from: &'a Value, name: &str) -> &'a [Value] {
    let list = from.get(name).and_then(Value::as_array);
    list.map_or(&[], Vec::as_slice)
}

/// A member, unless it's missing or null.
pub(crate) fn there<'a>(from: &'a Value, name: &str) -> Option<&'a Value> {
    from.get(name).filter(|value| !value.is_null())
}

/// Whether an object has only these members. A null says nothing, so it doesn't count.
pub(crate) fn has_only(from: &Map<String, Value>, names: &[&str]) -> bool {
    let mut members = from.iter();
    members.all(|(name, value)| value.is_null() || names.contains(&name.as_str()))
}

/// The body of an answer, out of its `{"result": ...}` if it stands in one.
pub(crate) fn body(bytes: &[u8]) -> Option<Value> {
    let mut whole: Value = serde_json::from_slice(bytes).ok()?;
    match whole.get_mut("result") {
        Some(result) => Some(result.take()),
        None => Some(whole),
    }
}
