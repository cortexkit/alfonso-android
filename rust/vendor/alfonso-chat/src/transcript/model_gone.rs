//! The model a Fonso is set to can't answer any more, as its runner says when
//! it refuses a message, ends one that waited, or ends a run.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The choice under a message that ended for this: it opens the list of models.
pub const CHOOSE_MODEL: &str = "Choose a model\u{2026}";

/// Which of the two ends it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelEnd {
    /// No key or sign-in is left that the model could run on.
    NotSignedIn,
    /// The model itself is gone, such as one its provider retired.
    Unknown,
}

impl ModelEnd {
    /// What the runner's `code` says of the model; none for every other code.
    pub fn of(code: &str) -> Option<Self> {
        match code {
            "provider_not_signed_in" => Some(Self::NotSignedIn),
            "model_unknown" => Some(Self::Unknown),
            _ => None,
        }
    }

    /// Why nothing was answered, to stand inside a sentence.
    pub fn why(self) -> &'static str {
        match self {
            Self::NotSignedIn => "no key or sign-in is left for this Fonso\u{2019}s model",
            Self::Unknown => "this Fonso\u{2019}s model isn\u{2019}t available any more",
        }
    }

    /// The same as a sentence of its own.
    pub fn sentence(self) -> &'static str {
        match self {
            Self::NotSignedIn => "No key or sign-in is left for this Fonso\u{2019}s model.",
            Self::Unknown => "This Fonso\u{2019}s model isn\u{2019}t available any more.",
        }
    }
}

/// Such an end, with the model it was about.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelGone {
    pub end: ModelEnd,
    /// The provider's id and the model's, where the runner named both. The
    /// Fonso may be set to another model by now, so without them the end says
    /// nothing about the model it has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<(String, String)>,
}

impl ModelGone {
    /// What the runner's `code` says, with the model its `detail` names.
    pub fn of(code: Option<&str>, detail: Option<&Value>) -> Option<Self> {
        let named = |member: &str| {
            let id = detail?.get(member)?.as_str()?;
            (!id.is_empty()).then(|| id.to_owned())
        };
        Some(Self {
            end: ModelEnd::of(code?)?,
            model: named("provider").zip(named("model")),
        })
    }

    /// Whether it was about exactly this model.
    pub fn is_about(&self, provider: &str, model: &str) -> bool {
        self.model
            .as_ref()
            .is_some_and(|(p, m)| p == provider && m == model)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// The details here are made by hand after the runner's description of
    /// them; there is no recording of either end yet.
    #[test]
    fn each_code_has_its_words_and_names_its_model_only_when_both_ids_came() {
        let detail = json!({"provider": "openai-platform", "model": "gpt-6-luna"});
        let gone = ModelGone::of(Some("provider_not_signed_in"), Some(&detail)).unwrap();
        assert_eq!(gone.end, ModelEnd::NotSignedIn);
        assert!(gone.is_about("openai-platform", "gpt-6-luna"));
        assert!(!gone.is_about("openai", "gpt-6-luna"));

        let gone = ModelGone::of(Some("model_unknown"), Some(&json!({"model": "m"}))).unwrap();
        assert_eq!((gone.end, gone.model), (ModelEnd::Unknown, None));
        assert_eq!(ModelGone::of(Some("account_selection_final"), None), None);
        assert_eq!(ModelGone::of(None, Some(&detail)), None);
        for end in [ModelEnd::NotSignedIn, ModelEnd::Unknown] {
            let words = format!("{}.", crate::phrases::capitalized(end.why()));
            assert_eq!(end.sentence(), words);
        }
    }
}
