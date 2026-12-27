//! The lines, both ways. The README has an example of each.
//!
//! A line that can't be read is never quoted, because it can hold a token or a code.

use std::io::Write as _;
use std::time::Duration;

use phone_core::OnMessage;
use phone_core::phone_chat::Level;
use phone_core::phone_join::Secret;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

use crate::until::Until;

/// A command with its number.
pub struct Asked {
    pub id: u64,
    /// So long the script waits for its end.
    pub time: Duration,
    pub op: Op,
}

/// What the script wants.
pub enum Op {
    Open(Open),
    Join(Join),
    Pair(Pair),
    PairConfirm(PairConfirm),
    Compare(Compare),
    CompareConfirm(CompareConfirm),
    LookAgain(LookAgain),
    Offer(AnswerOffer),
    Show(PageName),
    State(PageName),
    Wait(Wait),
    Answer(Answer),
    Decline(Thing),
    AskBack(AskBack),
    Write(Write),
    Speak(Speak),
    Call(Call),
    /// The model of this Fonso.
    Model(String),
    ChooseModel(ChooseModel),
    Speech(Speech),
    /// Stop the reply that this Fonso is writing.
    Stop(String),
    /// Making a room, or changing one.
    OnRoom(OnRoom),
    /// Something that the page offers for a message.
    OnMessage(Message, OnMessage),
    Scroll(Scroll),
    GoTo(InChat<GoTo>),
    Level(ShowsLevel),
    Commands(ListsCommands),
    Preview(OneCommand),
    Run(OneCommand),
    Step(StepOf),
    Search(SearchOf),
    Document(DocumentOf),
    Thread(crate::threads::ThreadOf),
    Artifacts(ArtifactsOf),
    Move(MoveOf),
    WebPage(WebPageOf),
    PageFile(FileOfPage),
    Notices(NoticesOf),
    Budgets(BudgetsOf),
    Context(ContextOf),
    Traffic,
    Front,
    Back,
    Network(Network),
    Lock,
    Unlock,
    /// What the computers were told last about where the person is.
    Presence,
    Leave,
}

#[derive(Deserialize)]
pub struct Open {
    pub folder: String,
    #[serde(default)]
    pub check: Check,
}

/// What the person's check ends with that Android would make before some approvals.
#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Check {
    /// It's the person.
    #[default]
    Yes,
    /// This phone can't check anybody.
    No,
    /// The person has closed the page.
    Cancelled,
}

#[derive(Deserialize)]
pub struct Join {
    pub account_id: String,
    #[serde(deserialize_with = "secret")]
    pub account_token: Secret,
    #[serde(default, deserialize_with = "maybe_secret")]
    pub signin_context: Option<Secret>,
    pub device_name: String,
    pub control_url: Option<String>,
}

#[derive(Deserialize)]
pub struct Pair {
    #[serde(deserialize_with = "secret")]
    pub code: Secret,
    #[serde(default)]
    pub addresses: Vec<String>,
}

#[derive(Deserialize)]
pub struct PairConfirm {
    pub pair: u64,
    pub accepted: bool,
}

/// Pairing with a computer of the account by a code that is compared on another one.
#[derive(Deserialize)]
pub struct Compare {
    /// Its name in the account's list.
    pub computer: String,
    #[serde(default)]
    pub addresses: Vec<String>,
}

#[derive(Deserialize)]
pub struct CompareConfirm {
    pub compare: u64,
    /// The code that the other computer shows. The person's yes is for this one.
    pub code: String,
    pub same: bool,
}

/// Asking a computer what became of a pairing without an answer.
#[derive(Deserialize)]
pub struct LookAgain {
    /// Its name in the account's list.
    pub computer: String,
}

/// The answer to the offer of a computer to pair with others, too.
#[derive(Deserialize)]
pub struct AnswerOffer {
    pub accept: bool,
    /// The names that have to stand there, in any order. Without them, it's whatever stands there.
    pub computers: Option<Vec<String>>,
}

