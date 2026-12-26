//! How "Run" is pressed. The strictest effect of a command decides.

/// How the person runs a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HowPressed {
    /// They hold the button for [`HOLD`] milliseconds. Otherwise a tap is enough.
    pub is_held: bool,
    /// Android checks after it that it's the person.
    pub is_checked: bool,
}

/// How long the button is held, in milliseconds.
pub const HOLD: i64 = 1_500;

impl HowPressed {
    /// `None` when the command isn't run from here: it only reads, or it has an effect that this version doesn't know. Then the
    /// person couldn't be told what they allow, and the preview is all there is.
    pub(crate) fn of(effects: &[String]) -> Option<Self> {
        let mut press = Self {
            is_held: false,
            is_checked: false,
        };
        for effect in effects {
            let (is_held, is_checked) = match effect.as_str() {
                "reversible" => (false, false),
                "ends" | "narrow" | "writes_files" | "context_change" => (true, false),
                "widen" => (false, true),
                "spend" | "destroys" => (true, true),
                _ => return None,
            };
            press.is_held |= is_held;
            press.is_checked |= is_checked;
        }
        Some(press)
    }
}

/// The contract lets the service itself ask the person before such an effect. For the others a long wait has another reason.
pub(crate) fn is_approved_there(effect: &str) -> bool {
    matches!(effect, "spend" | "widen" | "destroys")
}
