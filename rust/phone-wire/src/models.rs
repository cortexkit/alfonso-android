//! Why `route.head_choices` has no models, when the computer says it in `empty.reason`.
//!
//! Several pages choose a model from the same answer: the panel beside the message field, hiring, and the move to another
//! program. They share one set of reason codes here, and each screen has its own sentences for them. A reason this version
//! doesn't know counts as none.

/// Why a computer has no model to choose from, as far as it says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WhyEmpty {
    /// The program hasn't said yet which models it has. That can change in a minute or two.
    Pending,
    /// No sign-in and no key on the computer works with the program. Waiting changes nothing.
    NoLoginFits,
    /// The person's own settings leave no model for it. Waiting changes nothing either.
    SwitchedOff,
    /// There are saved keys that would work, and the part that chooses the models isn't allowed to see them. Somebody has to allow it at the
    /// computer.
    KeysWithheld,
}

impl WhyEmpty {
    /// The reason for an `empty.reason` word. `None` for a word that this version doesn't know, so the page says what it says
    /// when a computer gives no reason.
    pub fn of(reason: &str) -> Option<Self> {
        match reason {
            "list_pending" => Some(Self::Pending),
            "no_login_fits" => Some(Self::NoLoginFits),
            "switched_off" => Some(Self::SwitchedOff),
            "keys_withheld" => Some(Self::KeysWithheld),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_reasons_are_read_and_unknown_ones_count_as_none() {
        assert_eq!(WhyEmpty::of("list_pending"), Some(WhyEmpty::Pending));
        assert_eq!(WhyEmpty::of("no_login_fits"), Some(WhyEmpty::NoLoginFits));
        assert_eq!(WhyEmpty::of("switched_off"), Some(WhyEmpty::SwitchedOff));
        assert_eq!(WhyEmpty::of("keys_withheld"), Some(WhyEmpty::KeysWithheld));
        for unknown in ["", "something_new", "Pending", "list-pending"] {
            assert_eq!(WhyEmpty::of(unknown), None, "{unknown}");
        }
    }
}
