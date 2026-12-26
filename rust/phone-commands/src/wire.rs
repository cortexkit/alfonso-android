//! What Chat Views is asked, and what its answers mean. The contract is `user-commands/v1`.
//!
//! An answer is read member by member. A command that can't be read is left out and hides no other one, because one service's mistake
//! must not take away what another one offers.

use phone_wire::Json;
use phone_wire::services::OCCIPITAL;
use serde::Serialize;
use serde_json::value::{RawValue, to_raw_value};
use serde_json::{Map, Number, Value};

use crate::events::{Chat, CommandKey};
use crate::facts::{Fact, Figure, Table, read_facts, read_figure, read_table};
use crate::json::Members;
use crate::press::HowPressed;

/// The service that all of it goes through.
pub(crate) const SERVICE: &str = OCCIPITAL;

/// The three questions. The run itself is a change, which [`Order::Run`](crate::Order::Run) gives away.
pub(crate) const DETAILS: &str = "session.details";
pub(crate) const LIST: &str = "commands.list";
pub(crate) const PREVIEW: &str = "commands.preview";

/// The changed values of a card, by their keys.
pub(crate) type Args = Map<String, Value>;

/// What a chat's commands are about: `runner`, `harness` and `session`, exactly as Chat Views has named them. The app never puts
/// them together, because the runner is another name than any that it knows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Subject(Json);

impl Subject {
    /// Reads the member `subject` of the chat's details. `None` for a chat without one, which has no commands.
    pub fn read(body: &[u8]) -> Option<Self> {
        let details = Members::of_body(body)?;
        let subject = details.members("subject")?;
        let is_right = |name| {
            let length = subject.text(name).map_or(0, |text| text.chars().count());
            (1..=256).contains(&length)
        };
        let raw = details.raw("subject")?.to_owned();
        ["runner", "harness", "session"]
            .into_iter()
            .all(is_right)
            .then(|| Self(raw.into()))
    }

    /// The three names, as they have come.
    pub fn names(&self) -> &Json {
        &self.0
    }

    /// As a request names it.
    pub fn wrapped(&self) -> Json {
        json(&InRequest {
            kind: "session",
            session: &self.0,
        })
    }
}

#[derive(Serialize)]
struct InRequest<'a> {
    kind: &'static str,
    session: &'a RawValue,
}

/// Everything here is made of texts and of JSON that was read, so it can always be written.
pub(crate) fn json(value: &impl Serialize) -> Json {
    to_raw_value(value).expect("it's plain data").into()
}

pub(crate) fn details_params(chat: &Chat) -> String {
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Params<'a> {
        harness: &'a str,
        session: &'a str,
        command_subject: bool,
    }
    let params = Params {
        harness: &chat.harness,
        session: &chat.session,
        command_subject: true,
    };
    json(&params).get().to_owned()
}

pub(crate) fn list_params(subject: &Subject) -> String {
    #[derive(Serialize)]
    struct Params<'a> {
        subject: &'a RawValue,
    }
    let subject = subject.wrapped();
    json(&Params { subject: &subject }).get().to_owned()
}

pub(crate) fn preview_params(command: &CommandKey, subject: &Subject, args: &Args) -> String {
    #[derive(Serialize)]
    struct Params<'a> {
        module: &'a str,
        id: &'a str,
        subject: &'a RawValue,
        args: &'a Args,
    }
    let params = Params {
        module: &command.service,
        id: &command.id,
        subject: &subject.wrapped(),
        args,
    };
    json(&params).get().to_owned()
}

/// A command that the card can show.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Command {
    pub key: CommandKey,
    pub title: String,
    pub summary: String,
    pub args: Vec<Arg>,
    /// `None` for one that is never run from here.
    pub press: Option<HowPressed>,
    /// Its service has to let the person approve it on the computer.
    pub is_approved_there: bool,
}

/// One value of a command.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Arg {
    pub key: String,
    pub label: String,
    pub kind: ArgKind,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ArgKind {
    Text(Option<String>),
    Number(Option<Number>),
    /// The options with their values and labels.
    Choice(Vec<(String, String)>, Option<String>),
    Switch(Option<bool>),
    Fonso(Option<String>),
    /// This version can't show it, and the default of the service stands.
    Fixed,
}

pub(crate) const LONGEST_TEXT: usize = 2_000;
pub(crate) const LONGEST_FONSO: usize = 128;

/// Reads the commands that count for a chat. `None` if it's no list at all.
pub(crate) fn read_list(body: &[u8]) -> Option<Vec<Command>> {
    let entries = Members::of_body(body)?.list("commands")?;
    let mut commands: Vec<Command> = Vec::new();
    for entry in entries {
        let command = Members::of(entry.get()).and_then(|entry| read_command(&entry));
        if let Some(command) = command
            && commands.iter().all(|other| other.key != command.key)
        {
            commands.push(command);
        }
    }
    Some(commands)
}

