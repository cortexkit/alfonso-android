//! The programs, by the names that the computers have for them.

use std::sync::Arc;

/// A program that runs chats on a computer, and that some models only work through.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Program {
    /// Claude Code, of Anthropic.
    ClaudeCode,
    /// Antigravity, of Google.
    Antigravity,
    /// OpenCode 2.
    OpenCode,
    /// Pi. CortexKit can set up the person's own copy, not install another one.
    Pi,
    /// One that this version doesn't know, by the computer's name for it. There are no sentences about it, so it's never
    /// installed from here.
    Other(Arc<str>),
}

impl Program {
    /// The program with this name.
    ///
    /// OpenCode 2 has two: a chat and the refusal of a message call it `opencode2`, and the list of the programs says
    /// `opencode`.
    pub fn named(name: &str) -> Self {
        match name {
            "claude-code" => Self::ClaudeCode,
            "antigravity" => Self::Antigravity,
            "opencode" | "opencode2" => Self::OpenCode,
            "pi" => Self::Pi,
            other => Self::Other(other.into()),
        }
    }

    /// What `harness.install` calls it. `None` for one that is never installed from here.
    pub(crate) fn to_install(&self) -> Option<&'static str> {
        match self {
            Self::ClaudeCode => Some("claude-code"),
            Self::Antigravity => Some("antigravity"),
            Self::OpenCode => Some("opencode"),
            Self::Pi => Some("pi"),
            Self::Other(_) => None,
        }
    }
}
