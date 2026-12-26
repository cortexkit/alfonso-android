//! What may be forgotten. **A mistake in here can make a change run twice, months later.**

use std::collections::HashMap;
use std::time::{Duration, UNIX_EPOCH};

use fed_core::remote_pair::RECEIPT_LIFETIME_S;
use phone_merge::Millis;
use rusqlite::{Connection, Transaction};

use super::{LibraryStore, approvals, pairing};
use crate::error::Error;
use crate::runs;
use crate::sent::lock;

/// How long an answer and its line are kept after the end of a change. The rule comes from the library's `ClientStore`:
/// for so long a caller may still ask for the answer.
const HOUR: Duration = Duration::from_secs(60 * 60);
/// How long the highest line of an epoch stays when the computer has a newer epoch. The rule comes from `ClientStore`, too.
const OLD_EPOCHS_ARE_KEPT: Duration = Duration::from_secs(30 * 24 * 60 * 60);
/// From then on the library doesn't ask about a pairing any more whose result it hasn't heard.
const RECEIPTS_ARE_KEPT: Duration = Duration::from_secs(RECEIPT_LIFETIME_S);

/// One line of the send log, as far as it matters here.
struct Line {
    number: i64,
    computer: String,
    epoch: String,
    /// `None` while the change is open.
    settled_at: Option<Millis>,
    /// Its answer was recorded. The ends without an answer don't count when a computer is asked whether it has lost its
    /// records.
    recorded: bool,
    has_body: bool,
}

/// The numbers of the lines to change.
#[derive(Debug, Default, PartialEq)]
struct Goes {
    /// They say that they were settled in the future. The clock was wrong then or is now, so they count from now on.
    from_now: Vec<i64>,
    /// The line stays, its body goes.
    bodies: Vec<i64>,
    lines: Vec<i64>,
}

impl LibraryStore {
    /// Throws away what nobody will ask for any more: old answers, old lines of the send log, receipts of pairings that
    /// are older than the library asks for them, a begun sign-in that is worth nothing any more, and notices of the account
    /// that came more than 30 days ago. Call it at the start and when the app has left the front. When there's nothing to throw away, it writes nothing.
    ///
    /// The time of day can jump ahead by years, when a phone has started with a wrong one and then finds a network. So a
    /// change that was settled in this process also stays until an hour has passed on a clock that doesn't jump. Somebody
    /// may still wait for its end, and the library takes a line that is missing for a change that never went out. After a
    /// new start nobody waits any more, except for a run of a command whose end the person hasn't seen: its lines stay as long as
    /// [the run is kept](crate::Sent::kept_runs).
    pub fn tidy(&self) -> Result<(), Error> {
        let now = self.now();
        self.sent.write(|transaction| {
            let lines = read_lines(transaction)?;
            let steady = (self.steady)();
            let is_fresh = {
                let mut settled = lock(&self.settled_here);
                settled.retain(|_, at| steady.saturating_duration_since(*at) < HOUR);
                settled.clone()
            };
            let needed = runs::needed_sends(transaction)?;
            let stays = |number| is_fresh.contains_key(&number) || needed.contains(&number);
            let goes = what_may_go(&lines, now, stays);
            let mut counts_from_now =
                transaction.prepare("UPDATE effects SET settled_at = ?2 WHERE number = ?1")?;
            for number in &goes.from_now {
                counts_from_now.execute([*number, now])?;
            }
            let mut without_body =
                transaction.prepare("UPDATE effects SET body = NULL WHERE number = ?1")?;
            for number in &goes.bodies {
                without_body.execute([number])?;
            }
            let mut delete = transaction.prepare("DELETE FROM effects WHERE number = ?1")?;
            for number in &goes.lines {
                delete.execute([number])?;
            }
            transaction.execute("DELETE FROM sign_in_begun WHERE good_until <= ?1", [now])?;
            approvals::forget_old_notices(transaction, now)?;
            forget_receipts(transaction, now)
        })
    }
}

fn read_lines(connection: &Connection) -> Result<Vec<Line>, Error> {
    let mut statement = connection.prepare(
        "SELECT number, fingerprint, epoch, settled_at, state, body IS NOT NULL FROM effects
         ORDER BY fingerprint, number",
    )?;
    let lines = statement.query_map([], |row| {
        Ok(Line {
            number: row.get(0)?,
            computer: row.get(1)?,
            epoch: row.get(2)?,
            settled_at: row.get(3)?,
            recorded: row.get::<_, String>(4)? == "recorded",
            has_body: row.get(5)?,
        })
    })?;
    Ok(lines.collect::<Result<_, _>>()?)
}

/// Decides what goes. The lines come in the order of their computers and numbers.
///
/// Three questions of the library must get the same answers afterwards as before: which changes are open, which one is the
/// highest that a computer has answered in an epoch, and up to which one everything is settled. Whatever `stays` names, somebody
/// may still ask for.
fn what_may_go(lines: &[Line], now: Millis, stays: impl Fn(i64) -> bool) -> Goes {
    let mut goes = Goes::default();
    for lines in lines.chunk_by(|one, next| one.computer == next.computer) {
        let first_open = lines
            .iter()
            .position(|line| line.settled_at.is_none())
            .unwrap_or(lines.len());
        // The answer to `settled_watermark`: the phone tells it to the computer, which then forgets its own records up to
        // that change. So this line has to stay. It isn't the highest settled one of all: with an open change in between,
        // that would be too high, and the computer would forget the open one.
        let last_before_open = first_open.checked_sub(1).map(|last| lines[last].number);
        // The highest line is never deleted, so this answer doesn't change either.
        let newest_epoch = lines.last().map(|line| &line.epoch);
        let mut answered: HashMap<&str, (i64, i64)> = HashMap::new();
        for line in lines.iter().filter(|line| line.recorded) {
            let (_, highest) = answered
                .entry(&line.epoch)
                .or_insert((line.number, line.number));
            *highest = line.number;
        }
        for (at, line) in lines.iter().enumerate() {
            let Some(settled_at) = line.settled_at else {
                continue;
            };
            if settled_at > now {
                goes.from_now.push(line.number);
                continue;
            }
            let age = Duration::from_millis(now.abs_diff(settled_at));
            if at > first_open || age < HOUR || stays(line.number) {
                continue;
            }
            let guards_its_epoch =
                answered
                    .get(line.epoch.as_str())
                    .is_some_and(|&(lowest, highest)| {
                        // The highest answered change of an old epoch goes only when it's the last one left of that epoch.
                        // Otherwise the next lower one would be taken for the highest.
                        let may_go = newest_epoch != Some(&line.epoch)
                            && age >= OLD_EPOCHS_ARE_KEPT
                            && lowest == highest;
                        highest == line.number && !may_go
                    });
            if !guards_its_epoch && last_before_open != Some(line.number) {
                goes.lines.push(line.number);
            } else if line.has_body {
                goes.bodies.push(line.number);
            }
        }
    }
    goes
}

/// Deletes receipts that the library doesn't ask for any more. A receipt that stays would keep its computer out of a
/// pairing with several computers forever, because the library takes any receipt there for a finished pairing.
fn forget_receipts(transaction: &Transaction, now: Millis) -> Result<(), Error> {
    let now = UNIX_EPOCH + Duration::from_millis(now.max(0).cast_unsigned());
    for receipt in pairing::receipts(transaction)? {
        // A receipt from the future has no age.
        let age = now.duration_since(receipt.matched_at);
        if age.is_ok_and(|age| age >= RECEIPTS_ARE_KEPT) {
            pairing::delete_record(transaction, receipt.start.target)?;
        }
    }
    Ok(())
}