fn read_command(entry: &Members) -> Option<Command> {
    let command = entry.members("command")?;
    if command.text("subject")? != "session" {
        return None;
    }
    let mut args: Vec<Arg> = Vec::new();
    for raw in command.list("args")? {
        let arg = read_arg(&Members::of(raw.get())?)?;
        if args.iter().any(|other| other.key == arg.key) {
            return None;
        }
        args.push(arg);
    }
    let effects: Vec<String> = command.get("effects")?;
    if effects.is_empty() {
        return None;
    }
    let is_run = command.members("run").is_some();
    let press = if is_run {
        HowPressed::of(&effects)
    } else {
        None
    };
    Some(Command {
        key: CommandKey {
            service: entry.filled("module")?,
            id: command.filled("id")?,
        },
        title: command.filled("title")?,
        summary: command.text("summary")?,
        args,
        press,
        is_approved_there: effects
            .iter()
            .any(|effect| crate::press::is_approved_there(effect)),
    })
}

/// `None` makes its command one that can't be shown: a value without a default that this version has no field for, or a declaration
/// that contradicts itself.
fn read_arg(arg: &Members) -> Option<Arg> {
    let has_default = arg.is_there("default");
    // One that is there and is something else spoils the declaration.
    fn default<T: serde::de::DeserializeOwned>(arg: &Members) -> Option<Option<T>> {
        match arg.is_there("default") {
            true => arg.get("default").map(Some),
            false => Some(None),
        }
    }
    let kind = match arg.filled("kind")?.as_str() {
        "text" => {
            let text: Option<String> = default(arg)?;
            let fits = |text: &String| text.chars().count() <= LONGEST_TEXT;
            ArgKind::Text(
                text.map(|text| fits(&text).then_some(text).ok_or(()))
                    .transpose()
                    .ok()?,
            )
        }
        "number" => ArgKind::Number(default(arg)?),
        "toggle" => ArgKind::Switch(default(arg)?),
        "agent" => {
            let name: Option<String> = default(arg)?;
            if name.as_ref().is_some_and(|name| !is_a_fonso(name)) {
                return None;
            }
            ArgKind::Fonso(name)
        }
        "choice" => {
            let mut options: Vec<(String, String)> = Vec::new();
            for raw in arg.list("options")? {
                let option = Members::of(raw.get())?;
                let (value, label) = (option.text("value")?, option.text("label")?);
                if options.iter().any(|(other, _)| *other == value) {
                    return None;
                }
                options.push((value, label));
            }
            let chosen: Option<String> = default(arg)?;
            let is_one = |chosen: &String| options.iter().any(|(value, _)| value == chosen);
            if options.is_empty() || chosen.as_ref().is_some_and(|chosen| !is_one(chosen)) {
                return None;
            }
            ArgKind::Choice(options, chosen)
        }
        _ if has_default => ArgKind::Fixed,
        _ => return None,
    };
    Some(Arg {
        key: arg.filled("key")?,
        label: arg.text("label")?,
        kind,
    })
}

pub(crate) fn is_a_fonso(name: &str) -> bool {
    (1..=LONGEST_FONSO).contains(&name.chars().count())
}

/// What a command would do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Preview {
    /// Goes back with the run, byte for byte.
    pub version: String,
    pub look: Look,
}

/// All that the person sees of a preview.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Look {
    pub is_possible: bool,
    pub reason: Option<String>,
    pub effect: Option<String>,
    pub facts: Vec<Fact>,
    pub figure: Option<Figure>,
    pub table: Option<Table>,
}

pub(crate) fn read_preview(body: &[u8]) -> Option<Preview> {
    let preview = Members::of_body(body)?;
    let is_printable = |version: &String| {
        (1..=128).contains(&version.len())
            && version.bytes().all(|byte| (0x20..=0x7e).contains(&byte))
    };
    Some(Preview {
        version: preview.text("version").filter(is_printable)?,
        look: Look {
            is_possible: preview.get("available")?,
            reason: preview.text("reason"),
            effect: preview.text("effect"),
            facts: read_facts(&preview),
            figure: read_figure(&preview),
            table: read_table(&preview),
        },
    })
}

/// The key of the value that a refusal is about, if it's about one.
pub(crate) fn value_refused(code: &str, detail: Option<&[u8]>) -> Option<String> {
    if code != "invalid_params" {
        return None;
    }
    let detail: Members = serde_json::from_slice(detail?).ok()?;
    detail
        .text("field")?
        .strip_prefix("args.")
        .map(str::to_owned)
}
