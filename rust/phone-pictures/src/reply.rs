//! The call `agent.avatar_read` and its answer.

use std::borrow::Cow;
use std::sync::Arc;

use phone_merge::FonsoId;
use phone_views::Picture;
use serde::Deserialize;
use serde_json::{json, value::RawValue};

use crate::events::{Call, Fingerprint, Genome};
use crate::limits::GENOME;
use crate::names::is_fingerprint;

/// A Fonso that a computer is asked for, and the picture that the computer has named for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Asked {
    pub fonso: FonsoId,
    pub picture: Arc<Picture>,
}

/// What the answer says about one Fonso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Said {
    /// Here is the picture that was wanted.
    This(Genome),
    /// The Fonso has another one by now.
    Another {
        fingerprint: Fingerprint,
        kind: String,
        version: Option<i64>,
        genome: Genome,
    },
    /// The Fonso has none there.
    None,
    /// What stands there can't be used.
    Broken,
}

pub(crate) fn call(asked: &[Asked]) -> Call {
    let ids: Vec<&str> = asked.iter().map(|one| one.fonso.as_str()).collect();
    Call {
        service: "entorhinal",
        operation: "agent.avatar_read",
        params: json!({ "agentIds": ids }).to_string(),
    }
}

/// What the answer says about each of those that were asked for, in their order. `None` if it isn't an answer at all.
///
/// The text of a genome is read where it stands in the body and becomes bytes in one step, because four of them are more
/// than 130 KB.
pub(crate) fn read(body: &[u8], asked: &[Asked]) -> Option<Vec<Said>> {
    #[derive(Deserialize)]
    struct Avatars<'a> {
        #[serde(borrow)]
        avatars: Vec<&'a RawValue>,
    }
    /// The body comes bare or inside `{"result": ...}`.
    #[derive(Deserialize)]
    struct Whole<'a> {
        #[serde(borrow)]
        result: Option<Avatars<'a>>,
        #[serde(borrow)]
        avatars: Option<Vec<&'a RawValue>>,
    }
    /// The only thing that has to be readable for a row to cost nobody else anything.
    #[derive(Deserialize)]
    struct Whose<'a> {
        #[serde(borrow, rename = "agentId")]
        fonso: Cow<'a, str>,
    }

    let whole: Whole<'_> = serde_json::from_slice(body).ok()?;
    let rows = match whole.result {
        Some(result) => result.avatars,
        None => whole.avatars?,
    };
    let mut said: Vec<Option<Said>> = vec![None; asked.len()];
    let mut nobodys = false;
    for row in rows {
        let Ok(Whose { fonso }) = serde_json::from_str(row.get()) else {
            nobodys = true;
            continue;
        };
        let Some(place) = asked.iter().position(|one| one.fonso.as_str() == fonso) else {
            continue;
        };
        // The computers repeat a Fonso only when it was asked for twice. A good row isn't lost to a bad one all the same.
        if matches!(said[place], None | Some(Said::Broken)) {
            let read = one(row, &asked[place].picture);
            said[place] = Some(read.unwrap_or(Said::Broken));
        }
    }
    // A row that belongs to nobody may be the one of a Fonso that has none.
    let without = if nobodys { Said::Broken } else { Said::None };
    let said = said
        .into_iter()
        .map(|said| said.unwrap_or_else(|| without.clone()));
    Some(said.collect())
}

fn one(row: &RawValue, wanted: &Picture) -> Option<Said> {
    #[derive(Deserialize)]
    struct Row<'a> {
        #[serde(borrow)]
        genome: Cow<'a, str>,
        #[serde(rename = "type")]
        kind: String,
        version: Option<i64>,
        fingerprint: Option<String>,
    }
    let row: Row<'_> = serde_json::from_str(row.get()).ok()?;
    let genome = bytes(&row.genome)?;
    match row.fingerprint {
        Some(fingerprint) if *fingerprint != *wanted.fingerprint => is_fingerprint(&fingerprint)
            .then(|| Said::Another {
                fingerprint: fingerprint.into(),
                kind: row.kind,
                version: row.version,
                genome,
            }),
        // Older computers don't name the fingerprint. The kind and the version have to do then.
        _ => (row.kind == *wanted.kind && row.version == wanted.version)
            .then_some(Said::This(genome)),
    }
}

