//! The name of a model in words, made of the id that the computers use for it.

use std::sync::Arc;

/// A model as a person reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelName {
    /// Who offers it, such as "Anthropic". `None` if the id doesn't say it.
    pub provider: Option<Arc<str>>,
    /// Its name, such as "Claude Opus 5.5" or "GPT-6.1 Sol".
    pub name: Arc<str>,
}

impl ModelName {
    /// The name for a narrow place. The family is dropped where every model of the provider has it.
    pub fn short(&self) -> &str {
        self.name.strip_prefix("Claude ").unwrap_or(&self.name)
    }

    /// Reads `provider/model`. There can be more between the two, such as the account that pays for it, and nobody needs
    /// to read that.
    pub(crate) fn of(id: &str) -> Self {
        let model = id.rsplit('/').next().unwrap_or(id);
        Self {
            provider: id
                .split_once('/')
                .filter(|(provider, _)| !provider.is_empty())
                .map(|(provider, _)| provider_name(provider).into()),
            name: words(model).unwrap_or_else(|| id.to_owned()).into(),
        }
    }
}

fn provider_name(id: &str) -> String {
    let known = match id.to_lowercase().as_str() {
        "openai" => "OpenAI",
        "xai" => "xAI",
        "deepseek" => "DeepSeek",
        _ => return capitalized(&id.replace('_', " ")),
    };
    known.to_owned()
}

/// "claude-opus-5-5" becomes "Claude Opus 5.5", and "gpt-6.1-sol" becomes "GPT-6.1 Sol": numbers that follow each other
/// are one version. `None` if there is no word in it.
fn words(model: &str) -> Option<String> {
    let mut words: Vec<String> = Vec::new();
    let mut after_number = false;
    for part in model.split('-').filter(|part| !part.is_empty()) {
        let is_number = part.chars().all(|c| c.is_numeric() || c == '.');
        match words.last_mut() {
            Some(last) if is_number && after_number => {
                last.push('.');
                last.push_str(part);
            }
            Some(last) if is_number && last == "GPT" => {
                last.push('-');
                last.push_str(part);
            }
            _ if part.eq_ignore_ascii_case("gpt") => words.push("GPT".to_owned()),
            _ => words.push(capitalized(part)),
        }
        after_number = is_number;
    }
    (!words.is_empty()).then(|| words.join(" "))
}

fn capitalized(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}
