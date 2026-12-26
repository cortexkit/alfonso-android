//! What a watch says about a board: only its version, and never the board itself.

use std::sync::Arc;

use phone_merge::FonsoId;

use crate::json::{Members, Unexpected};

/// What a notice of `board.versions_watch` says about the board of one Fonso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Told {
    /// The board has this version now. Whoever holds another one has to read it.
    ///
    /// A version is made of what the board says, so it comes back when the board does.
    Version(Arc<str>),
    /// The computer knows no board of this Fonso.
    NoBoard,
    /// The computer doesn't give the board to this phone. Asking for it wouldn't help.
    Refused,
    /// Nothing that says which version is there, or nothing about this Fonso. The board has to be read.
    Nothing,
}

/// Reads a notice of `board.versions_watch`, for the board of one Fonso.
///
/// # Errors
///
/// [`Unexpected`] if it isn't such a notice at all.
pub fn read_versions(notice: &[u8], fonso: &FonsoId) -> Result<Told, Unexpected> {
    let members = Members::of_answer(notice)?;
    if members.text("kind").as_deref() != Some("changes") {
        // Something of a later version. That it came is all that can be said.
        return Ok(Told::Nothing);
    }
    let boards = (members.list("boards"))
        .ok_or_else(|| Unexpected::new("the list `boards` is missing or not a list"))?;
    let mut named = (boards.into_iter().filter_map(Members::of))
        .filter(|board| board.text("agentId").as_deref() == Some(fonso.as_str()));
    // Were it there twice, nobody could say which one counts.
    let (Some(board), None) = (named.next(), named.next()) else {
        return Ok(Told::Nothing);
    };
    if let Some(error) = board.object("error") {
        return Ok(match error.text("code").as_deref() {
            Some("not_found") => Told::NoBoard,
            _ => Told::Refused,
        });
    }
    Ok(board
        .text("version")
        .map_or(Told::Nothing, |version| Told::Version(version.into())))
}
