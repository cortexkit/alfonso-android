use serde_json::{Map, Value};

/// How many fresh requests may follow a temporary refusal of `route.select`.
pub const ROUTE_RETRIES: u8 = 3;

/// The pause in milliseconds before asking `route.select` again. Other operations do not use this rule.
pub fn route_retry_delay(code: &str, detail: Option<&Map<String, Value>>) -> Option<i64> {
    let detail = detail.filter(|_| code == "routing_not_ready")?;
    if detail.get("retryable") != Some(&Value::Bool(true)) {
        return None;
    }
    let delay = detail
        .get("retry_after_ms")
        .and_then(Value::as_i64)
        .filter(|delay| (250..=10_000).contains(delay));
    Some(delay.unwrap_or(1_000))
}
