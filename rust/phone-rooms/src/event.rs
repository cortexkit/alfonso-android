//! One event of a room, read once. What is held is only what a row or the reading of the room needs.

use std::sync::Arc;

use phone_merge::{FonsoId, Millis, QuestionId};
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::{
    facts::each,
    json::Members,
    rows::{Channel, FormAnswer, Quote},
    text,
};

/// The harness under which every computer writes what the person says, from whichever app.
const PERSON: &str = "ck-operator";

/// The most quotes of one post that are read, and the most parts of each. A post's words are often shorter than this many
/// lines.
const QUOTES: usize = 20;

/// An event, known by its number.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Event {
    pub seq: u64,
    /// The same on every computer that has the room, unlike anything else that could tell two logs apart.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<Arc<str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<Millis>,
    pub by: By,
    /// The name that its author had when it was written, if the computer keeps one with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<Arc<str>>,
    /// The id of the machine on which its author was when it was written, as the computers name each other. Older ones don't say it, and
    /// they never do for the person.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub machine: Option<Arc<str>>,
    pub what: What,
}

/// Who has caused an event.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum By {
    Person,
    Member(Address),
    /// The room itself, for example when a time is over.
    Room,
    /// Not named, or not in a way that this version can read.
    Unknown,
}

/// How a room addresses a member. The same Fonso can have another one after it has moved.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(crate) struct Address {
    #[serde(with = "as_text", skip_serializing_if = "Option::is_none", default)]
    pub fonso: Option<FonsoId>,
    pub harness: Arc<str>,
    pub session: Arc<str>,
}

impl By {
    fn read(author: &Members<'_>) -> Self {
        if author.text("kind").as_deref() == Some("system") {
            return Self::Room;
        }
        Address::read(author).map_or(Self::Unknown, Self::of)
    }

    pub(crate) fn of(address: Address) -> Self {
        if address.is_the_persons() {
            Self::Person
        } else {
            Self::Member(address)
        }
    }
}

impl Address {
    pub(crate) fn is_the_persons(&self) -> bool {
        &*self.harness == PERSON
    }

