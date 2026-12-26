//! Whether the phone has left its account while something was still being written.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Pictures are drawn and documents are copied on threads of their own, and one of them can finish just after the storage has deleted everything
/// of the account. All of a core have the same one of these: the storage says it **before** it deletes, and whoever writes asks **after** the file
/// is there and takes it back then. So either the storage finds the file, or its writer knows.
#[derive(Clone, Debug, Default)]
pub(crate) struct Left(Arc<AtomicBool>);

impl Left {
    /// For good. The next account has another core.
    pub fn now(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    pub fn is_so(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}
