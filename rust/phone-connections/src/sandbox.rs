//! Reading `connectors.list` of the program that runs servers on the computer itself: what the sandbox of each may reach.

use serde_json::value::RawValue;

use crate::{
    json::{Member, Members, Unexpected},
    limits,
    rows::{Access, NotStarted, Sandbox, ServerState},
    words::TheirWords,
};

/// What an answer says about one server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum About {
    Is(Sandbox),
    /// The computer has no such server in its settings.
    NotThere,
    /// Its row can't be read, or a row that can't be read may be its own.
    CantRead,
}

/// Reads an answer to `connectors.list` for the server with this short name.
pub(crate) fn read(body: &[u8], server: &str) -> Result<About, Unexpected> {
    let members = Members::of_answer(body)?;
    let rows = members.rows("rows")?;
    let id = format!("mcp:{server}");
    let mut found = Vec::new();
    let mut is_unclear = false;
    for raw in rows {
        let row = Members::of(raw);
        match row.as_ref().and_then(|row| row.id("id")) {
            Some(its) if *its == *id => found.push(row),
            Some(_) => {}
            None => is_unclear = true,
        }
    }
    Ok(match &found[..] {
        [] if is_unclear => About::CantRead,
        [] => About::NotThere,
        [Some(row)] => sandbox(row, by_the_system(&members)).map_or(About::CantRead, About::Is),
        _ => About::CantRead,
    })
}

/// Whether the computer can't limit programs at all. While it hasn't found out what it can do, it leaves the list out.
fn by_the_system(members: &Members<'_>) -> Option<bool> {
    let choices = members.list("access_choices")?;
    let is_said = |raw: &&RawValue| {
        let reason = Members::of(raw).and_then(|choice| choice.text("reason"));
        reason.as_deref() == Some("windows_runs_as_you")
    };
    Some(choices.iter().any(is_said))
}

/// `None` if what it may reach can't be said in full. A folder that is left out would make the sandbox look tighter than it is.
fn sandbox(row: &Members<'_>, by_the_system: Option<bool>) -> Option<Sandbox> {
    let access = row.object("access")?;
    let folders = access.texts("folders")?;
    let shown = |path: &String| TheirWords::of(path, limits::ID);
    let folders: Vec<TheirWords> = folders.iter().map(shown).collect::<Option<_>>()?;
    let access_now = match access.text("effective")?.as_str() {
        "folders_internet" => Access::Folders { internet: true },
        "folders_offline" => Access::Folders { internet: false },
        "full" => Access::Full { by_the_system },
        _ => return None,
    };
    let working_folder = match access.get("working_folder") {
        Member::Absent | Member::Null => None,
        _ => Some(shown(&access.text("working_folder")?)?),
    };
    Some(Sandbox {
        access: access_now,
        // With full access they limit nothing.
        folders: match access_now {
            Access::Folders { .. } => folders,
            Access::Full { .. } => Vec::new(),
        },
        working_folder,
        server: server(row),
    })
}

fn server(row: &Members<'_>) -> ServerState {
    let Some(status) = row.object("status") else {
        return ServerState::Unknown;
    };
    let why = || match status.text("reason").as_deref() {
        Some("cwd_outside_folders") => NotStarted::FolderOutside,
        Some("access_unavailable") => NotStarted::NoSandbox,
        Some("launcher_missing") => NotStarted::LauncherMissing,
        Some("sandbox_failed") => NotStarted::SandboxFailed,
        Some("exec") => NotStarted::CantRun,
        Some("initialize_timeout") => NotStarted::TooSlow,
        Some("credential_resolution") => NotStarted::Credential,
        Some("early_exit") => NotStarted::EndedEarly,
        _ => NotStarted::Other,
    };
    match status.text("state").as_deref() {
        Some("running") => ServerState::Running,
        Some("starting") => ServerState::Starting,
        Some("ready") => ServerState::Ready,
        Some("disabled") => ServerState::SwitchedOff,
        Some("refused") => ServerState::Refused(why()),
        Some("failed") => ServerState::Failed(why()),
        _ => ServerState::Unknown,
    }
}

/// The code with which that program says that it tells this phone nothing.
pub(crate) const NOT_ADMITTED: &str = "not admitted";
