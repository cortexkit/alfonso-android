//! The one question whose answer nobody may ever see: the secrets that a vault shares with this phone.
//!
//! It goes out only in the session that it was ordered for, because only of that one it's known that nobody can read it later. The answer goes
//! to the work loop as it came and in no other way. The record has a line that says how the question has ended, and never why in the
//! words of the computer.

use std::sync::Arc;

use phone_core::phone_devices::Private;
use phone_core::{Call, Millis, Report, Zeroizing};
use tokio::time::Instant;

use crate::computer::{Computer, Session, Shared, deadline, since};
use crate::meanings::{self, NoAnswer};
use crate::places::Who;
use crate::readings::call;
use crate::record::Line;

/// Asks, and reports once: the answer, or that there is none. When the session ends, nothing is reported, and an answer that has just
/// arrived is wiped.
pub(crate) fn begin(
    shared: &Arc<Shared>,
    computer: &Arc<Computer>,
    session: Arc<Session>,
    its: Call,
    patience: Millis,
) {
    let (shared, computer) = (shared.clone(), computer.clone());
    let tasks = shared.tasks.clone();
    tasks.spawn(async move {
        let begun = Instant::now();
        let asked = async {
            let _place = computer.places.take(Who::Reading).await;
            let answer = call(
                &shared,
                &session.wire,
                &its,
                deadline(patience),
                #[cfg(feature = "traffic")]
                None,
            )
            .await;
            meanings::answer(answer).map(Zeroizing::new)
        };
        let answer = tokio::select! {
            biased;
            () = session.over() => return,
            answer = asked => answer,
        };
        let is_session_over =
            matches!(answer, Err(NoAnswer::SessionOver)) || answer.is_err() && session.is_closed();
        shared.note(Line::Called {
            computer: computer.number,
            operation: its.operation,
            end: match &answer {
                Ok(_) => "Answered",
                Err(_) if is_session_over => "SessionOver",
                Err(NoAnswer::Refused(..)) => "Refused",
                Err(_) => "NoAnswer",
            }
            .to_owned(),
            took: since(begun),
        });
        if is_session_over {
            return session.lose();
        }
        let answer = answer.ok().map(Private);
        shared.outlet.tell(Report::Secrets(session.id, answer));
    });
}
