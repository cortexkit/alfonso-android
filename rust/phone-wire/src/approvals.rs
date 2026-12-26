//! `consent.list_pending`: the approvals that wait for the person.

use serde::Deserialize;
use serde_json::value::RawValue;

use crate::answer::{
    Conditional, Fields, Json, Listed, Unexpected, Unreadable, body, filled, object,
};

/// The highest round there can be. The round is part of what an answer signs, and every reader of it has to be able to
/// hold the number exactly, also one that keeps numbers as 64-bit floats.
const MAX_ROUND: u64 = (1 << 53) - 1;

open_words! {
    /// How an approval stands.
    ApprovalState {
        /// It waits for the person.
        Pending => "pending",
        /// The person has answered it.
        Answered => "answered",
        /// Its time ran out.
        Expired => "expired",
        /// Whoever asked has taken it back.
        Withdrawn => "withdrawn",
    }
}

/// One approval, with what a list shows of it.
///
/// This is not enough to approve anything. What the person agrees to, and for some approvals the signed text, is in
/// [`raw`](Self::raw), and has to be read and checked from there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApprovalRow {
    /// The approval's id.
    pub id: String,
    /// Which filing of the approval this is. It is 0 at first and goes up when the same approval is asked for again.
    pub round: u64,
    /// The Fonso it is for: the one a worker works for, or else the one that asked. `None` for an approval of
    /// something that isn't a Fonso, such as an automation or a quick chat.
    pub agent_id: Option<String>,
    /// A worker of [`agent_id`](Self::agent_id) asked, and not the Fonso itself.
    pub by_worker: bool,
    /// How it stands.
    pub state: ApprovalState,
    /// Until when the one who asked holds its call open, in Unix milliseconds. It can renew this time, so it changes
    /// between two readings of the same approval. It isn't the time the approval ends.
    pub block_until_ms: Option<i64>,
    /// When it was asked for, in Unix milliseconds.
    pub created_at_ms: Option<i64>,
    /// When it ends by itself, in Unix milliseconds. `None` if it stays until it is answered.
    pub expires_at_ms: Option<i64>,
    /// The approval carries a signed text, and everything the person is shown has to come from that text.
    pub signed: bool,
    /// Its title, if it has one. Always `None` for a [`signed`](Self::signed) approval, whose title stands outside of
    /// what is signed: anybody between the service and this phone could have changed it.
    pub title: Option<String>,
    /// Whether it warns of real damage. `None` if the computer didn't say. Always `None` for a signed approval, for the
    /// same reason as the title.
    pub material_damage: Option<bool>,
    /// What the draft is called that comes with it, for example the text of a mail that would be sent. Always `None`
    /// for a signed approval, for the same reason as the title. The draft itself is only in [`raw`](Self::raw), because
    /// it's private and a list has no use for it, or not even there, when the computer has to be asked for it.
    pub draft_label: Option<String>,
    /// The whole row, byte for byte as it came.
    pub raw: Json,
}

/// One page of the approvals that wait.
#[derive(Clone, Debug, PartialEq)]
pub struct ApprovalPage {
    /// The approvals of this page.
    pub approvals: Listed<ApprovalRow>,
    /// Names this answer: `consent.list_pending` called with it says whether anything has changed since.
    pub revision: Option<String>,
    /// Asks for the next page, sent back as it is. `None` on the last page. Until then the list isn't complete, so an
    /// approval that isn't in it may still wait.
    pub continuation: Option<Json>,
}

/// Reads an answer of `consent.list_pending`.
pub fn read_approvals(bytes: &[u8]) -> Result<Conditional<ApprovalPage>, Unexpected> {
    #[derive(Deserialize)]
    struct Wire<'a> {
        #[serde(borrow)]
        records: Option<Vec<&'a RawValue>>,
        revision: Option<String>,
        #[serde(default)]
        unchanged: bool,
        #[serde(borrow)]
        continuation: Option<&'a RawValue>,
    }
    let wire: Wire<'_> = object(body(bytes)?).map_err(Unexpected::new)?;
    match wire.records {
        Some(records) => Ok(Conditional::Full(ApprovalPage {
            approvals: Listed::read(records, read_approval),
            revision: wire.revision,
            continuation: wire.continuation.map(Json::copy),
        })),
        None if wire.unchanged => Ok(Conditional::Unchanged),
        None => Err(Unexpected::new("missing field `records`")),
    }
}