/// A page of the app.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "page", rename_all = "snake_case")]
pub enum PageName {
    App,
    Home,
    Bell,
    /// By its name or its id.
    Fonso {
        fonso: String,
    },
    Question {
        question: String,
    },
    Approval {
        approval: String,
        /// Its name. Two computers can have different approvals with the same id.
        computer: Option<String>,
    },
    /// The chat of a Fonso, by its name or its id.
    Chat {
        fonso: String,
        /// How much of the Fonso's work it shows. If it isn't said, it's as before.
        level: Option<Level>,
        /// So many letters of each row come along. Without it, only how long each text is.
        words: Option<usize>,
    },
    /// The step that is open over the chat of this Fonso.
    Step {
        fonso: String,
        /// So many letters of each text come along.
        words: Option<usize>,
    },
    /// The search in that chat.
    Search {
        fonso: String,
        /// So many letters of each hit come along.
        words: Option<usize>,
    },
}

pub struct Wait {
    pub until: Until,
    /// The one that comes back with the end. If it isn't said, it's the one that the condition is about.
    pub page: PageName,
}

/// A question or an approval.
#[derive(Clone, Deserialize)]
#[serde(untagged)]
pub enum Thing {
    Question {
        question: String,
    },
    Approval {
        approval: String,
        computer: Option<String>,
    },
}

impl Thing {
    pub fn page(&self) -> PageName {
        match self.clone() {
            Self::Question { question } => PageName::Question { question },
            Self::Approval { approval, computer } => PageName::Approval { approval, computer },
        }
    }
}

#[derive(Deserialize)]
pub struct Answer {
    #[serde(flatten)]
    pub thing: Thing,
    /// The label of an option, or its id in an approval.
    pub option: Option<String>,
    /// Own words.
    pub text: Option<String>,
    /// The paths of photos that go along, on this computer.
    #[serde(default)]
    pub photos: Vec<String>,
}

/// A question back about a question.
#[derive(Deserialize)]
pub struct AskBack {
    pub question: String,
    pub text: String,
    #[serde(default)]
    pub photos: Vec<String>,
}

/// A message to a Fonso.
#[derive(Deserialize)]
pub struct Write {
    pub fonso: String,
    #[serde(default)]
    pub text: String,
    /// The paths of files that go along, on this computer.
    #[serde(default)]
    pub files: Vec<String>,
}

/// A voice message to a Fonso.
#[derive(Deserialize)]
pub struct Speak {
    pub fonso: String,
    /// The path of a WAV file on this computer. It counts as what was recorded.
    pub file: String,
}

/// A call with a Fonso.
#[derive(Deserialize)]
pub struct Call {
    pub fonso: String,
    /// Without it nobody is called.
    #[serde(default)]
    pub costs_money: bool,
}

/// Another model for a Fonso, by the ids that `model` names.
#[derive(Deserialize)]
pub struct ChooseModel {
    pub fonso: String,
    pub provider: String,
    pub model: String,
    pub effort: Option<String>,
    pub speed: Option<String>,
}

/// What the person does with something that was said and isn't text.
#[derive(Deserialize)]
pub struct Speech {
    pub fonso: String,
    #[serde(rename = "do")]
    pub what: WithSpeech,
}

#[derive(Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WithSpeech {
    /// "Use it" or "Try again".
    Use,
    /// "Discard" or "Cancel".
    Discard,
}

/// Which Fonso.
#[derive(Deserialize)]
struct One {
    fonso: String,
}

/// What the person does with rooms.
pub enum OnRoom {
    Make(MakeRoom),
    /// With the Fonso, by its name or its id.
    Invite(InARoom, String),
    Remove(InARoom, String),
    Leave(InARoom),
    End(InARoom),
}

