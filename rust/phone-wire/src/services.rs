//! A call names the service that it's for. One to any other name reaches nobody.

use std::collections::{BTreeMap, BTreeSet};

/// Code Tools: the commands that the Fonsos run.
pub const AFT: &str = "aft";

/// The Spending Tracker: what was really spent, and the limits for it.
pub const ASTROCYTE: &str = "astrocyte";

/// Fonsos and Projects: who there is, where each one lives, and in which chat.
pub const ENTORHINAL: &str = "entorhinal";

/// It finds messages by their words.
pub const MAGIC_CONTEXT: &str = "magic-context";

/// Fonsos, their questions, rooms and notices.
pub const PREFRONTAL: &str = "prefrontal";

/// The chats, whichever program runs them.
pub const OCCIPITAL: &str = "occipital";

/// The abilities: what a Fonso may read or do on the computer itself, such as its calendars.
pub const CEREBELLUM: &str = "cerebellum";

/// Voice and Media: speech, dictation and calls.
pub const COLLICULUS: &str = "colliculus";

/// Model Routing: which model a job gets.
pub const STRIATUM: &str = "striatum";

/// The approvals.
pub const CINGULATE: &str = "cingulate";

/// The Credential Vault.
pub const CLAUSTRUM: &str = "claustrum";

/// Service Connections: the services that the plugins of a computer reach, and what the Fonsos may do there.
pub const PLEXUS: &str = "plexus";

/// The program that runs the plugins' own servers on the computer, each in its sandbox.
pub const MCP_STDIO_ADAPTER: &str = "mcp-stdio-adapter";

/// Connected Devices: the pairing, and the keys of the paired phones.
pub const CALLOSUM: &str = "callosum";

/// The Model Catalog: the providers, their models, plans and prices.
pub const FUSIFORM: &str = "fusiform";

/// Third-Party Harnesses: the programs that some models only work through, such as Claude Code.
pub const THALAMUS: &str = "thalamus-harness";

/// Automations: what runs by itself in the name of a person. On the wire each one is a flow.
pub const BASAL: &str = "basal";

/// Usage Limits: how much of each subscription is used, and its saved resets.
pub const INSULA: &str = "insula";

/// Words in `capabilities.provides`, by service, for one computer's session.
pub type ServiceWords = BTreeMap<String, BTreeSet<String>>;

/// Chat Views ends the right sleep hold when a message arrives.
pub const WAKES_SLEEPING: &str = "wakes-sleeping/v1";
/// Agent Coordination records when the person wrote the message.
pub const PERSON_WROTE: &str = "person-wrote/v1";

/// Agent Coordination offers controls for a worker's execution.
pub const WORKER_CONTROL: &str = "worker-control/v1";

/// The Spending Tracker answers smaller questions, made for the page that shows budgets: the status without what nobody draws there, and
/// the newest limits reached.
pub const BUDGET_SCREEN: &str = "budget-screen/v1";

/// Whether the Spending Tracker says so in this session.
pub fn budget_screen(words: &ServiceWords) -> bool {
    words
        .get(ASTROCYTE)
        .is_some_and(|its| its.contains(BUDGET_SCREEN))
}

/// Whether this session advertises worker control on the service that implements it.
pub fn worker_control(words: &ServiceWords) -> bool {
    words
        .get(PREFRONTAL)
        .is_some_and(|its| its.contains(WORKER_CONTROL))
}

/// Both services have to support waking from a message on this computer.
pub fn wakes_sleeping(words: &ServiceWords) -> bool {
    let has = |service, word| words.get(service).is_some_and(|its| its.contains(word));
    has(OCCIPITAL, WAKES_SLEEPING) && has(PREFRONTAL, PERSON_WROTE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waking_needs_both_words_from_their_own_services() {
        let mut words = ServiceWords::from([(
            PREFRONTAL.into(),
            [WAKES_SLEEPING.into(), PERSON_WROTE.into()].into(),
        )]);
        assert!(!wakes_sleeping(&words));
        words.insert(OCCIPITAL.into(), [WAKES_SLEEPING.into()].into());
        assert!(wakes_sleeping(&words));
        words.remove(PREFRONTAL);
        assert!(!wakes_sleeping(&words));
    }
}
