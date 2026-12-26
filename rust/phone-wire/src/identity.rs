//! `agent.fleet_identity`: who the person's Fonsos are.

use std::collections::BTreeMap;

use cortexkit_agent_identity::{AgentFleetIdentityReply, FleetAgentIdentity, Presence};
use serde_json::value::RawValue;

use crate::answer::{Fields, Json, Listed, Unexpected, Unreadable, body, object, reason};

/// The names, pictures and labels of the Fonsos, as `agent.fleet_identity` gives them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FleetIdentity {
    /// The answer with the Fonsos that could be read. `agents` is missing if the answer says that nothing changed
    /// since the token the caller sent, which is not the same as no Fonsos.
    pub reply: AgentFleetIdentityReply,
    /// The Fonsos of the answer that can't be read.
    pub unreadable: Vec<Unreadable>,
}

/// Reads an answer of `agent.fleet_identity`.
///
/// The types are those of the shared crate `cortexkit-agent-identity`. Its own reader refuses a whole answer for one
/// broken Fonso, so the Fonsos are given to it one by one here.
pub fn read_fleet_identity(bytes: &[u8]) -> Result<FleetIdentity, Unexpected> {
    let raw = body(bytes)?;
    let mut fields: BTreeMap<String, &RawValue> = object(raw).map_err(Unexpected::new)?;
    let agents = fields.remove("agents");
    let rest = serde_json::to_string(&fields)?;
    let mut reply: AgentFleetIdentityReply = serde_json::from_str(&rest)?;
    let mut unreadable = Vec::new();
    match agents {
        Some(agents) => {
            let listed = Listed::read(serde_json::from_str(agents.get())?, read_identity);
            reply.agents = Presence::Present(listed.rows);
            unreadable = listed.unreadable;
        }
        None if reply.unchanged => {}
        None => return Err(Unexpected::new("missing field `agents`")),
    }
    Ok(FleetIdentity { reply, unreadable })
}

fn read_identity(raw: &RawValue) -> Result<FleetAgentIdentity, Unreadable> {
    let read = if raw.get().starts_with('{') {
        serde_json::from_str(raw.get()).map_err(|error| reason(&error))
    } else {
        Err("not an object".to_owned())
    };
    read.map_err(|reason| {
        let id = Fields::of(raw).text("agentId");
        Unreadable {
            agent_id: id.clone(),
            id,
            reason,
            raw: Json::copy(raw),
        }
    })
}
