//! What an answer to `route.head_choices` says: the models that a Fonso can run, with what they offer.

use std::sync::Arc;

use serde_json::Value;

pub use phone_programs::ModelsWhy;

/// A model that can be chosen, in the words of the computer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Listed {
    /// Who offers it, by its id.
    pub provider: Arc<str>,
    /// The model, by its id there.
    pub model: Arc<str>,
    /// It's there for a person to choose, and is never taken by itself.
    pub only_by_hand: bool,
    /// Each use of it costs money, instead of counting against a subscription.
    pub per_token: bool,
    /// The efforts that it takes, each once, in the computer's order.
    pub variants: Vec<Arc<str>>,
    /// The effort that is sent when nobody chooses one.
    pub default_variant: Option<Arc<str>>,
    /// The speeds that the person's accounts can use for it, each once, in the computer's order.
    pub service_tiers: Vec<Arc<str>>,
}

/// Why there's nothing to choose, with the program that the sentence about it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Empty {
    /// Why.
    pub why: ModelsWhy,
    /// What people call the program that runs the Fonso.
    pub program: Arc<str>,
}

/// An answer about the models.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Models {
    /// All of them.
    pub models: Vec<Listed>,
    /// Why there are none. It counts only without models. **`None` also for a program that has no name for people,** because there's no
    /// sentence without one.
    pub empty: Option<Empty>,
}

/// `None` if it isn't an answer to `route.head_choices`. A row without a provider or a model is left out.
pub fn read_models(body: &[u8]) -> Option<Vec<Listed>> {
    let whole: Value = serde_json::from_slice(body).ok()?;
    let answer = whole.get("result").unwrap_or(&whole);
    let rows = answer.get("models")?.as_array()?;
    Some(rows.iter().filter_map(listed).collect())
}

fn listed(row: &Value) -> Option<Listed> {
    let word = |name| word(row.get(name)?);
    let words = |name| {
        let mut words: Vec<Arc<str>> = Vec::new();
        let all = row.get(name).and_then(Value::as_array);
        for word in all.into_iter().flatten().filter_map(self::word) {
            if !words.contains(&word) {
                words.push(word);
            }
        }
        words
    };
    Some(Listed {
        provider: word("provider")?,
        model: word("model")?,
        only_by_hand: row.get("pin_only").and_then(Value::as_bool) == Some(true),
        per_token: row.get("billing").and_then(Value::as_str) == Some("per_token"),
        variants: words("variants"),
        default_variant: word("default_variant"),
        service_tiers: words("service_tiers"),
    })
}

fn word(value: &Value) -> Option<Arc<str>> {
    let word = value.as_str().filter(|word| !word.trim().is_empty());
    word.map(Into::into)
}