impl OnRoom {
    /// The name of the computer that does it, if the script has said one.
    pub fn computer(&self) -> Option<&str> {
        match self {
            Self::Make(its) => its.computer.as_deref(),
            Self::Invite(its, _) | Self::Remove(its, _) | Self::Leave(its) | Self::End(its) => {
                its.computer.as_deref()
            }
        }
    }
}

/// A new room.
#[derive(Deserialize)]
pub struct MakeRoom {
    pub title: String,
    /// Who is in it from the beginning, by their names or their ids.
    #[serde(default)]
    pub fonsos: Vec<String>,
    /// Every Fonso can join it.
    #[serde(default)]
    pub open: bool,
    pub computer: Option<String>,
}

/// A room, by its id.
#[derive(Deserialize)]
pub struct InARoom {
    pub room: String,
    pub computer: Option<String>,
}

/// A Fonso in a room, or one who isn't yet.
#[derive(Deserialize)]
struct WithFonso {
    #[serde(flatten)]
    its: InARoom,
    fonso: String,
}

/// A message in the chat of a Fonso, by its id.
#[derive(Deserialize)]
pub struct Message {
    pub fonso: String,
    pub message: String,
}

#[derive(Deserialize)]
pub struct Scroll {
    pub fonso: String,
    pub to: Way,
}

#[derive(Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Way {
    Older,
    Newer,
    /// Back to the newest messages.
    End,
}

