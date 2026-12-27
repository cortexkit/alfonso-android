//! The programs, by the names that the computers have for them. **This is the only place that knows these words,** because one program can have two
//! of them. What goes back to a computer is the word that it has used itself, and not one from here.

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
    /// Our own one, that needs nothing installed. The computers call it `broca`, and it's called Model Runner.
    ModelRunner,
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
            "broca" => Self::ModelRunner,
            other => Self::Other(other.into()),
        }
    }

    /// Whether two words of computers mean the same program.
    pub fn are_one(one: &str, other: &str) -> bool {
        Self::named(one) == Self::named(other)
    }

    /// Its name for a person. `None` for one that this version doesn't know.
    pub fn name(&self) -> Option<&'static str> {
        Some(match self {
            Self::ClaudeCode => "Claude Code",
            Self::Antigravity => "Antigravity",
            Self::OpenCode => "OpenCode 2",
            Self::Pi => "Pi",
            Self::ModelRunner => "Model Runner",
            Self::Other(_) => return None,
        })
    }

    /// The word under which this phone keeps it, whichever one a computer has used. Never for a call.
    pub fn word(&self) -> &str {
        match self {
            Self::ClaudeCode => "claude-code",
            Self::Antigravity => "antigravity",
            Self::OpenCode => "opencode2",
            Self::Pi => "pi",
            Self::ModelRunner => "broca",
            Self::Other(word) => word,
        }
    }

    /// The service of a computer that runs its chats. `None` for one that this version doesn't know.
    pub fn module(&self) -> Option<&'static str> {
        match self {
            Self::ClaudeCode | Self::Antigravity | Self::OpenCode | Self::Pi => {
                Some("thalamus-harness")
            }
            Self::ModelRunner => Some("broca"),
            Self::Other(_) => None,
        }
    }

    /// What `harness.install` calls it. `None` for one that is never installed from here.
    pub(crate) fn to_install(&self) -> Option<&'static str> {
        match self {
            Self::ClaudeCode => Some("claude-code"),
            Self::Antigravity => Some("antigravity"),
            Self::OpenCode => Some("opencode"),
            Self::Pi => Some("pi"),
            Self::ModelRunner | Self::Other(_) => None,
        }
    }
}
