//! Whether the creature beside the message field thinks: from the moment when the person has sent something until the first sign of an
//! answer.
//!
//! For so long nothing else on the page would say that something happens. As soon as the answer has a row, or the last line says that the
//! Fonso works on, that does. The rules are those of the iPhone, so that both phones think at the same time:
//!
//! | What happens | Then |
//! |---|---|
//! | the person sends something while the Fonso works, or while an earlier message is still waited for | nothing begins. What comes next answers something else |
//! | the first row of an answer, whatever it is: words, a thought, a call | it's over |
//! | the run ends, and this level of detail shows nothing of it | it's over |
//! | the message stops, or the person takes it back or deletes it | it's over |
//! | two minutes after the computer took the message, nothing has come | it's over |
//! | the message waits for longer than three seconds, on the phone or in the chat's line | it rests. It goes on when the Fonso works on this message in the end |
//! | the computer is silent | it rests as long as that lasts, as nobody looks busy there either |
//!
//! It's only about what was sent since the app has started. Nobody who opens the app looks for the answer to a tap from yesterday.

use chat_outbox::{Message, MessageId, Shows, State, WaitsFor};

use crate::events::Millis;
use crate::turn::SECOND;

/// Two minutes after the computer has taken the message, nobody can say any more that an answer is about to come.
const LONGEST: Millis = 120 * SECOND;

/// A message that has to wait gets through within this time, or it waits for something that takes longer.
const IN_LINE: Millis = 3 * SECOND;

/// The message that an answer is awaited for.
#[derive(Debug)]
struct Wait {
    /// The id under which it was sent. "Send again" can give it another one.
    first_id: MessageId,
    /// The id that it had last. When the outbox lets go of it, the chat still has it under this one.
    id: MessageId,
    /// The last run of the Fonso at that moment.
    run_before: Option<String>,
    /// When its computer took it.
    taken: Option<Millis>,
    /// Since it's waiting in a line: until when that doesn't show.
    in_line: Option<Millis>,
    rests: bool,
    /// The Fonso has worked since it has the message.
    has_worked: bool,
}

/// How everything stands that decides about it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stands<'a> {
    /// The person's messages that the outbox has, in their order.
    pub own: &'a [&'a Message],
    /// How the chat has the message.
    pub in_chat: Option<&'a Shows>,
    /// A row of an answer stands below the message.
    pub is_answered: bool,
    /// The chat has something of an answer below the message, whether or not the page shows it.
    pub has_begun: bool,
    /// The computer answers, and how the Fonso is can be believed.
    pub is_known: bool,
    pub works: bool,
    /// The last run of the Fonso.
    pub run: Option<&'a str>,
}

/// Whether it waits for something else than its own files. While those are on their way, the message is, too.
fn waits(state: &State) -> bool {
    matches!(state, State::Waiting { what, .. } if *what != WaitsFor::Files)
}

/// For one page.
#[derive(Debug, Default)]
pub(crate) struct Thinking(Option<Wait>);

impl Thinking {
    /// The person has just sent this message.
    pub fn begins(&mut self, message: &Message, works: bool, run: Option<&str>) {
        if works || self.0.is_some() {
            return;
        }
        self.0 = Some(Wait {
            first_id: message.first_id.clone(),
            id: message.id.clone(),
            run_before: run.map(str::to_owned),
            taken: None,
            in_line: None,
            rests: false,
            has_worked: false,
        });
    }

    /// The id of the message that is waited for, as it is among these.
    pub fn awaits<'a>(&mut self, own: impl IntoIterator<Item = &'a Message>) -> Option<&MessageId> {
        let wait = self.0.as_mut()?;
        let mut own = own.into_iter();
        if let Some(message) = own.find(|its| its.first_id == wait.first_id) {
            wait.id = message.id.clone();
        }
        Some(&wait.id)
    }

    /// Says whether the creature thinks now.
    pub fn look(&mut self, stands: Stands<'_>, now: Millis) -> bool {
        let Some(wait) = &mut self.0 else {
            return false;
        };
        if wait.is_over(stands, now) {
            self.0 = None;
            return false;
        }
        !wait.rests && stands.is_known
    }

    /// The moment at which it ends or rests although nothing happens.
    pub fn wake_at(&self) -> Option<Millis> {
        let wait = self.0.as_ref()?;
        let rests_at = wait.in_line.filter(|_| !wait.rests);
        let ends_at = wait.taken.map(|taken| taken + LONGEST);
        rests_at.into_iter().chain(ends_at).min()
    }
}

impl Wait {
    fn is_over(&mut self, stands: Stands<'_>, now: Millis) -> bool {
        let place = (stands.own.iter()).position(|its| its.first_id == self.first_id);
        let message = place.map(|place| stands.own[place]);
        let is_lost = match (message, stands.in_chat) {
            (Some(message), _) => matches!(message.state, State::Stopped { .. }),
            // The outbox lets go of a message when the chat has it, or when nobody wants it any more.
            (None, shows) => !matches!(
                shows,
                Some(Shows::Arrived | Shows::Waits { .. } | Shows::Other)
            ),
        };
        if is_lost {
            return true;
        }
        let is_taken = message.is_none_or(|message| matches!(message.state, State::Taken { .. }));
        if is_taken || stands.in_chat.is_some() {
            self.taken.get_or_insert(now);
        }
        if self.taken.is_some_and(|taken| now >= taken + LONGEST) {
            return true;
        }

        let is_here = |its: &&Message| !matches!(its.state, State::Taken { .. });
        let earlier = &stands.own[..place.unwrap_or(0)];
        let waits_here = self.taken.is_none()
            && (earlier.iter().any(is_here) || message.is_some_and(|its| waits(&its.state)));
        let waits_there = matches!(stands.in_chat, Some(Shows::Waits { .. }));
        if waits_here || waits_there {
            let until = *self.in_line.get_or_insert(now + IN_LINE);
            self.rests |= now >= until;
            return false;
        }
        self.in_line = None;
        if stands.is_answered {
            return true;
        }
        if !stands.is_known {
            return false;
        }
        self.has_worked |= stands.works && self.taken.is_some();
        self.rests &= !(stands.works && self.taken.is_some());
        // An idle Fonso alone proves nothing: it can be idle because it hasn't begun yet.
        let has_run =
            self.has_worked || stands.has_begun || stands.run != self.run_before.as_deref();
        self.taken.is_some() && !stands.works && has_run
    }
}
