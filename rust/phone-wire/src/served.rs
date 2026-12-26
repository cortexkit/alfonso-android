//! What time it was at a computer when it said something about approvals.

use serde::Deserialize;
use serde_json::value::RawValue;

use crate::answer::body;

/// The computer's time of day in Unix milliseconds at the moment of an answer or a notice about approvals, whichever it is: of
/// `consent.list_pending`, `consent.get` and `consent.answer`, or a notice of `consent.watch_pending`. `None` if it doesn't say it.
///
/// Every card in it carries the moment as `servedAtMs`. When they differ, the latest is the nearest to the answer's own.
pub fn read_served_time(bytes: &[u8]) -> Option<i64> {
    #[derive(Deserialize)]
    struct Card {
        #[serde(rename = "servedAtMs")]
        served: Option<i64>,
    }
    #[derive(Deserialize)]
    struct Wire<'a> {
        #[serde(borrow, rename = "servedAtMs")]
        served: Option<&'a RawValue>,
        #[serde(borrow)]
        records: Option<Vec<&'a RawValue>>,
        #[serde(borrow)]
        elicitation: Option<&'a RawValue>,
        #[serde(borrow)]
        card: Option<&'a RawValue>,
    }
    let wire: Wire<'_> = serde_json::from_str(body(bytes).ok()?.get()).ok()?;
    let own = (wire.served).and_then(|served| serde_json::from_str(served.get()).ok());
    // One card that can't be read says nothing about the others.
    let cards = (wire.records.into_iter().flatten())
        .chain(wire.elicitation)
        .chain(wire.card);
    let served = cards.filter_map(|card| serde_json::from_str::<Card>(card.get()).ok()?.served);
    served.chain(own).max()
}