/// Reads one approval, in the shape that the list, `consent.get` and the notices of the watch share.
///
/// An approval that names one of the members read here twice is unreadable, since two readers could then see two
/// different approvals in it. Members that aren't read here are not checked for this.
pub fn read_approval(raw: &RawValue) -> Result<ApprovalRow, Unreadable> {
    row(raw).map_err(|reason| {
        let fields = Fields::of(raw);
        Unreadable {
            id: fields.text("elicitationId"),
            agent_id: fields
                .one("subject")
                .and_then(|subject| Fields::of(subject).first_text(&["headAgentId", "agentId"])),
            reason,
            raw: Json::copy(raw),
        }
    })
}

/// The Fonso that wrote an automation, on the approval that installs it.
///
/// Automations files these approvals itself, so their subject names no Fonso, and the row would stand among those of the program. The
/// author only places and names the row: it is no proof of who asked, and nothing about a yes may depend on it. It's missing where the
/// person or the computer wrote the automation, and from older computers.
fn author_of_flow(card: &RawValue) -> Option<String> {
    let card = Fields::of(card);
    (card.text("kind").as_deref() == Some("flow_install")).then_some(())?;
    let install = Fields::of(card.one("flowInstall")?);
    Fields::of(install.one("author")?).text("agent_id")
}

/// Whether an approval is answered with a signature, by its kind or by the part that would be signed.
///
/// One of the two marks is enough. A row with a damaged signed part must not pass for one that needs none. The crate
/// `phone-signed` reads the same kinds, and its page never shows such a title either.
fn is_signed(kind: Option<&str>, fields: &Fields<'_>) -> bool {
    match kind {
        Some("grant" | "config_plan" | "secret_use" | "vault_access") => true,
        // Most automations ask for nothing that has to be signed. Then the whole card is an ordinary one.
        Some("flow_install") => !fields.one("flowInstall").is_some_and(|install| {
            install.get().starts_with('{') && !Fields::of(install).has("secrets")
        }),
        _ => ["grant", "configPlan", "secretUse", "vaultAccess"]
            .iter()
            .any(|part| fields.has(part)),
    }
}

fn row(raw: &RawValue) -> Result<ApprovalRow, String> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Wire<'a> {
        #[serde(rename = "elicitationId")]
        id: String,
        /// Left out for the first filing. Null is no round.
        #[serde(default)]
        round: u64,
        #[serde(borrow)]
        subject: Option<&'a RawValue>,
        state: ApprovalState,
        block_until_ms: Option<i64>,
        created_at_ms: Option<i64>,
        expires_at_ms: Option<i64>,
        kind: Option<String>,
        title: Option<String>,
        material_damage: Option<bool>,
        #[serde(borrow)]
        preview: Option<&'a RawValue>,
        /// Instead of it, a card can only say that there's a text, which the computer opens for whoever reads the card.
        #[serde(borrow)]
        transient_preview: Option<&'a RawValue>,
    }
    #[derive(Default, Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Subject<'a> {
        agent_id: Option<String>,
        head_agent_id: Option<String>,
        #[serde(borrow)]
        via_worker: Option<&'a RawValue>,
    }
    let wire: Wire<'_> = object(raw)?;
    if wire.round > MAX_ROUND {
        return Err("round is too high".to_owned());
    }
    let subject: Subject<'_> = wire
        .subject
        .map(|subject| object(subject).map_err(|reason| format!("subject: {reason}")))
        .transpose()?
        .unwrap_or_default();
    // A quick chat sends both ids empty.
    let asker = subject.agent_id.and_then(filled);
    let head = subject.head_agent_id.and_then(filled);
    // The mark says it. Without it, two ids that differ say the same.
    let is_marked = subject.via_worker.is_some_and(|mark| mark.get() == "true");
    let signed = is_signed(wire.kind.as_deref(), &Fields::of(raw));
    Ok(ApprovalRow {
        id: filled(wire.id).ok_or("elicitationId is empty")?,
        round: wire.round,
        by_worker: is_marked || (asker.is_some() && head.is_some() && asker != head),
        agent_id: head.or(asker).or_else(|| author_of_flow(raw)),
        state: wire.state,
        block_until_ms: wire.block_until_ms,
        created_at_ms: wire.created_at_ms,
        expires_at_ms: wire.expires_at_ms,
        signed,
        title: wire.title.and_then(filled).filter(|_| !signed),
        material_damage: wire.material_damage.filter(|_| !signed),
        draft_label: (wire.preview.or(wire.transient_preview).filter(|_| !signed))
            .and_then(|preview| Fields::of(preview).text("label")),
        raw: Json::copy(raw),
    })
}
