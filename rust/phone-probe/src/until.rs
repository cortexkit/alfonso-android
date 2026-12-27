//! What a script can wait for: a short, closed list. Each condition is looked at whenever a page has changed, and never asked for
//! anywhere.

use phone_core::Stage;
use phone_core::phone_join::Page;
use serde::Deserialize;

use crate::chat::{has_stopped_working, is_complete};
use crate::lines::PageName;
use crate::pages::Pages;
use crate::shown::{code, reach_code};
use crate::talking::{message_is, says};

/// One condition.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum Until {
    /// A paired computer, by its name.
    Computer { computer: String, stands: Stands },
    /// A Fonso, by its name or its id. The word is one of [`FONSO_IS`].
    Fonso {
        fonso: String,
        #[serde(rename = "is", deserialize_with = "word_for_a_fonso")]
        is: String,
    },
    /// So many questions wait.
    Questions { questions: u32 },
    /// So many approvals wait.
    Approvals { approvals: u32 },
    /// The phone itself.
    Phone { standing: PhoneStands },
    /// These words stand in a row of the chat. With `kind`, only rows of this kind count, so that nobody finds their own words.
    Shows {
        chat: String,
        shows: String,
        kind: Option<String>,
    },
    /// Whether the Fonso works, as its chat says it.
    Works { chat: String, works: bool },
    /// How a message stands that this phone has sent. The word is one of [`MESSAGE_IS`].
    Message {
        chat: String,
        message: String,
        #[serde(deserialize_with = "word_for_a_message")]
        is: String,
    },
    /// Everything that this part of the chat has is on the page.
    Complete { chat: String, complete: bool },
    /// The open step over the chat of this Fonso is over, and all of it is here.
    Step { step: String, complete: bool },
    /// The search in the chat of this Fonso has its hits.
    Search { search: String, complete: bool },
}

/// How a computer stands to the phone.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stands {
    Answering,
    Connecting,
    Updating,
    NotAnswering,
    Refused,
}

/// How the phone stands with its account.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PhoneStands {
    /// It belongs to none.
    New,
    /// Another device has to approve it.
    Waiting,
    NoComputer,
    Ready,
}

/// Where a Fonso can stand: the names of `phone_core::Standing`.
pub const FONSO_IS: [&str; 18] = [
    "refused",
    "not_answering",
    "connecting",
    "updating",
    "archived",
    "switching_to",
    "switch_stuck",
    "moving_to",
    "elsewhere",
    "unknown",
    "not_read_yet",
    "unreadable",
    "moved_away",
    "not_running",
    "held",
    "working",
    "blocked",
    "idle",
];

/// How a message can stand: the words of `rows::stands`.
pub const MESSAGE_IS: [&str; 6] = [
    "on_its_way",
    "waiting",
    "taken",
    "stopped",
    "unknown",
    "arrived",
];

fn word_for_a_message<'a, D: serde::Deserializer<'a>>(from: D) -> Result<String, D::Error> {
    let word = String::deserialize(from)?;
    if MESSAGE_IS.contains(&&*word) {
        return Ok(word);
    }
    Err(serde::de::Error::custom("no such word"))
}

/// A slip is refused at once instead of being waited for in vain.
fn word_for_a_fonso<'a, D: serde::Deserializer<'a>>(from: D) -> Result<String, D::Error> {
    let word = String::deserialize(from)?;
    if FONSO_IS.contains(&&*word) {
        return Ok(word);
    }
    Err(serde::de::Error::custom("no such word"))
}

impl Until {
    /// The page that it's about.
    pub fn page(&self) -> PageName {
        match self {
            Self::Computer { .. } | Self::Fonso { .. } => PageName::Home,
            Self::Questions { .. } | Self::Approvals { .. } => PageName::Bell,
            Self::Phone { .. } => PageName::App,
            Self::Shows { chat, .. }
            | Self::Works { chat, .. }
            | Self::Message { chat, .. }
            | Self::Complete { chat, .. } => PageName::Chat {
                fonso: chat.clone(),
                level: None,
                words: None,
            },
            Self::Step { step, .. } => PageName::Step {
                fonso: step.clone(),
                words: None,
            },
            Self::Search { search, .. } => PageName::Search {
                fonso: search.clone(),
                words: None,
            },
        }
    }

