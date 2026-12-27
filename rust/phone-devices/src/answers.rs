//! What the account's service answers to a question about the deletion of the account.
//!
//! The client library has the same calls, but only to the one real address, so nobody could try them against another service. The
//! types are the library's own.

use cortexkit_fed_client::account_deletion::{
    AppleRevocation, DeletionError, DeletionReadReply, DeletionRequestReply, DeletionRequestStatus,
    DeletionState, DeletionView,
};
use cortexkit_fed_client::renewal::TerminalReason;
use serde_json::Value;

/// The answer to `GET /v1/device/deletion`: the deletion that waits, or the last one that was cancelled in the last seven days.
pub fn deletion_read(status: u16, body: &[u8]) -> Result<Option<DeletionView>, DeletionError> {
    let answer = read(status, None, body)?;
    // A missing member isn't the same as "there's none".
    let its = answer.get("deletion").ok_or(DeletionError::InvalidReply)?;
    if its.is_null() {
        return Ok(None);
    }
    let view = view(its)?;
    match view.state {
        DeletionState::Pending | DeletionState::Cancelled => Ok(Some(view)),
        // Once it has begun, the phone's pass isn't taken any more.
        _ => Err(DeletionError::InvalidReply),
    }
}

/// The answer to `POST /v1/device/deletion/cancel`: the deletion as it's now.
pub fn deletion_cancelled(status: u16, body: &[u8]) -> Result<DeletionView, DeletionError> {
    let answer = read(status, None, body)?;
    let view = view(&answer["deletion"])?;
    match view.state {
        DeletionState::Cancelled => Ok(view),
        _ => Err(DeletionError::InvalidReply),
    }
}

/// The answer to `POST /v1/account/deletion`, the wish itself. `retry_after` is the header of that name.
pub fn deletion_asked(
    status: u16,
    retry_after: Option<&str>,
    body: &[u8],
) -> Result<DeletionRequestReply, DeletionError> {
    let answer = read(status, retry_after, body).map_err(|error| match error {
        // The way isn't open, or not to this account yet.
        DeletionError::Refused { status: 404 } => DeletionError::Unavailable,
        error => error,
    })?;
    let deletion = view(&answer["deletion"])?;
    let apple_revocation = apple(&answer)?;
    let status = match (answer["status"].as_str(), deletion.state) {
        (Some("pending"), DeletionState::Pending) => DeletionRequestStatus::Pending,
        (Some("erasing"), DeletionState::Erasing) => DeletionRequestStatus::Erasing,
        _ => return Err(DeletionError::InvalidReply),
    };
    Ok(DeletionRequestReply {
        status,
        deletion,
        apple_revocation,
    })
}

/// The answer to `GET /v1/account/deletion`, with the token of a sign-in. It says how it stands with Apple's sign-in, too, which the
/// phone's own pass isn't told.
pub fn deletion_looked_at(status: u16, body: &[u8]) -> Result<DeletionReadReply, DeletionError> {
    let answer = read(status, None, body)?;
    let deletion = match answer.get("deletion").ok_or(DeletionError::InvalidReply)? {
        Value::Null => None,
        its => Some(view(its)?),
    };
    Ok(DeletionReadReply {
        deletion,
        apple_revocation: apple(&answer)?,
    })
}

fn apple(answer: &Value) -> Result<AppleRevocation, DeletionError> {
    serde_json::from_value(answer["apple_revocation"].clone())
        .map_err(|_| DeletionError::InvalidReply)
}

fn view(value: &Value) -> Result<DeletionView, DeletionError> {
    let view: DeletionView =
        serde_json::from_value(value.clone()).map_err(|_| DeletionError::InvalidReply)?;
    view.validate().map_err(|_| DeletionError::InvalidReply)?;
    Ok(view)
}

/// The JSON of a good answer, or what a refusal means. `retry_after` is the header of that name.
fn read(status: u16, retry_after: Option<&str>, body: &[u8]) -> Result<Value, DeletionError> {
    let answer = fed_core::strict_json::parse(body);
    if status == 200 {
        return answer.map_err(|_| DeletionError::InvalidReply);
    }
    if status == 426 {
        return Err(DeletionError::AppTooOld);
    }
    let answer = answer.unwrap_or(Value::Null);
    let retry_after = || retry_after.and_then(|its| its.trim().parse().ok());
    Err(match (status, answer["error"].as_str()) {
        (403, Some("account_deleted")) => DeletionError::Terminal(TerminalReason::AccountDeleted),
        (404, Some("deletion_not_found")) => DeletionError::DeletionNotFound,
        (403, Some("step_up_required")) => DeletionError::StepUpRequired,
        (409, Some("deletion_not_pending")) => DeletionError::DeletionNotPending,
        // Which organizations they are, no page says. So a list that can't be read takes nothing away from it.
        (409, Some("org_admin_required")) => DeletionError::OrgAdminRequired {
            orgs: serde_json::from_value(answer["orgs"].clone()).unwrap_or_default(),
        },
        // A wait that can't be read changes nothing about what was said. It's only not known then.
        (503, Some("approval_unavailable")) => DeletionError::ApprovalUnavailable {
            retry_after_s: answer["retry_after_s"].as_u64().unwrap_or_default(),
        },
        (429, _) => DeletionError::RateLimited {
            retry_after_s: retry_after().unwrap_or_default(),
        },
        _ => DeletionError::Refused { status },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_conflict_for_a_cancelled_apple_step_is_not_a_generic_refusal() {
        assert_eq!(
            deletion_asked(409, None, br#"{"error":"deletion_not_pending"}"#),
            Err(DeletionError::DeletionNotPending)
        );
        assert_eq!(
            deletion_asked(409, None, br#"{"error":"unknown_conflict"}"#),
            Err(DeletionError::Refused { status: 409 })
        );
    }
}
