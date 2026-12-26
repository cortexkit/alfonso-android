//! The folder: the pieces, and which computer has which number.
//!
//! Every function here waits for the storage. What can't be written is lost, and nobody hears of it: a record that complains about a full
//! phone would only be one more thing that needs room.

use std::collections::VecDeque;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead as _, BufReader, Write as _};
use std::path::{Path, PathBuf};

use sha2::{Digest as _, Sha256};

use crate::line::Computer;
use crate::{AGE, BYTES, LINES, PIECE_LINES};

const PIECE_BYTES: u64 = BYTES / 8;
const COMPUTERS: &str = "computers";

/// A line as it stands in a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Kept {
    /// For how long the app has run until then, over all of its runs, in milliseconds. Only this says how old a line is, because the time of
    /// day can be set back.
    pub ran: i64,
    /// The time of day in Unix milliseconds.
    pub real: i64,
    /// How far the phone's own time was ahead of UTC, in minutes.
    pub ahead: i32,
    /// The number of the app's run.
    pub run: u32,
    pub words: String,
}

impl Kept {
    fn write(&self, to: &mut String) {
        use std::fmt::Write as _;
        let Self {
            ran,
            real,
            ahead,
            run,
            words,
        } = self;
        // Writing to a text can't fail.
        let _ = writeln!(to, "{ran}\t{real}\t{ahead}\t{run}\t{words}");
    }

    /// `None` for what an end of the app has cut in two.
    fn read(line: &str) -> Option<Self> {
        let mut parts = line.splitn(5, '\t');
        let mut next = || parts.next();
        Some(Self {
            ran: next()?.parse().ok()?,
            real: next()?.parse().ok()?,
            ahead: next()?.parse().ok()?,
            run: next()?.parse().ok()?,
            words: next()?.to_owned(),
        })
    }
}

/// One file with lines.
#[derive(Debug)]
struct Piece {
    number: u32,
    lines: usize,
    bytes: u64,
    /// The `ran` of its last line.
    newest: i64,
}

/// The files as they are now.
#[derive(Debug)]
pub(crate) struct Files {
    folder: PathBuf,
    /// The oldest first.
    pieces: VecDeque<Piece>,
    numbers: Numbers,
    /// The number of this run of the app, and how long the app had run before it.
    pub run: u32,
    pub ran_before: i64,
}

impl Files {
    /// Looks at what earlier runs have left.
    pub fn open(folder: &Path) -> Self {
        let mut files = Self {
            folder: folder.to_owned(),
            pieces: VecDeque::new(),
            numbers: Numbers::default(),
            run: 1,
            ran_before: 0,
        };
        let mut numbers: Vec<u32> = (fs::read_dir(folder).into_iter().flatten().flatten())
            .filter_map(|entry| number_of(entry.file_name().to_str()?))
            .collect();
        numbers.sort_unstable();
        for number in numbers {
            let mut piece = Piece {
                number,
                lines: 0,
                bytes: 0,
                newest: 0,
            };
            let read = Self::each_line_of(&files.path(number), |kept| {
                piece.newest = kept.ran;
                files.run = files.run.max(kept.run.saturating_add(1));
                files.ran_before = files.ran_before.max(kept.ran);
            });
            // The broken lines take room, too.
            piece.lines = read.unwrap_or_default();
            piece.bytes = fs::metadata(files.path(number)).map_or(0, |about| about.len());
            files.pieces.push_back(piece);
        }
        match Numbers::read(&folder.join(COMPUTERS)) {
            Some(numbers) => files.numbers = numbers,
            // Without it a number in the old lines could soon mean another computer.
            None => files.clear(),
        }
        files
    }

    /// Reads a piece line by line and says how many lines it has.
    fn each_line_of(path: &Path, mut does: impl FnMut(Kept)) -> io::Result<usize> {
        let mut reader = BufReader::new(File::open(path)?);
        let mut count = 0;
        let mut line = Vec::new();
        loop {
            line.clear();
            if reader.read_until(b'\n', &mut line)? == 0 {
                return Ok(count);
            }
            count += 1;
            let whole = line.strip_suffix(b"\n");
            let text = whole.and_then(|line| std::str::from_utf8(line).ok());
            if let Some(kept) = text.and_then(Kept::read) {
                does(kept);
            }
        }
    }

    /// The number of this computer, the same as long as the record has lines.
    pub fn number(&mut self, computer: Computer) -> u32 {
        self.numbers.of(computer, &self.folder.join(COMPUTERS))
    }

    /// Writes these behind all others, and deletes what is too much or too old then.
    pub fn append(&mut self, mut lines: &[Kept]) {
        let Some(newest) = lines.last().map(|last| last.ran) else {
            return;
        };
        // It has to be there before the first line, because without it the next start throws all lines away.
        self.numbers.begin(&self.folder.join(COMPUTERS));
        while !lines.is_empty() {
            let (room, bytes) = match self.pieces.back() {
                Some(last) => (
                    PIECE_LINES.saturating_sub(last.lines),
                    PIECE_BYTES.saturating_sub(last.bytes),
                ),
                None => (0, 0),
            };
            let mut text = String::new();
            let mut count = 0;
            for line in lines.iter().take(room) {
                let before = text.len();
                line.write(&mut text);
                if text.len() as u64 > bytes {
                    text.truncate(before);
                    break;
                }
                count += 1;
            }
            if count == 0 {
                self.begin_a_piece();
                continue;
            }
            let is_written = self.write(&text).is_ok();
            let Some(last) = self.pieces.back_mut() else {
                return;
            };
            if !is_written {
                // The others would fail in the same way.
                if last.lines == 0 {
                    self.pieces.pop_back();
                }
                return;
            }
            last.lines += count;
            last.bytes += text.len() as u64;
            last.newest = lines[count - 1].ran;
            lines = &lines[count..];
        }
        self.tidy(newest);
    }

