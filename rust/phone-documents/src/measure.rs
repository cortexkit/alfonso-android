//! How large a picture is, by its first bytes, without decoding it.
//!
//! Whoever draws it has to know the size first: a photo of a few megabytes can take several hundred in memory.

/// Finds the size in a JPEG that comes in pieces. In front of the size there may be a small picture, a profile of colors
/// and remarks, together more than a piece.
#[derive(Clone, Debug, Default)]
pub(crate) struct Jpeg {
    /// So many bytes belong to a part that doesn't say it.
    skip: usize,
    /// The beginning of a part, as far as it has come.
    part: Vec<u8>,
    is_over: bool,
    pub size: Option<(u32, u32)>,
}

impl Jpeg {
    /// The next bytes of the file, from its beginning.
    pub fn take(&mut self, mut bytes: &[u8]) {
        while !self.is_over && !bytes.is_empty() {
            let skipped = self.skip.min(bytes.len());
            if skipped > 0 {
                self.skip -= skipped;
                bytes = &bytes[skipped..];
                continue;
            }
            self.part.push(bytes[0]);
            bytes = &bytes[1..];
            self.look();
        }
    }

    fn look(&mut self) {
        match self.part[..] {
            // Any number of 0xFF may stand in front of a mark.
            [0xFF] => {}
            [0xFF, 0xFF] => {
                self.part.pop();
            }
            // These have no length.
            [0xFF, 0x01 | 0xD0..=0xD8] => self.part.clear(),
            // The picture itself begins, or it's over.
            [0xFF, 0x00 | 0xD9 | 0xDA] => self.is_over = true,
            [0xFF, _] | [0xFF, _, _] => {}
            [0xFF, mark, high, low] => {
                let long = usize::from(u16::from_be_bytes([high, low]));
                let has_the_size =
                    matches!(mark, 0xC0..=0xCF if ![0xC4, 0xC8, 0xCC].contains(&mark));
                if long < 2 || (has_the_size && long < 7) {
                    self.is_over = true;
                } else if !has_the_size {
                    self.skip = long - 2;
                    self.part.clear();
                }
            }
            [0xFF, _, _, _, _, h1, h2, w1, w2] => {
                let height = u16::from_be_bytes([h1, h2]);
                let width = u16::from_be_bytes([w1, w2]);
                self.size = sized(width.into(), height.into());
                self.is_over = true;
            }
            [0xFF, ..] => {}
            _ => self.is_over = true,
        }
    }
}

fn sized(width: u32, height: u32) -> Option<(u32, u32)> {
    (width > 0 && height > 0).then_some((width, height))
}

pub(crate) fn png(head: &[u8]) -> Option<(u32, u32)> {
    let four = |at: usize| {
        let four = head.get(at..at + 4)?.try_into().ok()?;
        Some(u32::from_be_bytes(four))
    };
    if head.get(12..16)? != b"IHDR" {
        return None;
    }
    sized(four(16)?, four(20)?)
}

pub(crate) fn gif(head: &[u8]) -> Option<(u32, u32)> {
    let two = |at: usize| {
        let two = head.get(at..at + 2)?.try_into().ok()?;
        Some(u32::from(u16::from_le_bytes(two)))
    };
    sized(two(6)?, two(8)?)
}

pub(crate) fn webp(head: &[u8]) -> Option<(u32, u32)> {
    let part = head.get(12..30)?;
    let little = |at: usize, count: usize| {
        let bytes = part[at..at + count].iter().rev();
        bytes.fold(0_u32, |number, byte| number << 8 | u32::from(*byte))
    };
    match &part[..4] {
        b"VP8 " if part[11..14] == [0x9D, 0x01, 0x2A] => {
            sized(little(14, 2) & 0x3FFF, little(16, 2) & 0x3FFF)
        }
        b"VP8L" if part[8] == 0x2F => {
            let bits = little(9, 4);
            sized((bits & 0x3FFF) + 1, (bits >> 14 & 0x3FFF) + 1)
        }
        b"VP8X" => sized(little(12, 3) + 1, little(15, 3) + 1),
        _ => None,
    }
}
