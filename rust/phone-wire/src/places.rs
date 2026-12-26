//! `agent.where_many`: which computer each Fonso is on.

use cortexkit_agent_identity::{
    AgentMoving, AgentWhereEntry, MoveDiagnostic, MoveError, MoveWarning, Presence,
};
use serde::Deserialize;
use serde_json::value::RawValue;

use crate::answer::{Fields, Json, Listed, Unexpected, Unreadable, body, object};

open_words! {
    /// Where a Fonso is, seen from the computer that answers.
    PlaceStatus {
        /// The answering computer holds it.
        HeldHere => "held_here",
        /// Another computer holds it; [`Place::holder_box`] says which.
        HeldElsewhere => "held_elsewhere",
        /// No computer has claimed it. A Fonso that has never had a session is like this.
        Unclaimed => "unclaimed",
        /// It rests in an archive file and runs on no computer.
        Archived => "archived",
    }
}

/// Where one Fonso is, in the words of the computer that was asked.
///
/// Two computers can answer differently for the same Fonso. This crate doesn't choose between them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The Fonso.
    pub agent_id: String,
    /// Whether it is held here, elsewhere, by nobody, or archived.
    pub status: PlaceStatus,
    /// The answering computer has a claim on record, or shares with no other computer and so needs none.
    pub known: bool,
    /// The holder as the claim names it. Older claims name it in another form than a box id, so compare computers by
    /// [`holder_box`](Self::holder_box).
    pub holder: Option<String>,
    /// The box id of the computer that holds it: 32 lowercase hexadecimal characters. `None` if it isn't known.
    pub holder_box: Option<String>,
    /// The name of the computer that holds it, for showing only.
    pub holder_name: Option<String>,
    /// The epoch of the claim that the answer was made from. Zero without a claim.
    pub epoch: i64,
    /// The move on record with the claim. It doesn't mean that a move is under way; that is
    /// [`moving`](Self::moving).
    pub cut_id: Option<String>,
    /// When the computer last read the claim, in Unix milliseconds.
    pub read_at_ms: Option<i64>,
    /// The computer hasn't confirmed this with the others lately. Just after its start a computer has answered
    /// "held elsewhere" for a Fonso it holds itself.
    pub stale: bool,
    /// The move between computers that is under way.
    pub moving: Option<AgentMoving>,
    /// Failures of moves, also of earlier ones. Empty if the answer names none.
    pub move_errors: Vec<MoveError>,
    /// Warnings of moves, also of earlier ones. Empty if the answer names none.
    pub move_warnings: Vec<MoveWarning>,
    /// Details of moves for support, also of earlier ones. Empty if the answer names none.
    pub move_diagnostics: Vec<MoveDiagnostic>,
    /// The archive it rests in, if it is archived.
    pub archive_id: Option<String>,
    /// The box id of the computer that wrote the archive. The file may have been copied elsewhere since.
    pub archived_on: Option<String>,
    /// The name of the computer that wrote the archive.
    pub archived_on_name: Option<String>,
}

/// The fields of an archived Fonso, which the shared crate doesn't have.
#[derive(Deserialize)]
struct Archive {
    archive_id: Option<String>,
    archived_on: Option<String>,
    archived_on_name: Option<String>,
}

#[derive(Deserialize)]
struct Answer<'a> {
    #[serde(borrow)]
    agents: Vec<&'a RawValue>,
}

/// Reads an answer of `agent.where_many`.
///
/// The computer leaves out a Fonso it doesn't know, without a word about it. The caller has to compare the rows, and
/// the unreadable ones, with the ids it asked for.
pub fn read_where_many(bytes: &[u8]) -> Result<Listed<Place>, Unexpected> {
    let answer: Answer<'_> = object(body(bytes)?).map_err(Unexpected::new)?;
    Ok(Listed::read(answer.agents, read_place))
}

fn read_place(raw: &RawValue) -> Result<Place, Unreadable> {
    match (object::<AgentWhereEntry>(raw), object::<Archive>(raw)) {
        (Ok(entry), Ok(archive)) => Ok(place(entry, archive)),
        (Err(reason), _) | (_, Err(reason)) => {
            let id = Fields::of(raw).text("agent_id");
            Err(Unreadable {
                agent_id: id.clone(),
                id,
                reason,
                raw: Json::copy(raw),
            })
        }
    }
}

fn place(entry: AgentWhereEntry, archive: Archive) -> Place {
    let at = entry.whereabouts;
    Place {
        agent_id: entry.agent_id,
        // Through the word, so that "archived" is found whether or not the shared crate has a name for it.
        status: PlaceStatus::from(String::from(at.status)),
        known: at.known,
        holder: at.holder,
        holder_box: at.holder_box,
        holder_name: at.holder_name,
        epoch: at.epoch,
        cut_id: at.cut_id,
        read_at_ms: at.read_at_ms,
        stale: at.stale,
        moving: match at.moving {
            Presence::Present(moving) => Some(moving),
            _ => None,
        },
        move_errors: list(at.move_errors),
        move_warnings: list(at.move_warnings),
        move_diagnostics: list(at.move_diagnostics),
        archive_id: archive.archive_id,
        archived_on: archive.archived_on,
        archived_on_name: archive.archived_on_name,
    }
}

fn list<T>(from: Presence<Vec<T>>) -> Vec<T> {
    match from {
        Presence::Present(items) => items,
        _ => Vec::new(),
    }
}
