//! Names and origins of personas reported by Agent Coordination.

use std::sync::Arc;

use serde_json::Value;

/// A persona's display facts, separate from the id used to ask for it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PersonaInfo {
    /// What the computer calls the persona. The wire id never stands in for a title.
    pub title: Option<Arc<str>>,
    /// Where it comes from, when the computer says so.
    pub source: Option<PersonaSource>,
}

/// A persona named by a configuration or details reply, with the revision and title it can establish.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonaIdentity {
    /// What identifies it across the two replies. Never shown in place of a title.
    pub id: Arc<str>,
    /// A catalog version or private persona digest, when reported.
    pub version: Option<Arc<str>>,
    /// What the computer calls it, when reported.
    pub title: Option<Arc<str>>,
}

impl PersonaIdentity {
    /// Reads the flat configuration form or the details form with a nested source.
    pub fn read(value: &Value) -> Option<Self> {
        let version = text(value, "version").or_else(|| {
            let source = value.get("source")?;
            text(source, "version").or_else(|| text(source, "digest"))
        });
        Some(Self {
            id: text(value, "id")?,
            version,
            title: text(value, "title"),
        })
    }
}

/// Where a persona comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PersonaSource {
    /// The computer includes the persona.
    BuiltIn,
    /// The computer got it from a package.
    Package {
        /// The name of the package.
        name: Arc<str>,
        /// Its version, if the computer reports one.
        version: Option<Arc<str>>,
    },
    /// The computer says it comes from the workspace.
    Workspace,
}

impl PersonaInfo {
    /// Reads the display facts of a `persona` object or a row of `agent.persona_choices`.
    pub fn read(value: &Value) -> Option<Self> {
        let title = text(value, "title");
        let source = value.get("source").and_then(PersonaSource::read);
        (title.is_some() || source.is_some()).then_some(Self { title, source })
    }
}

impl PersonaSource {
    fn read(value: &Value) -> Option<Self> {
        match value.get("kind")?.as_str()? {
            "builtin" => Some(Self::BuiltIn),
            "catalog" => Some(Self::Package {
                name: text(value, "package")?,
                version: text(value, "version"),
            }),
            "workspace" => Some(Self::Workspace),
            _ => None,
        }
    }
}

fn text(value: &Value, name: &str) -> Option<Arc<str>> {
    let text = value.get(name)?.as_str()?.trim();
    (!text.is_empty()).then(|| text.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn persona_provenance_needs_an_explicit_source() {
        assert_eq!(PersonaInfo::read(&json!({"id": "local:notes"})), None);
        for (kind, source) in [
            ("builtin", PersonaSource::BuiltIn),
            ("workspace", PersonaSource::Workspace),
        ] {
            let info = PersonaInfo::read(&json!({"title": 5, "source": {"kind": kind}}));
            assert_eq!(
                info,
                Some(PersonaInfo {
                    title: None,
                    source: Some(source)
                })
            );
        }
    }
}
