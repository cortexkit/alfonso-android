//! What stays on the disk for the next start of the app: the last list of one computer.
//!
//! It says which reader has made it and for which features. When one of them has changed, the rows are still shown, but the
//! version isn't used: the computer would answer that nothing has changed, and what the new reader understands would never
//! come.

use std::{borrow::Cow, sync::Arc};

use phone_merge::Millis;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::value::RawValue;

use crate::{
    CLIENT_FEATURES, limits,
    list::{Carried, HeldModule, WentBack},
};

/// The format of the bytes. Another one is no list.
const FORMAT: u32 = 3;

/// Which reader has made the rows. Raise it whenever the same answer gives other rows than before.
const READER: u32 = 4;

#[derive(Serialize, Deserialize)]
struct Kept<'a> {
    format: u32,
    reader: u32,
    features: Vec<Cow<'a, str>>,
    checked_at: Millis,
    version: Option<Arc<str>>,
    modules: Vec<HeldModule>,
    #[serde(
        default,
        deserialize_with = "read_notice",
        skip_serializing_if = "Option::is_none"
    )]
    went_back: Option<WentBack>,
}

fn read_notice<'de, D: Deserializer<'de>>(from: D) -> Result<Option<WentBack>, D::Error> {
    let raw = Option::<&RawValue>::deserialize(from)?;
    Ok(raw.and_then(WentBack::read))
}

/// Only the first member, which every format has.
#[derive(Deserialize)]
struct Which {
    format: u32,
}

/// Rows that may have a mail address in them are left out and counted. Then the version is left out, too, so that the whole
/// list is asked for.
pub(crate) fn write(
    checked_at: Millis,
    version: Option<&Arc<str>>,
    modules: &[HeldModule],
    went_back: Option<WentBack>,
) -> Vec<u8> {
    let mut is_whole = true;
    let modules = (modules.iter())
        .map(|module| {
            let public = |row: &Arc<crate::held::Held>| !row.is_private();
            let rows: Vec<_> = module
                .rows
                .iter()
                .filter(|row| public(row))
                .cloned()
                .collect();
            let carried: Vec<Carried> = (module.carried.iter())
                .filter(|old| public(&old.row))
                .cloned()
                .collect();
            let left_out = module.rows.len() + module.carried.len() - rows.len() - carried.len();
            is_whole &= left_out == 0 && module.not_kept == 0;
            HeldModule {
                id: module.id.clone(),
                standing: module.standing,
                rows,
                carried,
                unreadable: module.unreadable,
                incomplete: module.incomplete,
                not_kept: (module.not_kept)
                    .saturating_add(u32::try_from(left_out).unwrap_or(u32::MAX)),
            }
        })
        .collect();
    let kept = Kept {
        format: FORMAT,
        reader: READER,
        features: CLIENT_FEATURES
            .iter()
            .map(|one| Cow::Borrowed(*one))
            .collect(),
        checked_at,
        version: version.filter(|_| is_whole).cloned(),
        modules,
        went_back,
    };
    serde_json::to_vec(&kept).unwrap_or_default()
}

pub(crate) struct Restored {
    pub checked_at: Millis,
    pub version: Option<Arc<str>>,
    pub modules: Vec<HeldModule>,
    pub went_back: Option<WentBack>,
}

/// `None` if there's no list in it that this version of the app can read.
pub(crate) fn read(bytes: &[u8]) -> Option<Restored> {
    if bytes.len() > 2 * limits::ANSWER {
        return None;
    }
    let which: Which = serde_json::from_slice(bytes).ok()?;
    if which.format != FORMAT {
        return None;
    }
    let mut kept: Kept<'_> = serde_json::from_slice(bytes).ok()?;
    for module in &mut kept.modules {
        let carried = module.carried.iter_mut().map(|old| &mut old.row);
        for row in module.rows.iter_mut().chain(carried) {
            Arc::make_mut(row).fold();
        }
    }
    let is_same = kept.reader == READER && kept.features.iter().eq(CLIENT_FEATURES.iter());
    Some(Restored {
        checked_at: kept.checked_at,
        version: kept.version.filter(|_| is_same),
        modules: kept.modules,
        went_back: kept.went_back,
    })
}
