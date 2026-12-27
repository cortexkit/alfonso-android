//! Asking for the deletion of the whole account from this phone.
//!
//! [`Asking`] is a state machine without a connection, a clock, a thread or a file. Hearing of a deletion, showing it and cancelling it
//! is a matter of `phone-devices`, because every device does that, whoever has asked.
//!
//! **What is asked for here can't be taken back once it has begun.** So these rules stand above everything else:
//!
//! 1. **Only the person's hold on the button sends it.** Each request has a hold of its own, [`Event::Held`], with the number that was
//!    on the screen. The end of the sign-in sends nothing. One request may go out twice, with the same proof, when its answer was lost:
//!    the account takes the two for one.
//! 2. **It's this phone's account, or nothing is sent.** Whoever signs in to another account by mistake is told so, and what came out
//!    of that sign-in is thrown away.
//! 3. **The proof lies only in memory,** for five minutes. It's in no [record](Action::Keep), in no page and in no `Debug` text, and it's
//!    wiped when it's dropped.
//! 4. **The phone's own sign-in isn't touched,** whatever happens here: nothing goes into the store but the record of an open sign-in,
//!    in a place of its own.
//! 5. **"It has failed" is only said when the account has said so.** After a lost answer the account is asked how it stands.
//!
//! # The steps, and what leads out of each
//!
//! | [`Step`] | On | Back, or an end |
//! |---|---|---|
//! | `Overview` | [`Event::Continue`]: `SignIn` | [`Event::Back`]: closed |
//! | `SignIn` | a finished sign-in to this account: `Hold` | another account, a way that no account has, or [`Event::Back`]: `SignIn`, then `Overview` |
//! | `Hold` | [`Event::Held`]: `Sending` | the proof is over: `SignIn`; [`Event::Back`]: `Overview` |
//! | `Sending` | it waits: `Asked`; it has begun at once: the account has ended | a refusal: `OnlyAdmin`, `SignIn`, `Hold` or `Overview`, each with its line; nobody knows: `Unsure` |
//! | `Unsure` | [`Event::LookAgain`]: `Asked`, or `Hold` with a line | the token of the sign-in is over, or [`Event::Back`]: closed |
//! | `OnlyAdmin` | | [`Event::Back`]: closed |
//! | `Asked` | [`Event::SignIn`] with Apple, if it's offered: `SignIn`, and a second hold | [`Event::Back`]: closed |
//!
//! When a deletion is known that waits, there's nothing to ask for: what is open here closes, except what follows the request. When it
//! was cancelled, everything closes.
//!
//! # The second step with Apple
//!
//! When the account has a sign-in with Apple, Apple should hear of its end. That needs one more sign-in, with Apple, and the same
//! request once more with its proof. It's never needed for the deletion. **It has a hold of its own,** because somebody may have cancelled
//! the deletion in the meantime, and then the same request would ask for a new one.
//!
//! # The way through the crate
//!
//! `events` is what goes in and out, `page` what is shown, `limits` has every span of time, and `machine` does the rest.

mod events;
mod limits;
mod machine;
mod page;

pub use events::{Action, CallId, Event, HoldId, Pass, Target};
pub use machine::Asking;
pub use page::{Apple, For, Line, Page, Step};
