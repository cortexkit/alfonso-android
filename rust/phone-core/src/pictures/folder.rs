//! The folder with the finished pictures, and how a file in it looks.
//!
//! It's in Android's cache folder. Android may empty that at any moment, and nothing is lost by it but time: every picture
//! can be drawn again.
//!
//! # A file
//!
//! | Bytes | |
//! |---|---|
//! | 0 to 3 | the mark `FACE` |
//! | 4 to 7 | the length of an edge in pixels, as a number of four bytes, the lowest first |
//! | from 8 on | four bytes for each pixel, from the top left to the bottom right: red, green, blue, alpha. The colors are multiplied with alpha |
//!
//! A file is whole or not there, because it's written under another name and then renamed. After an empty battery it can
//! be shorter all the same. That's why its length counts, too.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use phone_pictures::FoundFile;

use crate::left::Left;
use crate::storing::bytes_in;

const MARK: &[u8; 4] = b"FACE";
const HEAD: usize = 8;

/// Where the files are, below the folder that the app has named.
#[derive(Clone, Debug)]
pub(crate) struct Folder {
    path: PathBuf,
    left: Left,
}

impl Folder {
    pub fn below(cache_folder: &Path, left: Left) -> Self {
        Self {
            path: cache_folder.join("pictures"),
            left,
        }
    }

    /// Everything that is there, by name, length and time. No file is opened. A folder that can't be read counts as empty:
    /// then everything is drawn anew.
    pub fn list(&self) -> Vec<FoundFile> {
        let Ok(entries) = fs::read_dir(&self.path) else {
            return Vec::new();
        };
        let found = entries.flatten().filter_map(|entry| {
            let about = entry.metadata().ok()?;
            let written = about.modified().ok()?;
            let written = written.duration_since(UNIX_EPOCH).unwrap_or_default();
            Some(FoundFile {
                name: entry.file_name().to_str()?.into(),
                written: written.as_millis().try_into().unwrap_or(i64::MAX),
                bytes: about.len(),
            })
        });
        found.collect()
    }

    /// How much room all of it takes.
    pub fn bytes(&self) -> u64 {
        bytes_in(&self.path)
    }

    /// Writes a picture. Afterwards it's there as a whole, or nothing is. Nothing is, too, when the phone has left its account meanwhile.
    ///
    /// It doesn't wait until the storage has it for good. That would cost a cheap phone up to 50 ms for each picture, and a
    /// file that an empty battery has cut off is found by its length.
    pub fn write(&self, name: &str, pixels: u32, colors: &[u8], at: i64) -> io::Result<()> {
        let mut bytes = Vec::with_capacity(HEAD + colors.len());
        bytes.extend_from_slice(MARK);
        bytes.extend_from_slice(&pixels.to_le_bytes());
        bytes.extend_from_slice(colors);
        let new = self.path.join(format!("{name}.new"));
        let write = || {
            use std::io::Write;
            let mut file = fs::File::create(&new)?;
            file.write_all(&bytes)?;
            // The cache reads this timestamp on reopening. Do not mix the phone's date into its age.
            let when = UNIX_EPOCH + std::time::Duration::from_millis(at.max(0).unsigned_abs());
            file.set_modified(when)?;
            fs::rename(&new, self.path.join(name))
        };
        let mut done = write();
        if matches!(&done, Err(error) if error.kind() == ErrorKind::NotFound) {
            // It's the first picture, or Android has deleted the folder along with everything in it.
            done = fs::create_dir_all(&self.path).and_then(|()| write());
        }
        if done.is_err() {
            // On a full phone, half a picture would only take room from others.
            let _ = fs::remove_file(&new);
        }
        if self.left.is_so() {
            self.delete(&[name]);
            return Err(ErrorKind::Interrupted.into());
        }
        done
    }

    /// Deletes these files. One that can't be deleted is found again at the next start.
    pub fn delete(&self, names: &[impl AsRef<str>]) {
        for name in names {
            let _ = fs::remove_file(self.path.join(name.as_ref()));
        }
    }

