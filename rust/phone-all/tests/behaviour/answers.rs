//! Recorded answers to the two questions about models, as the services that own them have written them down for the apps. Several toy
//! computers answer with them.

use phone_feature::Call;
use phone_feature::world::Said;
use serde_json::{Value, json};

/// `route.head_choices` of Model Routing: `test-vectors/route-head-choices-v1/with-tiers.json`, the reply.
pub const CHOICES: &str = r#"{"result":{"catalog_version":"41","models":[{"billing":"subscription","default_variant":"high","model":"a-head","pin_only":false,"provider":"openai","service_tiers":["fast","standard"],"variants":["high","low","medium","xhigh"]},{"billing":"subscription","model":"pinned","pin_only":true,"provider":"openai","service_tiers":["fast","standard"],"variants":["high","low","medium","xhigh"]}],"runner_module":"thalamus-harness"}}"#;

/// `display.model_names` of the chats' service: out of `phone-reader-model-names-v1/01-names.json`, the reply. An empty row is a model
/// that the computer can't name.
pub const NAMES: &str = r#"{"result":{"models":{"anthropic-platform/claude-sonnet-4-5:high":{"name":"Claude Sonnet 4.5 (latest)","provider":"Anthropic","variant":"high"},"anthropic/claude-sonnet-4-5":{"name":"Claude Sonnet 4.5 (latest)","provider":"Anthropic"},"claude-sonnet-4-5":{},"cloudflare-workers-ai/@cf/cloudflare/clef":{"name":"Clef"},"openai/gpt-6.1-sol:xhigh":{"name":"GPT-6.1 Sol","provider":"OpenAI","variant":"xhigh"},"poe/google/veo-3":{}}}}"#;

/// Those that every harness of a toy computer runs, beside one that carries the harness in its name and one that only a person takes.
/// The first one has no name anywhere.
pub fn choices(harness: &str) -> Vec<(String, bool)> {
    vec![
        (format!("only-{harness}"), true),
        ("claude-sonnet-4-5".to_owned(), false),
        (format!("large-{harness}"), false),
    ]
}

pub const PROVIDER: &str = "anthropic";

/// What this computer calls a model of [`choices`].
pub fn name(id: &str) -> Option<String> {
    let model = id.strip_prefix("anthropic/")?;
    match model {
        "claude-sonnet-4-5" => Some("Claude Sonnet 4.5 (latest)".to_owned()),
        _ if model.starts_with("large-") => Some(format!("Large {}", &model[6..])),
        _ => None,
    }
}

/// The answer to one of the two. `None` for any other question, and a word for one that no computer would take.
pub fn answer(call: &Call) -> Option<Result<Said, String>> {
    let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
    let body = match (call.service, call.operation) {
        ("striatum", "route.head_choices") => {
            let module = params["runner_module"].as_str().unwrap_or_default();
            let harness = params["harness"].as_str().unwrap_or(module);
            let is_right = match harness {
                "broca" => module == "broca" && params.get("harness").is_none(),
                _ => module == "thalamus-harness",
            };
            if !is_right {
                return Some(Err(format!("no computer runs {params}")));
            }
            let mut body: Value = serde_json::from_str(CHOICES).expect("it's JSON");
            let row = body["result"]["models"][0].clone();
            let rows = choices(harness).into_iter().map(|(model, by_hand)| {
                let mut row = row.clone();
                row["model"] = json!(model);
                row["provider"] = json!(PROVIDER);
                row["pin_only"] = json!(by_hand);
                row
            });
            body["result"]["models"] = rows.collect();
            body
        }
        ("occipital", "display.model_names") => {
            let ids = params["ids"].as_array().cloned().unwrap_or_default();
            if ids.is_empty() || ids.len() > 64 {
                return Some(Err(format!("{} names at once", ids.len())));
            }
            let mut body: Value = serde_json::from_str(NAMES).expect("it's JSON");
            let named = ids.iter().filter_map(Value::as_str).map(|id| {
                let its = name(id).map_or(json!({}), |name| json!({ "name": name }));
                (id.to_owned(), its)
            });
            body["result"]["models"] = Value::Object(named.collect());
            body
        }
        _ => return None,
    };
    Some(Ok(Said::Body(body.to_string().into())))
}