/// The bytes that hexadecimal digits stand for.
fn bytes(text: &str) -> Option<Genome> {
    let digit = |byte: u8| char::from(byte).to_digit(16).map(|digit| digit as u8);
    let (pairs, rest) = text.as_bytes().as_chunks::<2>();
    if pairs.is_empty() || !rest.is_empty() || pairs.len() > GENOME {
        return None;
    }
    let mut bytes = Vec::with_capacity(pairs.len());
    for [high, low] in pairs {
        bytes.push(digit(*high)? << 4 | digit(*low)?);
    }
    Some(bytes.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    const KIND: &str = "creature.classic";
    const FIRST: &str = "b4c04a5d931e65a48e022b8943678d55";
    const SECOND: &str = "7e979f241829d1e4bbf22b7fbdb419d4";

    fn asked(number: u32, fingerprint: &str, version: Option<i64>) -> Asked {
        Asked {
            fonso: format!("agent_{number:016x}").into(),
            picture: Arc::new(Picture {
                kind: KIND.into(),
                version,
                fingerprint: fingerprint.into(),
                computers: [].into(),
            }),
        }
    }

    fn all(byte: u8) -> Genome {
        vec![byte; 1_024].into()
    }

    /// The recorded replies, byte for byte, with their requests.
    fn recorded() -> Vec<(Value, String)> {
        #[derive(Deserialize)]
        struct Record {
            request: Value,
            reply: Box<RawValue>,
        }
        let records: Vec<Record> =
            serde_json::from_str(include_str!("../fixtures/avatar-read.json")).unwrap();
        (records.into_iter())
            .map(|record| (record.request, record.reply.get().to_owned()))
            .collect()
    }

    #[test]
    fn the_recorded_answers_are_read() {
        let recorded = recorded();
        let both = [asked(1, FIRST, Some(2)), asked(2, SECOND, None)];
        let (request, reply) = &recorded[0];
        assert_eq!(
            serde_json::from_str::<Value>(&call(&both).params).unwrap(),
            *request
        );
        let said = read(reply.as_bytes(), &both).unwrap();
        assert_eq!(said, [Said::This(all(0xaa)), Said::This(all(0xbb))]);

        // One that isn't known, one without a picture, one that has gone, and one that has another picture by now.
        let mixed = [
            asked(2, SECOND, None),
            asked(0xffff, FIRST, Some(2)),
            asked(3, FIRST, Some(2)),
            asked(4, "ffe5d0307758b4e1a32a10dc101e711e", Some(1)),
            asked(1, SECOND, None),
        ];
        let said = read(recorded[1].1.as_bytes(), &mixed).unwrap();
        let another = Said::Another {
            fingerprint: FIRST.into(),
            kind: KIND.into(),
            version: Some(2),
            genome: all(0xaa),
        };
        assert_eq!(
            said,
            [
                Said::This(all(0xbb)),
                Said::None,
                Said::None,
                Said::This(all(0xcc)),
                another
            ]
        );
    }

    #[test]
    fn a_refusal_is_no_answer() {
        for (_, reply) in &recorded()[2..] {
            assert_eq!(read(reply.as_bytes(), &[asked(1, FIRST, Some(2))]), None);
        }
        for body in ["", "null", "[]", "{}", r#"{"result":{}}"#, "\u{1}"] {
            assert_eq!(read(body.as_bytes(), &[]), None, "{body}");
        }
    }

    #[test]
    fn a_broken_row_costs_only_itself() {
        let good = format!(
            r#"{{"agentId":"agent_{:016x}","type":"{KIND}","genome":"0A0b"}}"#,
            2
        );
        let fields = [
            r#""genome":"0a0""#,
            r#""genome":"0g""#,
            r#""genome":"""#,
            r#""genome":"é0a""#,
            r#""genome":7"#,
            r#""other":"0a""#,
            r#""genome":"0a","type":"creature.wild""#,
            r#""genome":"0a","version":3"#,
            r#""genome":"0a","version":2.5"#,
            r#""genome":"0a","fingerprint":"../../cache""#,
        ];
        for field in fields {
            let kind = if field.contains("\"type\"") {
                String::new()
            } else {
                format!(r#","type":"{KIND}""#)
            };
            let bad = format!(r#"{{"agentId":"agent_{:016x}",{field}{kind}}}"#, 1);
            let body = format!(r#"{{"avatars":[{bad},{good}]}}"#);
            let both = [asked(1, FIRST, None), asked(2, SECOND, None)];
            assert_eq!(
                read(body.as_bytes(), &both),
                Some(vec![Said::Broken, Said::This(vec![0x0a, 0x0b].into())]),
                "{field}"
            );
        }
    }

    #[test]
    fn a_row_that_names_nobody_may_be_anybodys() {
        let both = [asked(1, FIRST, None)];
        for row in ["7", "{}", r#"{"agentId":null}"#] {
            let body = format!(r#"{{"avatars":[{row}]}}"#);
            assert_eq!(read(body.as_bytes(), &both), Some(vec![Said::Broken]));
        }
        assert_eq!(read(br#"{"avatars":[]}"#, &both), Some(vec![Said::None]));
    }

    #[test]
    fn a_genome_beyond_all_sizes_is_not_taken() {
        assert!(bytes(&"0a".repeat(GENOME)).is_some());
        assert_eq!(bytes(&"0a".repeat(GENOME + 1)), None);
    }
}
