//! How long a recording is, and what its bytes add up to.
//!
//! Ten minutes are 19 MB, which takes a cheap phone a third of a second to read. So it has a thread of its own: neither the loop nor
//! a draft that waits for the storage can wait for that.

use std::fs::{File, OpenOptions};
use std::io::{self, Read as _, Seek as _, SeekFrom, Write as _};
use std::path::{Path, PathBuf};

use phone_voice::RecordingId;
use sha2::{Digest as _, Sha256};

/// The bytes in front of the sound.
const HEADER: u32 = 44;
/// The recorder writes so many samples a second, each of two bytes, on one channel.
const SAMPLES: u32 = 16_000;
const AT_ONCE: usize = 64 * 1024;

/// A recording that has to be measured.
pub(crate) struct Measure {
    pub id: RecordingId,
    pub path: PathBuf,
}

/// What came of it.
pub(crate) struct Measured {
    pub id: RecordingId,
    /// All bytes of the file and their SHA-256. `None` when it can't be read.
    pub sound: Option<(u64, String)>,
}

pub(crate) fn work(job: Measure) -> Measured {
    Measured {
        sound: measure(&job.path).ok(),
        id: job.id,
    }
}

/// Puts the header right and reads the file once.
///
/// The recorder writes the header at the beginning, when nobody knows how long it gets. If the app has ended in the middle, the numbers
/// in it are wrong, and there may be half a sample at the end.
fn measure(path: &Path) -> io::Result<(u64, String)> {
    let mut file = OpenOptions::new().read(true).write(true).open(path)?;
    let bytes = file.metadata()?.len();
    let Some(sound) = bytes.checked_sub(HEADER.into()) else {
        return Err(io::ErrorKind::UnexpectedEof.into());
    };
    let sound = sound - sound % 2;
    let bytes = sound + u64::from(HEADER);
    let sound = u32::try_from(sound).map_err(|_| io::ErrorKind::FileTooLarge)?;
    file.set_len(bytes)?;
    if read_header(&mut file)? != header(sound) {
        file.seek(SeekFrom::Start(0))?;
        file.write_all(&header(sound))?;
    }
    file.seek(SeekFrom::Start(0))?;
    let (mut sum, mut buffer, mut read) = (Sha256::new(), vec![0; AT_ONCE], 0);
    loop {
        match file.read(&mut buffer)? {
            0 => break,
            count => {
                sum.update(&buffer[..count]);
                read += count as u64;
            }
        }
    }
    if read != bytes {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    let sum = sum.finalize();
    Ok((
        bytes,
        sum.iter().map(|byte| format!("{byte:02x}")).collect(),
    ))
}

fn read_header(file: &mut File) -> io::Result<[u8; HEADER as usize]> {
    let mut header = [0; HEADER as usize];
    file.seek(SeekFrom::Start(0))?;
    file.read_exact(&mut header)?;
    Ok(header)
}

/// The header of a WAV file with so many bytes of sound.
fn header(sound: u32) -> [u8; HEADER as usize] {
    let mut header = [0; HEADER as usize];
    let mut at = 0;
    let mut put = |bytes: &[u8]| {
        header[at..at + bytes.len()].copy_from_slice(bytes);
        at += bytes.len();
    };
    put(b"RIFF");
    // Everything behind this number.
    put(&sound.saturating_add(HEADER - 8).to_le_bytes());
    put(b"WAVEfmt ");
    put(&16_u32.to_le_bytes());
    // Samples as they are, on one channel.
    put(&1_u16.to_le_bytes());
    put(&1_u16.to_le_bytes());
    put(&SAMPLES.to_le_bytes());
    put(&(SAMPLES * 2).to_le_bytes());
    put(&2_u16.to_le_bytes());
    put(&16_u16.to_le_bytes());
    put(b"data");
    put(&sound.to_le_bytes());
    header
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bytes as a player would want them, written down by hand.
    #[test]
    fn a_header_that_the_end_of_the_app_has_left_wrong_is_put_right() {
        let folder = std::env::temp_dir().join(format!("voicing-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("r1");
        let mut file = header(0).to_vec();
        // Two samples, and half of one.
        file.extend([1, 2, 3, 4, 5]);
        std::fs::write(&path, &file).unwrap();
        let (bytes, sum) = measure(&path).unwrap();
        let there = std::fs::read(&path).unwrap();
        let right = [
            &b"RIFF\x28\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0"[..],
            b"\x80\x3e\0\0\0\x7d\0\0\x02\0\x10\0data\x04\0\0\0",
            &[1, 2, 3, 4],
        ];
        assert_eq!(there, right.concat());
        assert_eq!(bytes, 48);
        let expected: String = Sha256::digest(&there)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        assert_eq!(sum, expected);
        assert_eq!(measure(&path).unwrap(), (bytes, sum), "and stays so");
        std::fs::write(&path, b"RIFF").unwrap();
        assert!(measure(&path).is_err());
        std::fs::remove_dir_all(&folder).unwrap();
        assert!(measure(&path).is_err());
    }
}
