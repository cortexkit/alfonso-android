//! A store as if the phone had joined an account and paired, for tests of what stands above the store.

use super::LibraryStore;
use super::computers::Membership;
use crate::error::Error;

impl LibraryStore {
    /// Makes the phone one that belongs to an account, or to none, and is paired with exactly these computers in this order. The
    /// key must be open. A computer that was paired already keeps the number of its pairing, unless the order is another one. The
    /// numbers in `membership` aren't looked at.
    pub fn pretend(&self, membership: &Membership) -> Result<(), Error> {
        self.write_invented(membership)
    }
}

impl LibraryStore {
    /// The account's line on the storage is something else now, and no key opens it.
    pub fn break_the_account(&self) -> Result<(), Error> {
        self.sent.write(|transaction| {
            transaction.execute("UPDATE account SET content = zeroblob(80)", [])?;
            Ok(())
        })
    }
}
