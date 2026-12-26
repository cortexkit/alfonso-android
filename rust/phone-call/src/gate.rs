//! What may leave the phone.

use crate::events::{CallNumber, Millis};

/// Whether sound and pictures may leave the phone, and until when.
///
/// **It's the only answer to that question.** Kotlin asks nothing else: not whether the call runs, not whether it's muted, not
/// whether the camera is on. All of that is in here.
///
/// It ends by itself at [`until`](Self::until). When Android stops the thread of the machine, or the machine is gone, nobody
/// takes back what was allowed, and the permission of the computer runs out all the same. So Kotlin holds the gate against the
/// steady clock itself, with [`sound_at`](Self::sound_at) and [`picture_at`](Self::picture_at) or the same comparison.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gate {
    /// The call that it's for. The connection of any other one sends nothing.
    pub call: Option<CallNumber>,
    /// Sound of the microphone may go out.
    pub sound: bool,
    /// Pictures of the camera may go out.
    pub picture: bool,
    /// From this moment of the steady clock on, nothing may go out.
    pub until: Millis,
}

impl Gate {
    /// Nothing may leave the phone. It's what counts before the first [`Action::Gate`](crate::Action::Gate).
    pub const SHUT: Self = Self {
        call: None,
        sound: false,
        picture: false,
        until: Millis::MIN,
    };

    /// Whether sound may go out at this moment of the steady clock.
    pub fn sound_at(&self, steady: Millis) -> bool {
        self.sound && steady < self.until
    }

    /// Whether a picture may go out at this moment of the steady clock.
    pub fn picture_at(&self, steady: Millis) -> bool {
        self.picture && steady < self.until
    }

    /// What both of them allow.
    pub(crate) fn and(self, other: Self) -> Self {
        let both = Self {
            sound: self.sound && other.sound,
            picture: self.picture && other.picture,
            ..other
        };
        if self.call != other.call || !(both.sound || both.picture) {
            return Self::SHUT;
        }
        both
    }
}
