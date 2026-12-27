//! The vault's recovery file: making one on this phone when a computer asks for it, and opening one to see the 24 words.
//!
//! The Credential Vault of a computer keeps the person's sign-ins and keys. If somebody loses every computer, two things
//! together bring them back: a backup of the vault, and the recovery key, which is written as 24 words. A recovery file holds
//! that key and nothing else, locked with a passkey. A computer can ask this phone to make such a file, and a phone that has
//! the passkey can open it.
//!
//! Two state machines do that, and they share nothing but the words for a passkey: [`Making`] and [`opening::Opening`].
//! Neither has a connection, a clock, a thread or a file. They take what has happened and the time, and say what to do next
//! and what the page shows. The caller owns the rest. Everything about bytes comes from the vault's own library,
//! `cortexkit-recovery-file`: this crate has only the order of the steps.
//!
//! Five rules stand above everything else here:
//!
//! 1. **The words never leave this phone.** They are in [`opening::Page::Words`] and nowhere else, and no action of
//!    [`opening`] sends anything.
//! 2. **A card is approved once.** From the signature on, everything that is sent for it are the same bytes, also after a
//!    restart. What couldn't be brought to its end isn't signed anew: the computer has to ask again.
//! 3. **A file is offered only after this phone has opened it itself,** and found the key in it that the card has named.
//! 4. **Nothing is "saved" before Android has said that every byte is written.**
//! 5. **Closing a page answers nothing.**
//!
//! # How a file is made
//!
//! There is one [`Making`] for the whole life of the app. The caller gives it each [`Event`] with the time, does the
//! [`Action`]s in their order, and shows [`Making::page`] when it differs from the last one. It waits for the next event at
//! most until [`Making::wake_at`], and then sends [`Event::Tick`]. When Android has stopped the app for a while, everything
//! that waits is handled first and the `Tick` last.
//!
//! ```
//! use phone_approval::Now;
//! use phone_recovery::{Event, Make, Making, NoMake, Served, Stage};
//!
//! let now = Now { steady: 0, real: 1_800_000_000_000 };
//! let mut making = Making::new(&[], now, now.real);
//! let card = r#"{"elicitationId": "el_1", "kind": "vault_recovery_passkey", "state": "pending",
//!     "vaultRecoveryPasskey": {"statement_b64url": "bm90aGluZw"}}"#;
//! let card: Box<serde_json::value::RawValue> = serde_json::from_str(card).unwrap();
//! making.handle(Event::Open(Served {
//!     computer: "01".repeat(32),
//!     vault: Some(format!("fed-computer:{}", "a1".repeat(16))),
//!     card: card.into(),
//! }), now);
//!
//! // Nobody can read this statement, so the card can only be declined.
//! let page = making.page().unwrap();
//! assert_eq!(page.stage, Stage::Asked);
//! assert_eq!(page.make, Make::Not(NoMake::CannotBeRead));
//! assert!(page.declines);
//! ```
//!
//! | It is | On | Its end, or a step back |
//! |---|---|---|
//! | [`Asked`](Stage::Asked) | "Make it with your fingerprint": it looks for a passkey on this phone, and has one made if there's none: `Passkey` | "Decline"; the time is over; the card has ended |
//! | [`Passkey`](Stage::Passkey) | the passkey gives its value: `Approval`. A new one may need a second question for that | cancelled: `Asked`; no value: `CannotLock` |
//! | [`CannotLock`](Stage::CannotLock) | "Try another password manager": `Passkey`, for a new one | "Decline" |
//! | [`Approval`](Stage::Approval) | the signature is right: it's written down, then it goes out: `Sealing` | cancelled, too slow, another key: `Asked` |
//! | [`Sealing`](Stage::Sealing) | the file is there and this phone has opened it: `Unsaved` | refused: `Over`; no answer: the same bytes again, and after five times `Again` |
//! | [`Again`](Stage::Again) | "Try again", or a new session: `Sealing` | ten minutes after the statement has run out: `Over` |
//! | [`NeedsPasskey`](Stage::NeedsPasskey) | the passkey opens the file: `Unsaved`. It comes only after a restart | cancelled: it stays; the file goes after a day: `Over` |
//! | [`Unsaved`](Stage::Unsaved) | "Save the file": `Saving`, and then [`Saved`](Stage::Saved) | the dialog was closed: `Unsaved`; the person leaves: `Over` |
//!
//! # What is kept, and for how long
//!
//! - **What the passkey has given** stays in memory from Android's answer until the file was opened, or until the request is
//!   over.
//! - **The recovery key** exists while one file is opened, inside one function.
//! - **The words** exist as long as their page is open, and at most thirty seconds in the back.
//! - **In the store** is what [`Action::Keep`] brings: first the signed request, then the locked file, and in the end only
//!   that this request was approved. [`Action::Forget`] takes the line away. A file that nobody saves goes after a day.
//!
//! # What the caller has to do
//!
//! - **Hand every line of the store to [`Making::new`],** also one whose seal can't be opened any more, before the first card
//!   is shown. Otherwise a card could be approved twice.
//! - **Work out [`Served::vault`] from the pairing.** If it's taken from the card, a computer can ask in the name of another
//!   one and gets what opens that one's files.
//! - **Pass on each card of this kind that comes,** also one that has ended, and say [`Event::Signs`] whenever something
//!   about it changes.
//! - **Give each action an end** that its description asks for. Android's pages go at the person's pace, so nothing but the
//!   end of the request ends the wait for them.
//! - **Say [`Event::Closed`] when the page goes without a touch.** Otherwise it counts as open.
//! - **Say [`SaveEnd::Written`] only after the file was closed without an error.** A file that couldn't be written to its end
//!   has to be deleted.
//! - **Wipe every other copy of a passkey's value and of the words.** [`LockingValue`] and [`Words`] wipe only themselves.
//! - **Run [`Now::steady`](phone_approval::Now::steady) on a clock that goes on while the phone sleeps,** such as
//!   `CLOCK_BOOTTIME`.
//!
//! # The way through the crate
//!
//! `events` and `page` are what goes in and out, and `passkey` has the questions to Android for both machines. `card` reads a
//! card, `wire` writes the calls and knows what each answer means, `file` looks into a file, and `kept` writes the lines for
//! the store. `attempt` has the rules of one request, and `making` joins them. `opening` stands for itself. `secrets` has the
//! two types that wipe themselves, `limits` every span of time.

mod attempt;
mod card;
mod events;
mod file;
mod kept;
mod limits;
mod making;
pub mod opening;
mod page;
mod passkey;
mod secrets;
mod turn;
mod wire;

pub use events::{
    Action, Body, Call, Event, KeepId, SaveEnd, SaveId, SendEnd, SendId, Served, Sign, SignId,
    SigningHere, Signs, Touch,
};
pub use file::{LARGEST_FILE, LockedFile, may_be_a_file};
pub use kept::{Found, Kept};
pub use making::{Making, Unfinished};
pub use page::{End, Facts, Line, Make, NoMake, Page, PageId, Stage};
pub use passkey::{AskPasskey, Gave, PASSKEY_NAME, PasskeyEnd, PasskeyId, Which};
/// The keys, the reasons why a phone can't sign, and the ends of a check are its types.
pub use phone_approval;
pub use secrets::{LockingValue, Words};
pub use wire::{Code, FEATURE, Refusal, SEAL};