    /// Something that names neither a Fonso nor a session names nobody.
    pub(crate) fn read(from: &Members<'_>) -> Option<Self> {
        let fonso = from.text("agentId").or_else(|| from.text("agent_id"));
        let harness = from.text("harness");
        let session = from.text("sessionId").or_else(|| from.text("session_id"));
        let is_named = fonso.is_some() || (harness.is_some() && session.is_some());
        let is_person = harness.as_deref() == Some(PERSON);
        (is_named || is_person).then(|| Self {
            fonso: fonso.map(Into::into),
            harness: harness.unwrap_or_default().into(),
            session: session.unwrap_or_default().into(),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum What {
    Post(Arc<Post>),
    Came,
    Invited {
        whom: By,
        label: Option<Arc<str>>,
    },
    Left,
    /// The person has taken the member out.
    Removed,
    Began,
    Ended,
    Cancelled,
    Agreed {
        post: Option<u64>,
        note: Option<Arc<str>>,
    },
    /// Nothing that this version shows. Its number counts all the same, or the room would never be read to its end.
    LeftOut,
    /// It should be shown and can't be.
    Unreadable {
        /// It surely is a post. What isn't sure of it, the number of unread posts can't be counted over.
        is_post: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Post {
    pub words: Arc<str>,
    #[serde(skip_serializing_if = "is_false", default)]
    pub is_cut: bool,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub answers: Option<u64>,
    #[serde(skip_serializing_if = "is_false", default)]
    pub names_person: bool,
    #[serde(skip_serializing_if = "is_false", default)]
    pub is_urgent: bool,
    #[serde(skip_serializing_if = "is_empty", default = "nothing")]
    pub quotes: Arc<[Quote]>,
    #[serde(skip_serializing_if = "is_zero", default)]
    pub unreadable_quotes: u32,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub send_id: Option<Arc<str>>,
}

fn is_false(it: &bool) -> bool {
    !it
}

fn is_zero(it: &u32) -> bool {
    *it == 0
}

fn is_empty(it: &Arc<[Quote]>) -> bool {
    it.is_empty()
}

fn nothing() -> Arc<[Quote]> {
    Arc::default()
}

impl Event {
    /// Whether it has a row, its own or together with its neighbours.
    pub(crate) fn has_row(&self) -> bool {
        !matches!(
            self.what,
            What::LeftOut | What::Agreed { post: Some(_), .. }
        )
    }

    pub(crate) fn post(&self) -> Option<&Arc<Post>> {
        match &self.what {
            What::Post(post) => Some(post),
            _ => None,
        }
    }

    /// Reads an event. Only its number can be missing in the end; whoever has the ones around it can say which it is.
    pub(crate) fn read(raw: &RawValue) -> (Option<u64>, Self) {
        let nothing = Self {
            seq: 0,
            id: None,
            at: None,
            by: By::Unknown,
            label: None,
            machine: None,
            what: What::Unreadable { is_post: false },
        };
        let Some(from) = Members::of(raw) else {
            return (None, nothing);
        };
        let seq = from.number("seq").filter(|seq| *seq > 0);
        let author = from.object("author");
        let machine = author.as_ref().and_then(|author| author.object("computer"));
        let event = Self {
            seq: seq.unwrap_or(0),
            id: from.text("eventId").map(Into::into),
            at: from.moment("createdAt"),
            by: author.as_ref().map_or(By::Unknown, By::read),
            label: from.text("authorLabel").and_then(|name| text::name(&name)),
            machine: machine.and_then(|its| its.text("id")).map(Into::into),
            what: What::read(&from),
        };
        (seq, event)
    }
}

impl What {
    fn read(from: &Members<'_>) -> Self {
        let unreadable = Self::Unreadable { is_post: false };
        let Some(kind) = from.text("kind") else {
            return unreadable;
        };
        let body = from.object("body");
        match (kind.as_str(), body) {
            ("post", body) => (body.as_ref().and_then(Post::read))
                .map_or(Self::Unreadable { is_post: true }, |post| {
                    Self::Post(Arc::new(post))
                }),
            ("enter" | "joined", _) => Self::Came,
            ("leave", body) => {
                let reason = body.and_then(|body| body.text("reason"));
                match reason.as_deref() {
                    Some("removed_by_operator") => Self::Removed,
                    _ => Self::Left,
                }
            }
            ("invite", body) => {
                let target = body.as_ref().and_then(|body| body.object("target"));
                let label = from.text("targetLabel");
                let label = label.or_else(|| body.as_ref()?.text("displayName"));
                Self::Invited {
                    whom: (target.as_ref().and_then(Address::read)).map_or(By::Unknown, By::of),
                    label: label.and_then(|name| text::name(&name)),
                }
            }
            ("meeting_started", _) => Self::Began,
            ("adjourn" | "adjourned", _) => Self::Ended,
            ("cancelled" | "canceled", _) => Self::Cancelled,
            ("signal", None) => unreadable,
            ("signal", Some(body)) => match body.text("kind").as_deref() {
                Some("ACK_AGREE") => {
                    let has_target = from.has("targetSeq") || body.has("targetSeq");
                    let post = from.number("targetSeq").or(body.number("targetSeq"));
                    if has_target && post.is_none() {
                        return unreadable;
                    }
                    let note = body.text("note").map(|note| text::long(note).0);
                    Self::Agreed { post, note }
                }
                Some(_) => Self::LeftOut,
                None => unreadable,
            },
            _ => Self::LeftOut,
        }
    }
}

impl Post {
    fn read(body: &Members<'_>) -> Option<Self> {
        let (words, is_cut) = text::long(body.any_text("text")?);
        let (mentions, _) = each(body.list("mentions"), |who| Address::read(&who));
        let mut quotes = body.list("verifiedWords");
        let too_many = quotes.as_mut().map_or(0, |quotes| {
            let count = quotes.len();
            quotes.truncate(QUOTES);
            count - quotes.len()
        });
        // Something stands there, and nobody can say how much.
        let not_a_list = usize::from(quotes.is_none() && body.has("verifiedWords"));
        let (quotes, lost) = each(quotes, |quote| Quote::read(&quote));
        Some(Self {
            words,
            is_cut,
            answers: body.number("replyToSeq").filter(|seq| *seq > 0),
            names_person: mentions.into_iter().any(|who| By::of(who) == By::Person),
            is_urgent: body.is_true("urgent"),
            quotes: quotes.into(),
            unreadable_quotes: u32::try_from(lost + too_many + not_a_list).unwrap_or(u32::MAX),
            send_id: body.text("sendId").map(Into::into),
        })
    }
}

impl Quote {
    fn read(from: &Members<'_>) -> Option<Self> {
        let words = |name: &str| from.text(name).map(|words| text::long(words).0);
        let question_id = || from.text("ask_id").map(QuestionId::from);
        let channel = || match from.text("channel").as_deref() {
            Some("phone") => Some(Channel::Phone),
            Some("desktop_app") => Some(Channel::Desktop),
            Some("apps") => Some(Channel::Apps),
            _ => None,
        };
        match from.text("kind")?.as_str() {
            "ask" => {
                let mut form = from.list("form_answers").unwrap_or_default();
                form.truncate(QUOTES);
                Some(Self::Answer {
                    question_id: question_id(),
                    question: words("question"),
                    answer: words("answer")?,
                    form: each(Some(form), |answer| FormAnswer::read(&answer))
                        .0
                        .into(),
                    at: from.moment("answered_at"),
                    channel: channel(),
                })
            }
            "ask_clarification" => Some(Self::Clarification {
                question_id: question_id(),
                question: words("question"),
                words: words("text")?,
                at: from.moment("clarified_at"),
                channel: channel(),
            }),
            "user_message" => Some(Self::Message {
                words: words("text")?,
            }),
            _ => None,
        }
    }
}

impl FormAnswer {
    fn read(from: &Members<'_>) -> Option<Self> {
        let words = |name: &str| from.text(name).map(|words| text::long(words).0);
        let chosen = from.list("selected_options").map(|mut options| {
            options.truncate(QUOTES);
            each(Some(options), |option| {
                option.text("label").map(|label| text::long(label).0)
            })
            .0
        });
        Some(Self {
            title: words("title")?,
            subtitle: words("subtitle"),
            chosen: chosen.map(Into::into),
        })
    }
}

/// The ids of the crate below, which don't know how they are written to a disk.
pub(crate) mod as_text {
    use phone_merge::{FonsoId, QuestionId};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub(crate) trait Id: From<String> {
        fn text(&self) -> &str;
    }

    impl Id for FonsoId {
        fn text(&self) -> &str {
            self.as_str()
        }
    }

    impl Id for QuestionId {
        fn text(&self) -> &str {
            self.as_str()
        }
    }

    pub(crate) fn serialize<S: Serializer>(id: &Option<impl Id>, to: S) -> Result<S::Ok, S::Error> {
        id.as_ref().map(Id::text).serialize(to)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>, T: Id>(
        from: D,
    ) -> Result<Option<T>, D::Error> {
        Ok(Option::<String>::deserialize(from)?.map(T::from))
    }
}
