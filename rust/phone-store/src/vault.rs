//! A yes that has to go to a vault before it goes to its card, from before its first byte leaves until the vault has said
//! what became of it.

use std::fmt;

use phone_merge::ComputerKey;
use rusqlite::{Transaction, params};
use zeroize::Zeroizing;

use crate::error::Error;
use crate::seal::Place;
use crate::sent::Sent;

/// Names the card that was answered. There's at most one line for each.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct VaultCard {
    /// The computer that shows the card.
    pub computer: ComputerKey,
    /// The card's id there.
    pub id: String,
    /// Which filing of the card was answered.
    pub round: u64,
}

/// What is kept of a yes.
#[derive(Clone, PartialEq, Eq)]
pub struct VaultAnswer {
    /// The card.
    pub card: VaultCard,
    /// The computer whose vault it goes to.
    pub vault: ComputerKey,
    /// The envelope, its signature and what else has to go out unchanged, in the caller's own form. `None` when the seal is
    /// broken: then these bytes are lost, and nobody can say what became of them.
    pub content: Option<Zeroizing<Vec<u8>>>,
}

/// Without the content.
impl fmt::Debug for VaultAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let state = match self.content {
            Some(_) => "",
            None => ", the seal is broken",
        };
        write!(f, "VaultAnswer({:?}{state})", self.card)
    }
}

impl Sent {
    /// Keeps a yes, sealed. **Not one byte of it may leave before this has returned `true`.** The key must be
    /// [open](crate::KeyState::Open).
    ///
    /// `false` means that there's a line for this card already, and that nothing was written. **What was once signed is never
    /// replaced here:** those bytes may be on their way, and other ones beside them could count twice.
    pub fn keep_vault_answer(
        &self,
        card: &VaultCard,
        vault: &ComputerKey,
        content: &[u8],
    ) -> Result<bool, Error> {
        let sealed = self.with_key(|key| key.seal(&place(&row(card)), content))?;
        self.write(|transaction| {
            let new = transaction.execute(
                "INSERT INTO vault_answers (computer, card, round, vault, content)
                 VALUES (?1, ?2, ?3, ?4, ?5) ON CONFLICT DO NOTHING",
                params![
                    card.computer.as_str(),
                    card.id,
                    signed(card.round),
                    vault.as_str(),
                    sealed
                ],
            )?;
            Ok(new == 1)
        })
    }

    /// Everything that is kept, the oldest first. To be asked at each start, once the key is [open](crate::KeyState::Open).
    pub fn vault_answers(&self) -> Result<Vec<VaultAnswer>, Error> {
        self.with_key(|key| {
            let lines = self.file.read(|connection| {
                let mut statement = connection.prepare(
                    "SELECT computer, card, round, vault, content FROM vault_answers ORDER BY rowid",
                )?;
                let lines = statement.query_map([], |line| {
                    let card = VaultCard {
                        computer: line.get::<_, String>(0)?.into(),
                        id: line.get(1)?,
                        round: line.get::<_, i64>(2)?.cast_unsigned(),
                    };
                    Ok((card, line.get::<_, String>(3)?, line.get::<_, Vec<u8>>(4)?))
                })?;
                Ok(lines.collect::<Result<Vec<_>, _>>()?)
            })?;
            let open = |(card, vault, sealed): (VaultCard, String, Vec<u8>)| VaultAnswer {
                content: key.open(&place(&row(&card)), &sealed).ok(),
                vault: vault.into(),
                card,
            };
            Ok(lines.into_iter().map(open).collect())
        })
    }

    /// Deletes the line of a card. It's gone when this returns, together with everything that waited for a write, such as
    /// what the card's computer is [owed](Self::owe) now. So there's never a moment with neither of the two on the storage.
    /// It needs no key.
    pub fn delete_vault_answer(&self, card: &VaultCard) -> Result<(), Error> {
        self.write(|transaction| {
            transaction.execute(
                "DELETE FROM vault_answers WHERE computer = ?1 AND card = ?2 AND round = ?3",
                params![card.computer.as_str(), card.id, signed(card.round)],
            )?;
            Ok(())
        })
    }
}

/// Deletes the lines of these computers, whether the card or the vault is theirs. Nothing can go to a vault that isn't paired
/// any more, and nobody waits for the answer to a card whose computer is gone.
pub(crate) fn forget(transaction: &Transaction, computers: &[ComputerKey]) -> Result<(), Error> {
    for computer in computers {
        transaction.execute(
            "DELETE FROM vault_answers WHERE computer = ?1 OR vault = ?1",
            [computer.as_str()],
        )?;
    }
    Ok(())
}

/// SQLite's numbers have a sign. The same bits come back, whatever the number is.
fn signed(round: u64) -> i64 {
    round.cast_signed()
}

/// The round stands before the id, because only the id can have a blank in it.
fn row(card: &VaultCard) -> String {
    format!("{} {} {}", card.computer.as_str(), card.round, card.id)
}

fn place(row: &str) -> Place<'_> {
    Place {
        table: "vault_answers",
        column: "content",
        row,
    }
}
