//! Readings and looks: calls that change nothing.

use std::sync::Arc;
use std::time::Duration;

use cortexkit_fed_client::{OriginCallError, OriginSession, Terminal};
use fed_core::frame::CallSurface;
use futures_util::StreamExt as _;
use futures_util::stream::FuturesUnordered;
use phone_core::{Call, LookNumber, Millis, ReadingId, Report, Said};
use tokio::time::{Instant, timeout_at};
use tokio_util::sync::CancellationToken;

use crate::computer::{Computer, Session, Shared, body_of, deadline, lock, since};
use crate::meanings::{self, NoAnswer};
use crate::places::Who;
use crate::record::Line;

/// The only place where a call that changes nothing is handed to the library.
///
/// The library measures the time from here on, without the time in which a long answer arrives. So there is no other clock around
/// a call.
pub(crate) async fn call(
    shared: &Shared,
    wire: &OriginSession,
    call: &Call,
    time: u64,
    #[cfg(feature = "traffic")] measured: Option<(crate::ComputerNumber, crate::TrafficTicket)>,
) -> Result<Terminal, OriginCallError> {
    let body = body_of(call);
    #[cfg(feature = "traffic")]
    let measuring = shared
        .traffic
        .as_ref()
        .zip(measured)
        .map(|(observe, measured)| {
            crate::traffic::Question::begins(observe, measured, call, body.len())
        });
    let result = (shared.library)
        .call_unary(wire, call.service, CallSurface::Management, body, time)
        .await;
    #[cfg(feature = "traffic")]
    if let Some(mut measuring) = measuring {
        measuring.answered(&result);
    }
    result
}

/// Makes all calls of a reading and reports once: all answers, or the first end without one, or nothing at all when the
/// session ends or the reading is given up.
pub(crate) fn begin(
    shared: &Arc<Shared>,
    computer: &Arc<Computer>,
    session: Arc<Session>,
    reading: ReadingId,
    calls: Vec<Call>,
    patience: Millis,
) {
    let given_up = CancellationToken::new();
    lock(&session.readings).insert(reading, given_up.clone());
    let (shared, computer) = (shared.clone(), computer.clone());
    let tasks = shared.tasks.clone();
    tasks.spawn(async move {
        let begun = Instant::now();
        let operation = calls.first().map_or("", |call| call.operation);
        let answers = read(
            &shared,
            &computer,
            &session,
            &calls,
            deadline(patience),
            #[cfg(feature = "traffic")]
            reading,
        );
        let result = tokio::select! {
            biased;
            () = session.over() => return,
            () = given_up.cancelled() => return,
            result = answers => result,
        };
        // Before the report, because the next page comes with the same number.
        lock(&session.readings).remove(&reading);
        // When the session has died, only that is reported. A failure of each reading before it would look as if nothing
        // had been open at the end.
        let is_session_over = matches!(result, Err(NoAnswer::SessionOver))
            || matches!(result, Err(NoAnswer::Failed | NoAnswer::TooSlow)) && session.is_closed();
        shared.note(Line::Called {
            computer: computer.number,
            operation,
            end: match &result {
                Ok(_) => "Answered".to_owned(),
                Err(_) if is_session_over => "SessionOver".to_owned(),
                // Without the code: nothing says yet that it's no private text.
                Err(NoAnswer::Refused(refusal, _)) => format!("Refused({refusal:?})"),
                Err(end) => format!("{end:?}"),
            },
            took: since(begun),
        });
        if is_session_over {
            return session.lose();
        }
        shared.outlet.tell(match result {
            Ok(answers) => Report::Answered(reading, answers),
            Err(NoAnswer::Refused(refusal, code)) => Report::Refused(reading, refusal, code),
            Err(NoAnswer::TooSlow) => Report::TooSlow(reading),
            Err(NoAnswer::Failed | NoAnswer::SessionOver) => Report::Failed(reading),
        });
    });
}

/// All answers in the order of the calls. With the first call that brings none, the others are given up, and the library
/// tells the computer so.
async fn read(
    shared: &Shared,
    computer: &Computer,
    session: &Session,
    calls: &[Call],
    time: u64,
    #[cfg(feature = "traffic")] reading: ReadingId,
) -> Result<Vec<Vec<u8>>, NoAnswer> {
    let mut open: FuturesUnordered<_> = (calls.iter().enumerate())
        .map(|(index, its)| async move {
            let _place = computer.places.take(Who::Reading).await;
            let result = call(
                shared,
                &session.wire,
                its,
                time,
                #[cfg(feature = "traffic")]
                Some((computer.number, crate::TrafficTicket::Read(reading, index))),
            )
            .await;
            (index, meanings::answer(result))
        })
        .collect();
    let mut answers = vec![Vec::new(); calls.len()];
    while let Some((index, answer)) = open.next().await {
        answers[index] = answer?;
    }
    Ok(answers)
}

/// Makes a look or a fetch and reports once, unless it's given up. Without a session, or when that ends, there's no answer. `who`
/// says how it waits for its place.
pub(crate) fn look(
    shared: &Arc<Shared>,
    computer: Arc<Computer>,
    look: LookNumber,
    call: Call,
    time: Millis,
    who: Who,
) {
    let given_up = CancellationToken::new();
    lock(&shared.looks).insert(look, given_up.clone());
    let shared = shared.clone();
    let tasks = shared.tasks.clone();
    tasks.spawn(async move {
        let begun = Instant::now();
        let answer = tokio::select! {
            biased;
            () = given_up.cancelled() => return,
            answer = look_for(&shared, &computer, &call, deadline(time), who, #[cfg(feature = "traffic")] look) => answer,
        };
        lock(&shared.looks).remove(&look);
        shared.note(Line::Called {
            computer: computer.number,
            operation: call.operation,
            end: match &answer {
                Some(Said::Body(_)) => "Answered",
                Some(Said::Refused { .. }) => "Refused",
                None => "NoAnswer",
            }
            .to_owned(),
            took: since(begun),
        });
        shared.outlet.tell(Report::Looked(look, answer));
    });
}

async fn look_for(
    shared: &Shared,
    computer: &Computer,
    its: &Call,
    time: u64,
    who: Who,
    #[cfg(feature = "traffic")] look: LookNumber,
) -> Option<Said> {
    let session = computer.session()?;
    let until = Instant::now() + Duration::from_millis(time);
    let result = async {
        // The wait for a place counts, too: afterwards nobody needs the answer.
        let _place = timeout_at(until, computer.places.take(who)).await.ok()?;
        let left = until.saturating_duration_since(Instant::now());
        let left = deadline(left.as_millis().try_into().unwrap_or(Millis::MAX));
        Some(
            call(
                shared,
                &session.wire,
                its,
                left,
                #[cfg(feature = "traffic")]
                Some((computer.number, crate::TrafficTicket::Look(look.0))),
            )
            .await,
        )
    };
    let result = tokio::select! {
        biased;
        () = session.over() => return None,
        result = result => result?,
    };
    if let Err(OriginCallError::SessionClosed) = result {
        session.lose();
    }
    meanings::look(result)
}
