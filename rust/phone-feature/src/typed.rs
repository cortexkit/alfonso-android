use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};

use zeroize::Zeroizing;

/// What the person has typed into a sealed field, as bytes.
///
/// Copies of an input share one buffer, which is overwritten on drop. Taking the bytes empties every copy.
#[derive(Clone)]
pub struct Typed(Arc<Mutex<Zeroizing<Vec<u8>>>>);

impl Typed {
    /// Takes the bytes over. A copy that the caller still has, the caller has to overwrite.
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(Arc::new(Mutex::new(Zeroizing::new(bytes))))
    }

    /// Moves out the bytes, still protected by a wipe on drop. A second take yields an empty buffer.
    pub fn take(&self) -> Zeroizing<Vec<u8>> {
        let mut bytes = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        std::mem::take(&mut *bytes)
    }
}

impl fmt::Debug for Typed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Typed(..)")
    }
}

impl PartialEq for Typed {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Typed {}

#[cfg(test)]
mod tests {
    use super::Typed;

    #[test]
    fn what_was_typed_lies_in_one_place_and_says_nothing() {
        let bytes = b"example value";
        let typed = Typed::new(bytes.to_vec());
        let copy = typed.clone();
        assert_eq!(format!("{copy:?}"), "Typed(..)");
        assert!(typed.take().as_slice() == bytes);
        assert!(copy.take().is_empty());
    }
}