/// Something in the chat of a Fonso.
#[derive(Deserialize)]
pub struct InChat<T> {
    pub fonso: String,
    #[serde(flatten)]
    pub what: T,
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum GoTo {
    /// By the name under which the chat's computer has it.
    Message { message: String },
    /// By its key, when it's on the page already.
    Row { row: String },
}

#[derive(Deserialize)]
pub struct ShowsLevel {
    pub fonso: String,
    pub level: Level,
}

/// The commands with "/" of a chat.
#[derive(Deserialize)]
pub struct ListsCommands {
    pub fonso: String,
    /// Only those with these words, as the app finds them.
    #[serde(default)]
    pub find: String,
}

/// One of them.
#[derive(Clone, Deserialize)]
pub struct OneCommand {
    pub fonso: String,
    /// Its id.
    pub command: String,
    /// The service that has it, if two have one with this id.
    pub service: Option<String>,
    /// What it gets instead of the service's own values, by their keys.
    #[serde(default)]
    pub values: Map<String, Value>,
}

/// A step of the work in the chat of a Fonso.
#[derive(Deserialize)]
pub struct StepOf {
    pub fonso: String,
    /// So many letters of each text come along, as in a chat.
    pub words: Option<usize>,
    #[serde(flatten)]
    pub to: StepTo,
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum StepTo {
    /// By the name that its row has.
    Call { call: String },
    /// The one beside the step that is open.
    Beside { to: Beside },
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Beside {
    Before,
    Next,
}

/// The search in the chat of a Fonso.
#[derive(Deserialize)]
pub struct SearchOf {
    pub fonso: String,
    pub words: Option<usize>,
    #[serde(flatten)]
    pub what: SearchFor,
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum SearchFor {
    Text {
        text: String,
    },
    More {
        #[expect(dead_code, reason = "it has only one word")]
        to: More,
    },
    /// Goes to the hit with this number.
    Hit {
        hit: usize,
    },
}

/// More hits.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum More {
    More,
}

/// Something that a row of a chat names.
#[derive(Deserialize)]
pub struct DocumentOf {
    pub fonso: String,
    /// The key of the row.
    pub row: String,
    /// Its place among what the row names.
    #[serde(default)]
    pub number: usize,
}

/// What a Fonso has made.
#[derive(Clone, Deserialize)]
pub struct ArtifactsOf {
    /// Its name or its id.
    pub fonso: String,
    /// Goes on in the list that is open. Without it, the list is opened anew.
    pub to: Option<ToOlder>,
}

/// Something about a Fonso's move to another computer.
#[derive(Clone, Deserialize)]
pub struct MoveOf {
    /// Its name or its id.
    pub fonso: String,
    #[serde(flatten)]
    pub what: MoveDo,
}

#[derive(Clone, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum MoveDo {
    /// Which computers there are.
    List,
    /// It goes to this one, by its name or its id on the list.
    Start { to: String },
    /// How it goes, until it's over.
    Follow,
    /// "Stop the move".
    Stop,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToOlder {
    Older,
}

/// The document that is shown as a page of the web.
#[derive(Clone, Deserialize)]
#[serde(untagged)]
pub enum WebPageOf {
    /// A file, read with the rights of this Fonso.
    File {
        /// Its name or its id.
        fonso: String,
        path: String,
    },
    /// Something that hangs on a question.
    Attachment { question: String, artifact: String },
}

/// A file of the page that is open.
#[derive(Clone, Deserialize)]
pub struct FileOfPage {
    /// The path of its address, encoded and with its slash in front, as a web view asks for it.
    pub path: String,
}

/// The notices of all computers, or one of them.
#[derive(Deserialize)]
pub struct NoticesOf {
    /// So many letters of each text come along. Without it, only how long each text is.
    pub words: Option<usize>,
    /// Opens this one, and so it's read.
    pub open: Option<NoticeOf>,
    /// Opens this one and puts it away.
    pub dismiss: Option<NoticeOf>,
}

/// Two computers count their notices both from 1.
#[derive(Deserialize)]
pub struct NoticeOf {
    /// Its name.
    pub computer: String,
    pub id: i64,
}

#[derive(Deserialize)]
pub struct Network {
    pub there: bool,
}

#[derive(Deserialize)]
pub struct BudgetsOf {
    #[serde(default)]
    pub closed: bool,
}

#[derive(Deserialize)]
pub struct ContextOf {
    pub fonso: String,
    #[serde(default)]
    pub older: bool,
    #[serde(default)]
    pub closed: bool,
}

fn secret<'a, D: serde::Deserializer<'a>>(from: D) -> Result<Secret, D::Error> {
    String::deserialize(from).map(Secret::new)
}

fn maybe_secret<'a, D: serde::Deserializer<'a>>(from: D) -> Result<Option<Secret>, D::Error> {
    Ok(Option::<String>::deserialize(from)?.map(Secret::new))
}

/// Why something wasn't done: a code for the script, and a sentence for whoever reads its record.
#[derive(Debug)]
pub struct Refusal {
    pub code: String,
    message: String,
    /// What else the script has to know.
    more: Box<Map<String, Value>>,
}

impl Refusal {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            more: Box::default(),
        }
    }

    pub fn with(mut self, name: &str, value: impl Into<Value>) -> Self {
        self.more.insert(name.to_owned(), value.into());
        self
    }