    /// Deletes everything, because the phone has left its account. What can't be deleted goes at the next start.
    pub fn clear(&self) {
        let _ = fs::remove_dir_all(&self.path);
    }

    /// Whether a whole picture is there under this name. It's read to the end, because a storage that is about to break can
    /// know a file and not give it back.
    pub fn is_whole(&self, name: &str) -> bool {
        fs::read(self.path.join(name)).is_ok_and(|bytes| pixels(&bytes).is_some())
    }
}

/// The length of an edge, if this is a whole picture.
fn pixels(bytes: &[u8]) -> Option<u32> {
    let head: &[u8; HEAD] = bytes.first_chunk()?;
    let edge: [u8; 4] = head[4..].try_into().ok()?;
    let edge = u32::from_le_bytes(edge);
    let count = u64::from(edge).checked_mul(u64::from(edge))?;
    let is_whole = head.starts_with(MARK)
        && edge > 0
        && count.checked_mul(4) == u64::try_from(bytes.len() - HEAD).ok();
    is_whole.then_some(edge)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of its own below the target folder, deleted at the end.
    struct Place(PathBuf, Folder);

    impl Place {
        fn new(test: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("phone-core-{test}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("a folder for the test");
            let folder = Folder::below(&path, Left::default());
            Self(path, folder)
        }

        fn names(&self) -> Vec<String> {
            self.1.list().into_iter().map(|file| file.name).collect()
        }
    }

    impl Drop for Place {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_picture_comes_back_byte_for_byte_behind_its_head() {
        let place = Place::new("whole");
        let folder = &place.1;
        assert!(folder.list().is_empty(), "there is no folder yet");
        let colors: Vec<u8> = (0..2 * 2 * 4).collect();
        let at = 1_800_000_000_000;
        folder.write("one", 2, &colors, at).expect("it's written");
        let bytes = fs::read(place.0.join("pictures/one")).expect("it's there");
        assert_eq!(bytes[..8], *b"FACE\x02\0\0\0");
        assert_eq!(bytes[8..], colors);
        assert!(folder.is_whole("one"));
        let found = folder.list();
        assert_eq!((found[0].name.as_str(), found[0].bytes), ("one", 24));
        assert_eq!(found[0].written, at);
        folder.delete(&["one", "another"]);
        assert!(!folder.is_whole("one") && place.names().is_empty());
    }

    #[test]
    fn what_isnt_a_whole_picture_counts_as_gone() {
        let place = Place::new("broken");
        let folder = &place.1;
        folder.write("one", 2, &[7; 16], 0).expect("it's written");
        let path = place.0.join("pictures/one");
        let good = fs::read(&path).expect("it's there");
        let another = |at: usize, byte: u8| {
            let mut bytes = good.clone();
            bytes[at] = byte;
            bytes
        };
        let long = [&good[..], &[0]].concat();
        let empty_picture = b"FACE\0\0\0\0".to_vec();
        for bytes in [
            Vec::new(),
            good[..7].to_vec(),
            good[..23].to_vec(),
            long,
            another(0, b'f'),
            another(4, 3),
            another(7, 0xff),
            empty_picture,
        ] {
            fs::write(&path, &bytes).expect("it's written");
            assert!(!folder.is_whole("one"), "{bytes:?}");
        }
    }

    #[test]
    fn a_picture_that_was_drawn_too_late_isnt_there() {
        let place = Place::new("late");
        let folder = &place.1;
        folder.write("one", 1, &[0; 4], 0).expect("it's written");
        // As the storage does it.
        folder.left.now();
        folder.clear();
        folder
            .write("two", 1, &[0; 4], 0)
            .expect_err("the account is gone");
        assert!(place.names().is_empty());
    }

    #[test]
    fn a_picture_that_cant_be_written_leaves_nothing_behind() {
        let place = Place::new("refused");
        let folder = &place.1;
        // Something is there under the name that no file can take the place of.
        fs::create_dir_all(place.0.join("pictures/one/more")).expect("a folder");
        folder
            .write("one", 1, &[0; 4], 0)
            .expect_err("it's refused");
        assert_eq!(place.names(), ["one"]);
    }
}
