//! A persona's configuration, before any Fonso exists to change it.

use phone_wire::PersonaInfo;
use serde_json::json;
use serde_json::value::RawValue;

use crate::{
    Configuration, Makeup, Page, Summary, json::Members, reading::answers::configuration_of,
};

/// A tab of the read-only preview.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PreviewTab {
    /// What tools the persona has.
    #[default]
    Tools,
    /// What flows it starts or offers.
    Flows,
    /// What skills it can use.
    Skills,
}

/// Why an answer cannot be used for the requested persona.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewError {
    /// The answer isn't a readable configuration.
    Unreadable,
    /// The answer describes a different persona or a different requested version.
    DifferentPersona,
}

/// One answer about the persona the person chose. It holds no draft and can never produce a save.
pub struct Preview {
    configuration: Configuration,
    summary: Summary,
}

impl Preview {
    /// The Agent Coordination operation for a preview.
    pub const OPERATION: &str = "agent.configuration";

    /// The same configuration question as for a Fonso, but with only the persona's selector.
    pub fn params(selector: &str) -> String {
        json!({"personaId": selector}).to_string()
    }

    /// Reads only the requested persona. The computer returns a private persona's id and version separately.
    ///
    /// # Errors
    ///
    /// Returns [`PreviewError`] for an unreadable answer or one for a different persona.
    pub fn read(selector: &str, body: &[u8]) -> Result<Self, PreviewError> {
        let answer = Members::of_answer(body).ok_or(PreviewError::Unreadable)?;
        let persona = answer
            .read::<&RawValue>("persona")
            .and_then(Members::of)
            .ok_or(PreviewError::Unreadable)?;
        let id = persona.text("id").ok_or(PreviewError::Unreadable)?;
        let same = match selector.rsplit_once('@') {
            Some((base, version)) if !base.is_empty() && !version.is_empty() => {
                id.as_ref() == base && persona.text("version").as_deref() == Some(version)
            }
            _ => id.as_ref() == selector,
        };
        if !same {
            return Err(PreviewError::DifferentPersona);
        }
        let configuration = configuration_of(&answer).ok_or(PreviewError::Unreadable)?;
        let whole_skills = |skills: &&crate::Skills| {
            skills.silent.is_empty()
                && skills.unreadable == 0
                && answer.object("skillInventory").is_some_and(|inventory| {
                    !inventory.has("unavailableSources")
                        || inventory.list("unavailableSources").is_some()
                })
        };
        let summary = Summary {
            tools: answer.list("capabilities").map_or(0, |list| list.len()),
            flows: answer.list("flows").map_or(0, |list| list.len()),
            skills: configuration
                .skills
                .as_ref()
                .filter(whole_skills)
                .map(|skills| skills.items.len()),
        };
        Ok(Self {
            configuration,
            summary,
        })
    }

    /// The title and source reported in the answer, not the wire selector.
    pub fn persona_info(&self) -> Option<&PersonaInfo> {
        self.configuration.persona_info.as_ref()
    }

    /// Counts for the hiring form; skills are counted only with a complete inventory.
    pub fn summary(&self) -> Summary {
        self.summary
    }

    /// The rows to look at, with no change, reset, or confirmation controls.
    pub fn page(&self, tab: PreviewTab) -> Page {
        Makeup::preview_page(&self.configuration, tab)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Row, Shortcut};
    use serde_json::Value;

    fn samples() -> Value {
        serde_json::from_str(include_str!(
            "../fixtures/agent-configuration-v1/samples.json"
        ))
        .expect("recorded configurations")
    }

    #[test]
    fn persona_preview_counts_only_a_whole_skill_inventory_and_has_no_row_actions() {
        let samples = samples();
        let selector = "@cortexkit/persona-swe-head";
        let read = |name: &str| {
            Preview::read(selector, samples[name]["reply"].to_string().as_bytes())
                .expect("configuration")
        };
        let partial = read("ability_flow").summary();
        assert!(partial.tools > 0 && partial.flows > 0);
        assert_eq!(partial.skills, None);
        assert_eq!(read("persona_defaults").summary().skills, None);

        let preview = read("plugin_pinned");
        assert_eq!(preview.summary().skills, Some(3));
        let mut seen = [false; 3];
        for tab in [PreviewTab::Tools, PreviewTab::Flows, PreviewTab::Skills] {
            for line in preview.page(tab).lines {
                match line.row {
                    Row::Tool(row) => {
                        seen[0] = true;
                        assert!(!row.can_change && !row.is_changed);
                    }
                    Row::Flow(row) => {
                        seen[1] = true;
                        assert!(!row.can_change && !row.is_changed);
                    }
                    Row::Skill(row) => {
                        seen[2] = true;
                        assert!(
                            row.offered.is_empty()
                                && row.back_to.is_none()
                                && row.confirm.is_none()
                        );
                        assert_eq!(row.shortcut, Shortcut::Settled);
                    }
                    Row::Running(_) => panic!("a persona can't have running copies"),
                    _ => {}
                }
            }
        }
        assert_eq!(seen, [true; 3]);
    }

    #[test]
    fn persona_preview_binds_private_versions_in_the_recorded_selector() {
        let samples = samples();
        let private = &samples["private_persona_configuration"];
        let selector = private["request"]["params"]["personaId"]
            .as_str()
            .expect("selector");
        let reply = private["reply"].to_string();
        let preview = Preview::read(selector, reply.as_bytes()).expect("matching private persona");
        assert_eq!(
            preview
                .persona_info()
                .and_then(|info| info.title.as_deref()),
            Some("Config Notes")
        );
        assert_eq!(
            Preview::read("local:persona-config-notes@other", reply.as_bytes()).err(),
            Some(PreviewError::DifferentPersona),
        );
    }
}
