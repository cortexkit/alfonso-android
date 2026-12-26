//! The memory in which bytes for Kotlin are written.

use std::convert::Infallible;
use std::ops::{Deref, DerefMut};

use flatbuffers::Allocator;
use zeroize::Zeroizing;

/// Memory that is overwritten with zeros as soon as nobody needs it: at the end, and also each time when it grows. The one that
/// FlatBuffers uses by itself leaves the smaller block as it was then, and some of these bytes are a key or somebody's words.
pub struct Memory(Zeroizing<Vec<u8>>);

impl Memory {
    /// With room for so many bytes. It takes more by itself.
    pub fn with_room(bytes: usize) -> Self {
        Self(Zeroizing::new(vec![0; bytes]))
    }
}

impl Deref for Memory {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.0
    }
}

impl DerefMut for Memory {
    fn deref_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

// SAFETY: it doubles the memory and moves what was there to its end, as the trait asks for. The memory is always a whole `Vec`.
unsafe impl Allocator for Memory {
    type Error = Infallible;

    fn grow_downwards(&mut self) -> Result<(), Infallible> {
        let there = self.0.len();
        let mut larger = Zeroizing::new(vec![0; (2 * there).max(1)]);
        let from = larger.len() - there;
        larger[from..].copy_from_slice(&self.0);
        // The old one wipes itself here.
        self.0 = larger;
        Ok(())
    }

    fn len(&self) -> usize {
        self.0.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_grows_at_its_beginning() {
        let mut memory = Memory::with_room(0);
        memory.grow_downwards().unwrap();
        memory[0] = 7;
        for room in [2, 4, 8] {
            memory.grow_downwards().unwrap();
            assert_eq!(memory.len(), room);
            assert_eq!(memory[room - 1], 7);
            assert!(memory[..room - 1].iter().all(|byte| *byte == 0));
        }
    }
}