    pub fn holds(&self, pages: &Pages) -> bool {
        let bell = pages.bell.as_ref().map(|(_, facts)| facts);
        match self {
            Self::Computer { computer, stands } => {
                stands_now(pages, computer) == Some(code(stands).as_str())
            }
            Self::Fonso { fonso, is } => {
                let row = pages.fonso_named(fonso);
                row.is_some_and(|row| code(&row.standing) == *is)
            }
            Self::Questions { questions } => bell.is_some_and(|its| its.questions == *questions),
            Self::Approvals { approvals } => bell.is_some_and(|its| its.approvals == *approvals),
            Self::Phone { standing } => phone_stands(pages) == Some(*standing),
            Self::Shows { chat, shows, kind } => {
                let chat = pages.chat_of(chat);
                chat.is_some_and(|chat| says(chat, shows, kind.as_deref()))
            }
            Self::Works { chat, works } => {
                let chat = pages.chat_of(chat);
                chat.is_some_and(|chat| match works {
                    true => chat.facts.works,
                    false => has_stopped_working(chat),
                })
            }
            Self::Message { chat, message, is } => {
                let chat = pages.chat_of(chat);
                chat.is_some_and(|chat| message_is(chat, message) == Some(is))
            }
            Self::Complete { chat, complete } => {
                let chat = pages.chat_of(chat);
                chat.is_some_and(|chat| is_complete(chat) == *complete)
            }
            Self::Step { step, complete } => {
                let step = pages.step_of(step);
                step.is_some_and(|step| step.is_complete() == *complete)
            }
            Self::Search { search, complete } => {
                let search = pages.search_of(search);
                search.is_some_and(|search| search.is_complete() == *complete)
            }
        }
    }
}

/// How the phone stands. `None` while it isn't known yet.
pub fn phone_stands(pages: &Pages) -> Option<PhoneStands> {
    let app = pages.app.as_ref()?;
    match (&app.stage, &app.joining) {
        (Stage::Ready, _) => Some(PhoneStands::Ready),
        (Stage::NoComputer, Some(_)) => Some(PhoneStands::NoComputer),
        (Stage::SignedOut, Some(Page::WaitingForApproval { .. })) => Some(PhoneStands::Waiting),
        (Stage::SignedOut, Some(_)) => Some(PhoneStands::New),
        // The driver hasn't said yet how the phone stands with its account, or nothing can be opened.
        (Stage::NoComputer | Stage::SignedOut, None)
        | (Stage::Starting | Stage::CantOpen { .. }, _) => None,
    }
}

/// How a computer stands, by the list of the paired ones. `None` when it isn't in there.
fn stands_now(pages: &Pages, named: &str) -> Option<&'static str> {
    let mut paired = pages.app.as_ref()?.computers.iter();
    let row = paired.find(|row| *row.name.name == *named)?;
    Some(reach_code(row.reach))
}

#[cfg(test)]
mod tests {
    use phone_core::{HeldBack, Standing};

    use super::*;

    fn read(text: &str) -> Option<Until> {
        serde_json::from_str(text).ok()
    }

    #[test]
    fn only_what_is_in_the_list_can_be_waited_for() {
        for good in [
            r#"{"computer":"home-pc","stands":"answering"}"#,
            r#"{"fonso":"Ada","is":"working"}"#,
            r#"{"questions":1}"#,
            r#"{"approvals":0}"#,
            r#"{"standing":"no_computer"}"#,
            r#"{"chat":"Ada","shows":"Good morning"}"#,
            r#"{"chat":"Ada","shows":"Good morning","kind":"words"}"#,
            r#"{"chat":"Ada","works":false}"#,
            r#"{"chat":"Ada","message":"00ab","is":"arrived"}"#,
            r#"{"chat":"Ada","complete":true}"#,
            r#"{"step":"Ada","complete":true}"#,
            r#"{"search":"Ada","complete":true}"#,
        ] {
            assert!(read(good).is_some(), "{good}");
        }
        for bad in [
            r#"{"computer":"home-pc","stands":"asleep"}"#,
            r#"{"fonso":"Ada","is":"wroking"}"#,
            r#"{"questions":1,"approvals":1}"#,
            r#"{"standing":"old"}"#,
            r#"{"chat":"Ada"}"#,
            r#"{"chat":"Ada","message":"00ab","is":"there"}"#,
            r#"{"chat":"Ada","works":false,"complete":true}"#,
            r#"{}"#,
        ] {
            assert_eq!(read(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_words_for_a_fonso_are_those_of_the_page() {
        let program = || phone_core::Program::OpenCode;
        let every = [
            Standing::Refused { last_answer: None },
            Standing::NotAnswering { last_answer: None },
            Standing::Connecting { last_answer: None },
            Standing::Updating,
            Standing::Archived,
            Standing::SwitchingTo { program: program() },
            Standing::SwitchStuck { program: program() },
            Standing::MovingTo {
                computer: None,
                waiting: false,
            },
            Standing::Elsewhere {
                name: None,
                not_paired: false,
            },
            Standing::Unknown,
            Standing::NotReadYet,
            Standing::Unreadable,
            Standing::MovedAway { at: 0 },
            Standing::NotRunning { ended_at: None },
            Standing::Held {
                why: HeldBack::Starting,
                says: None,
                card: None,
            },
            Standing::Working,
            Standing::Blocked,
            Standing::Idle { since: None },
        ];
        assert_eq!(every.map(|its| code(&its)), FONSO_IS);
        for reach in [
            Stands::Answering,
            Stands::Connecting,
            Stands::Updating,
            Stands::NotAnswering,
            Stands::Refused,
        ] {
            assert!(
                read(&format!(
                    r#"{{"computer":"a","stands":"{}"}}"#,
                    code(&reach)
                ))
                .is_some()
            );
        }
    }
}