    fn begin_a_piece(&mut self) {
        let number = self
            .pieces
            .back()
            .map_or(1, |last| last.number.saturating_add(1));
        self.pieces.push_back(Piece {
            number,
            lines: 0,
            bytes: 0,
            newest: i64::MAX,
        });
        // So that no piece grows over the limit when a file of this name is there all the same.
        let _ = fs::remove_file(self.path(number));
    }

    fn write(&self, text: &str) -> io::Result<()> {
        let number = self.pieces.back().map_or(1, |last| last.number);
        let path = self.path(number);
        let open = || OpenOptions::new().append(true).create(true).open(&path);
        let mut file = open().or_else(|error| match error.kind() {
            // It's the first line, or Android has emptied the cache folder.
            io::ErrorKind::NotFound => {
                self.numbers.write(&self.folder.join(COMPUTERS))?;
                open()
            }
            _ => Err(error),
        })?;
        file.write_all(text.as_bytes())
    }

    /// Pieces go as a whole. So the record is within its limits all the time, and somewhat below them when one has just gone.
    fn tidy(&mut self, ran: i64) {
        loop {
            let lines: usize = self.pieces.iter().map(|piece| piece.lines).sum();
            let bytes: u64 = self.pieces.iter().map(|piece| piece.bytes).sum();
            let Some(first) = self.pieces.front() else {
                return;
            };
            let is_old = ran.saturating_sub(first.newest) > AGE;
            if lines <= LINES && bytes <= BYTES && !is_old {
                return;
            }
            let _ = fs::remove_file(self.path(first.number));
            self.pieces.pop_front();
        }
    }

    /// The end of a run can have cut a line in two. The next one would be lost behind it, and what is left of it must not look whole.
    pub fn end_the_last_line(&mut self) {
        const CUT: &str = "…\n";
        let Some(last) = self.pieces.back_mut() else {
            return;
        };
        let path = self.folder.join(name_of(last.number));
        let ends_well =
            fs::read(&path).is_ok_and(|bytes| bytes.is_empty() || bytes.ends_with(b"\n"));
        if !ends_well
            && let Ok(mut file) = OpenOptions::new().append(true).open(&path)
            && file.write_all(CUT.as_bytes()).is_ok()
        {
            last.bytes += CUT.len() as u64;
        }
    }

    /// The lines that aren't too old when the app has run for so long, in the order in which they were written.
    pub fn read(&self, ran: i64) -> Vec<Kept> {
        let mut lines = Vec::new();
        for piece in &self.pieces {
            // One that Android has deleted is missing, and the others are still true.
            let _ = Self::each_line_of(&self.path(piece.number), |kept| {
                if ran.saturating_sub(kept.ran) <= AGE {
                    lines.push(kept);
                }
            });
        }
        lines
    }

    /// How much room it takes.
    pub fn bytes(&self) -> u64 {
        let files = fs::read_dir(&self.folder).into_iter().flatten().flatten();
        let sizes = files.filter_map(|file| Some(file.metadata().ok()?.len()));
        sizes.sum()
    }

    /// Deletes everything. From here on another computer can have the number 1.
    pub fn clear(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
        self.pieces.clear();
        self.numbers = Numbers::default();
    }

    fn path(&self, number: u32) -> PathBuf {
        self.folder.join(name_of(number))
    }
}

fn name_of(number: u32) -> String {
    format!("{number:06}.txt")
}

fn number_of(name: &str) -> Option<u32> {
    name.strip_suffix(".txt")?.parse().ok()
}

/// Which computer has which number. In the file stands a random text and, for each computer, the hash of that text and the computer. So the
/// file says nothing to anybody, and it isn't in what the person shares.
#[derive(Debug, Default)]
struct Numbers {
    salt: Option<[u8; 32]>,
    /// The first one has the number 1.
    known: Vec<[u8; 32]>,
}

impl Numbers {
    /// `None` when there is no such file, or not a whole one.
    fn read(path: &Path) -> Option<Self> {
        let bytes = fs::read(path).ok()?;
        let (all, rest) = bytes.as_chunks::<32>();
        let (salt, known) = all.split_first()?;
        rest.is_empty().then(|| Self {
            salt: Some(*salt),
            known: known.to_vec(),
        })
    }

    /// Makes the file if there is none yet.
    fn begin(&mut self, path: &Path) -> [u8; 32] {
        if let Some(salt) = self.salt {
            return salt;
        }
        let mut salt = [0; 32];
        // Without random numbers the hash is still one of a hash.
        let _ = getrandom::fill(&mut salt);
        self.salt = Some(salt);
        let _ = self.write(path);
        salt
    }

    fn of(&mut self, computer: Computer, path: &Path) -> u32 {
        let mut sum = Sha256::new();
        sum.update(self.begin(path));
        sum.update(computer.0);
        let hash: [u8; 32] = sum.finalize().into();
        let place = self.known.iter().position(|its| *its == hash);
        let place = place.unwrap_or_else(|| {
            self.known.push(hash);
            let _ = self.write(path);
            self.known.len() - 1
        });
        u32::try_from(place + 1).unwrap_or(u32::MAX)
    }

    fn write(&self, path: &Path) -> io::Result<()> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&self.salt.unwrap_or_default());
        for hash in &self.known {
            bytes.extend_from_slice(hash);
        }
        // Under another name first, because half of this file would cost the whole record at the next start.
        let new = path.with_extension("new");
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(&new, &bytes)?;
        fs::rename(&new, path)
    }
}