    fn json(self) -> Value {
        let mut all = *self.more;
        all.insert("code".to_owned(), self.code.into());
        all.insert("message".to_owned(), self.message.into());
        Value::Object(all)
    }
}

/// How a command has ended.
pub type End = Result<Value, Refusal>;

/// The time for a command that names none, as long as the scripts wait.
const TIME: u64 = 115_000;

/// Reads a line. When it can't be read, its number comes back if there was one.
pub fn read(line: &str) -> Result<Asked, (Option<u64>, Refusal)> {
    #[derive(Deserialize)]
    struct Head<'a> {
        id: u64,
        op: std::borrow::Cow<'a, str>,
        timeout_ms: Option<u64>,
    }
    let head: Head<'_> = serde_json::from_str(line).map_err(|_| {
        let message = "a line is an object with \"id\", a number, and \"op\", a text";
        (None, Refusal::new("bad_request", message))
    })?;
    let op = match &*head.op {
        "open" => members(line).map(Op::Open),
        "join" => members(line).map(Op::Join),
        "pair" => members(line).map(Op::Pair),
        "pair_confirm" => members(line).map(Op::PairConfirm),
        "compare" => members(line).map(Op::Compare),
        "compare_confirm" => members(line).map(Op::CompareConfirm),
        "look_again" => members(line).map(Op::LookAgain),
        "offer" => members(line).map(Op::Offer),
        "show" => members(line).map(Op::Show),
        "state" => members(line).map(Op::State),
        "wait" => wait(line).map(Op::Wait),
        "answer" => members(line).map(Op::Answer),
        "decline" => members(line).map(Op::Decline),
        "ask_back" => members(line).map(Op::AskBack),
        "write" => members(line)
            .filter(|its: &Write| !its.text.trim().is_empty() || !its.files.is_empty())
            .map(Op::Write),
        "speak" => members(line).map(Op::Speak),
        "speech" => members(line).map(Op::Speech),
        "call" => members(line).map(Op::Call),
        "stop" => members(line).map(|One { fonso }| Op::Stop(fonso)),
        "model" => members(line).map(|One { fonso }| Op::Model(fonso)),
        "choose_model" => members(line).map(Op::ChooseModel),
        "make_room" => members(line).map(|its| Op::OnRoom(OnRoom::Make(its))),
        "invite" => members(line)
            .map(|WithFonso { its, fonso }| Op::OnRoom(OnRoom::Invite(its, fonso))),
        "remove" => members(line)
            .map(|WithFonso { its, fonso }| Op::OnRoom(OnRoom::Remove(its, fonso))),
        "leave_room" => members(line).map(|its| Op::OnRoom(OnRoom::Leave(its))),
        "end_room" => members(line).map(|its| Op::OnRoom(OnRoom::End(its))),
        "take_back" => members(line).map(|its| Op::OnMessage(its, OnMessage::Edit)),
        "send_again" => members(line).map(|its| Op::OnMessage(its, OnMessage::SendAgain)),
        "delete" => members(line).map(|its| Op::OnMessage(its, OnMessage::Delete)),
        "scroll" => members(line).map(Op::Scroll),
        "go_to" => members(line).map(Op::GoTo),
        "level" => members(line).map(Op::Level),
        "commands" => members(line).map(Op::Commands),
        "preview" => members(line).map(Op::Preview),
        "run" => members(line).map(Op::Run),
        "step" => members(line).map(Op::Step),
        "search" => members(line)
            .filter(|its: &SearchOf| !matches!(&its.what, SearchFor::Text { text } if text.trim().is_empty()))
            .map(Op::Search),
        "document" => members(line).map(Op::Document),
        "thread" => members(line).map(Op::Thread),
        "artifacts" => members(line).map(Op::Artifacts),
        "move" => members(line).map(Op::Move),
        "web_page" => members(line).map(Op::WebPage),
        "page_file" => members(line).map(Op::PageFile),
        "notices" => members(line)
            .filter(|its: &NoticesOf| its.open.is_none() || its.dismiss.is_none())
            .map(Op::Notices),
        "budgets" => members(line).map(Op::Budgets),
        "context" => members(line).filter(|its: &ContextOf| !(its.older && its.closed)).map(Op::Context),
        "traffic" => Some(Op::Traffic),
        "front" => Some(Op::Front),
        "back" => Some(Op::Back),
        "network" => members(line).map(Op::Network),
        "lock" => Some(Op::Lock),
        "unlock" => Some(Op::Unlock),
        "presence" => Some(Op::Presence),
        "leave" => Some(Op::Leave),
        _ => {
            let why = Refusal::new("unknown_op", "the README names every \"op\"");
            return Err((Some(head.id), why));
        }
    };
    let time = Duration::from_millis(head.timeout_ms.unwrap_or(TIME));
    match op {
        Some(op) => Ok(Asked {
            id: head.id,
            time,
            op,
        }),
        None => {
            let message = "the members aren't those that the README names for this \"op\"";
            Err((Some(head.id), Refusal::new("bad_request", message)))
        }
    }
}

