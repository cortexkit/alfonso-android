//! What a refusal says about a Fonso that moves from one computer to another.
//!
//! While a Fonso moves, its old computer lets nobody change anything of it, and afterwards it has nothing of it any more. The
//! services say that with several codes, which are the same whichever way a refusal comes: in place of an answer, or as the
//! `code` beside `"ok": false` in one.
//!
//! **None of them saves anything,** so the same request can go once more, to this computer or to the next one.

/// What a refusal says about a move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnAMove {
    /// The Fonso is just moving, and nothing of it can be changed until that's over. When the move is given up, the same
    /// computer takes the same request at once.
    Frozen,
    /// The same about a setting of the Fonso or its program, for which nobody wants to wait.
    NoSettings,
    /// The Fonso runs on another computer now.
    Released,
    /// This computer has no such thing. **That alone never means that it's gone:** a computer forgets what has moved, so it
    /// says the same about a question that waits on the next one. Only the computer that runs the Fonso knows it.
    NotHere,
}

impl OnAMove {
    /// What this code says about a move. `None` for a code that says nothing about one.
    ///
    /// [`NotHere`](Self::NotHere) is meant for things that go along with their Fonso: questions and the notes on a document.
    /// About a room or an approval the same code is the last word.
    pub fn of(code: &str) -> Option<Self> {
        Some(match code {
            "agent_move_frozen" | "session_moving" => Self::Frozen,
            "agent_moving" => Self::NoSettings,
            "agent_move_released" | "agent_held_elsewhere" | "session_held_elsewhere" => {
                Self::Released
            }
            "not_found" | "ask_not_found" | "review_not_found" => Self::NotHere,
            _ => return None,
        })
    }
}