fn members<T: DeserializeOwned>(line: &str) -> Option<T> {
    serde_json::from_str(line).ok()
}

fn wait(line: &str) -> Option<Wait> {
    #[derive(Deserialize)]
    struct Members {
        until: Until,
        #[serde(default)]
        page: Option<serde::de::IgnoredAny>,
    }
    let Members { until, page } = members(line)?;
    let page = match page {
        Some(_) => members(line)?,
        None => until.page(),
    };
    Some(Wait { until, page })
}

/// Something of a command that hasn't ended.
pub fn tell(id: u64, event: Value) {
    write(&json!({"id": id, "event": event}));
}

/// Something that nobody has asked for.
pub fn tell_all(event: Value) {
    write(&json!({"event": event}));
}

/// The end of a command. `None` for a line without a readable number.
pub fn end(id: Option<u64>, end: End) {
    write(&match end {
        Ok(ok) => json!({"id": id, "ok": ok}),
        Err(why) => json!({"id": id, "error": why.json()}),
    });
}

fn write(line: &Value) {
    let mut out = std::io::stdout().lock();
    let written = writeln!(out, "{line}").and_then(|()| out.flush());
    if written.is_err() {
        // Nobody reads any more, so nobody will ask for anything either.
        std::process::exit(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spending_commands_name_their_page_and_action() {
        assert!(matches!(
            read(r#"{"id":1,"op":"budgets"}"#),
            Ok(Asked {
                op: Op::Budgets(BudgetsOf { closed: false }),
                ..
            })
        ));
        assert!(matches!(
            read(r#"{"id":2,"op":"budgets","closed":true}"#),
            Ok(Asked {
                op: Op::Budgets(BudgetsOf { closed: true }),
                ..
            })
        ));
        assert!(
            matches!(read(r#"{"id":3,"op":"context","fonso":"Ada","older":true}"#), Ok(Asked { op: Op::Context(ContextOf { fonso, older: true, closed: false }), .. }) if fonso == "Ada")
        );
        assert!(read(r#"{"id":3,"op":"context","older":true}"#).is_err());
        assert!(matches!(
            read(r#"{"id":4,"op":"traffic"}"#),
            Ok(Asked {
                op: Op::Traffic,
                ..
            })
        ));
    }

    #[test]
    fn a_line_that_cant_be_read_isnt_quoted() {
        for line in [
            r#"{"id":1,"op":"join","account_id":7,"account_token":"tok-secret"}"#,
            r#"{"id":1,"op":"tok-secret"}"#,
            r#"tok-secret"#,
            r#"{"id":1,"op":"wait","until":{"standing":"tok-secret"}}"#,
        ] {
            let Err((id, why)) = read(line) else {
                panic!("it was read: {line}");
            };
            assert_eq!(id.is_some(), line.starts_with('{'));
            assert!(!why.json().to_string().contains("tok-secret"));
        }
    }

    #[test]
    fn an_answer_names_its_thing() {
        let read = |line| match read(line) {
            Ok(Asked {
                op: Op::Answer(answer),
                ..
            }) => (answer.thing.page(), answer.option, answer.text),
            _ => panic!("it's an answer: {line}"),
        };
        assert_eq!(
            read(r#"{"id":1,"op":"answer","question":"ask_1","text":"Tea"}"#),
            (
                PageName::Question {
                    question: "ask_1".to_owned()
                },
                None,
                Some("Tea".to_owned())
            )
        );
        assert_eq!(
            read(
                r#"{"id":1,"op":"answer","approval":"el_1","computer":"studio","option":"allow"}"#
            ),
            (
                PageName::Approval {
                    approval: "el_1".to_owned(),
                    computer: Some("studio".to_owned())
                },
                Some("allow".to_owned()),
                None
            )
        );
    }
}
