//! A voice message without a microphone: the sound comes from a WAV file. The upload, the job and the words in the field are done by the
//! app's own core.

use std::path::Path;
use std::time::{Duration, Instant};
use std::{fs, io};

use phone_core::phone_voice::{RecordingId, Strip};
use phone_core::{CommandId, End as Ended, Field, FonsoId, Kind, OnVoice, RecorderOrder};
use serde_json::{Value, json};

use crate::kept::random;
use crate::lines::{self, End, Refusal, WithSpeech};
use crate::phone::{Phone, refusal_code};
use crate::shown::code;

/// A shorter hold of the button counts as a slip of the finger.
const HOLDS: Duration = Duration::from_millis(700);

/// The recorder of the app: 16,000 samples a second of 16 bits, on one channel.
const FORMAT: [u8; 16] = [1, 0, 1, 0, 0x80, 0x3e, 0, 0, 0, 0x7d, 0, 0, 2, 0, 16, 0];
const HEADER: usize = 44;

/// What Android's recorder does, with sound that is there already.
#[derive(Default)]
pub struct Recorder {
    /// What the next recording will have heard.
    sound: Option<(RecordingId, Vec<u8>)>,
}

impl Recorder {
    /// Says which recording is off by now.
    pub fn does(&mut self, order: RecorderOrder) -> Option<RecordingId> {
        match order {
            RecorderOrder::Record { recording, file } => {
                let its = self.sound.take_if(|(id, _)| *id == recording);
                let mut bytes = vec![0; HEADER];
                bytes.extend(its.map(|(_, sound)| sound).unwrap_or_default());
                // Without the file the core finds nothing, and says so.
                let _ = fs::write(file, bytes);
                None
            }
            RecorderOrder::Stop(recording) => Some(recording),
        }
    }
}

/// The samples of a WAV file.
fn sound_of(path: &Path) -> Result<Vec<u8>, Refusal> {
    let bytes =
        fs::read(path).map_err(|_| Refusal::new("cannot_read_file", "the file can't be read"))?;
    samples(&bytes).map_err(|_| {
        let message =
            "it has to be a WAV file with 16,000 samples a second, 16 bits and one channel";
        Refusal::new("not_a_recording", message)
    })
}

fn samples(bytes: &[u8]) -> io::Result<Vec<u8>> {
    let wrong = || io::Error::from(io::ErrorKind::InvalidData);
    let (head, mut rest) = bytes.split_at_checked(12).ok_or_else(wrong)?;
    if &head[..4] != b"RIFF" || &head[8..] != b"WAVE" {
        return Err(wrong());
    }
    let mut is_right = false;
    while let Some((head, body)) = rest.split_at_checked(8) {
        let size = u32::from_le_bytes([head[4], head[5], head[6], head[7]]) as usize;
        // A program that has written the file as a stream may not have known its length.
        let size = size.min(body.len());
        match &head[..4] {
            b"fmt " => is_right = body[..size].starts_with(&FORMAT),
            b"data" if is_right => return Ok(body[..size].to_vec()),
            _ => {}
        }
        // Each part begins at an even place.
        rest = body.get(size + size % 2..).unwrap_or_default();
    }
    Err(wrong())
}

/// Saying something, or doing something with what was said.
pub struct Speaking {
    step: Step,
    /// How the strip stood when the script heard of it last.
    told: Option<String>,
}

enum Step {
    /// Another command may be at the field.
    Speaks(String),
    /// The finger comes down. The last number is the edition that the words of the field have before: a higher one says that the spoken
    /// words are there.
    Begins(CommandId, RecordingId, u32),
    /// The finger is on the button until then.
    Holds(RecordingId, Instant, u32),
    /// Something is offered, or was a moment ago.
    Decides(WithSpeech),
    /// The words are on their way into the field.
    Waits(RecordingId, u32),
    /// Until the strip has gone.
    Goes(RecordingId),
    Reads(CommandId),
}

fn id_of(strip: &Strip) -> &RecordingId {
    match strip {
        Strip::Working(id)
        | Strip::Recording { id, .. }
        | Strip::Stopped { id, .. }
        | Strip::Failed { id, .. } => id,
    }
}

impl Speaking {
    pub fn says(file: String) -> Self {
        Self {
            step: Step::Speaks(file),
            told: None,
        }
    }

    pub fn about(what: WithSpeech) -> Self {
        Self {
            step: Step::Decides(what),
            told: None,
        }
    }

    /// How it stood last, for a command whose time is over.
    pub fn stands(&self) -> Value {
        json!(self.told)
    }

    fn tells(&mut self, id: u64, strip: &Strip) {
        let is = code(strip);
        if self.told.as_ref() != Some(&is) {
            lines::tell(id, json!({ "strip": is }));
            self.told = Some(is);
        }
    }

    pub fn goes_on(
        &mut self,
        phone: &mut Phone,
        id: u64,
        named: &str,
        now: Instant,
        at: &mut Option<Instant>,
    ) -> Option<End> {
        let fonso = phone.pages.fonso_named(named)?.fonso.clone();
        loop {
            match self.next(phone, id, &fonso, now, at)? {
                Ok(step) => self.step = step,
                Err(end) => return Some(end),
            }
        }
    }

    /// The next step, or the end. `None` when nothing has happened yet that it waits for.
    fn next(
        &mut self,
        phone: &mut Phone,
        id: u64,
        fonso: &FonsoId,
        now: Instant,
        at: &mut Option<Instant>,
    ) -> Option<Result<Step, End>> {
        let field = phone.pages.field_of(fonso).cloned();
        let refuses = |why: &str, message: &str| Some(Err(Err(Refusal::new(why, message))));
        match &self.step {
            Step::Speaks(file) => {
                if phone.field.is_some_and(|its| its != id) {
                    return None;
                }
                phone.field = Some(id);
                let field = field.filter(|its| its.has_button)?;
                let sound = match sound_of(Path::new(file)) {
                    Ok(sound) => sound,
                    Err(why) => return Some(Err(Err(why))),
                };
                let recording = RecordingId::new(format!("{:016x}", random().unwrap_or_default()));
                phone.recorder.sound = Some((recording.clone(), sound));
                let begins = phone.asks(
                    None,
                    Kind::Voice(OnVoice::Begin {
                        recording: recording.clone(),
                        field: field.field,
                        cursor: None,
                    }),
                );
                Some(Ok(Step::Begins(begins, recording, field.edition)))
            }
            Step::Begins(command, recording, edition) => match phone.take_end(*command)? {
                Ended::Done => Some(Ok(Step::Holds(recording.clone(), now + HOLDS, *edition))),
                end => refuses(&refusal_code(&end), "nothing is recorded"),
            },
            Step::Holds(recording, until, edition) => {
                if now < *until {
                    *at = Some(*until);
                    return None;
                }
                phone.command(Kind::Voice(OnVoice::LetGo(recording.clone())));
                Some(Ok(Step::Waits(recording.clone(), *edition)))
            }
            Step::Decides(what) => {
                let field = field?;
                let Some(strip) = &field.strip else {
                    return refuses("nothing_said", "nothing that was said waits in this field");
                };
                let recording = id_of(strip).clone();
                if *what == WithSpeech::Discard {
                    phone.command(Kind::Voice(OnVoice::Discard(recording.clone())));
                    return Some(Ok(Step::Goes(recording)));
                }
                if matches!(strip, Strip::Stopped { .. } | Strip::Failed { .. }) {
                    let used = OnVoice::Use(recording.clone());
                    phone.command(Kind::Voice(used));
                    // Until the page has another strip, it's the one from before.
                    self.told = Some(code(strip));
                }
                Some(Ok(Step::Waits(recording, field.edition)))
            }
            Step::Waits(recording, edition) => {
                let (recording, edition) = (recording.clone(), *edition);
                let field = field?;
                match field.strip.filter(|strip| *id_of(strip) == recording) {
                    Some(strip) => {
                        let is_old = self.told.as_deref() == Some(&*code(&strip));
                        self.tells(id, &strip);
                        match strip {
                            Strip::Failed { failure, .. } if !is_old => {
                                let why = Refusal::new(code(&failure.why), "it isn't text");
                                Some(Err(Err(why.with("its_code", failure.code))))
                            }
                            Strip::Stopped { why, .. } if !is_old => {
                                refuses(&code(&why), "the recording has stopped, and it's offered")
                            }
                            _ => None,
                        }
                    }
                    None if field.edition > edition => {
                        let reads = Kind::ReadDraft(Field::Fonso(fonso.clone()));
                        Some(Ok(Step::Reads(phone.asks(None, reads))))
                    }
                    // Before its first strip there's none, and none after somebody has thrown it away.
                    None if self.told.is_some() => refuses("gone", "somebody has thrown it away"),
                    None => None,
                }
            }
            Step::Goes(recording) => {
                let strip = field?.strip;
                let is_gone = strip.is_none_or(|strip| *id_of(&strip) != *recording);
                is_gone.then(|| Err(Ok(json!({}))))
            }
            Step::Reads(command) => Some(Err(match phone.take_end(*command)? {
                Ended::Draft(there) => Ok(json!({ "text": there.text })),
                end => Err(Refusal::new(refusal_code(&end), "the field can't be read")),
            })),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav(rate: u32, parts: &[(&[u8], &[u8])]) -> Vec<u8> {
        let mut format = FORMAT.to_vec();
        format[4..8].copy_from_slice(&rate.to_le_bytes());
        let mut bytes = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0".to_vec();
        bytes.extend(format);
        for (name, body) in parts {
            bytes.extend(*name);
            bytes.extend((body.len() as u32).to_le_bytes());
            bytes.extend(*body);
            bytes.extend(vec![0; body.len() % 2]);
        }
        bytes
    }

    #[test]
    fn the_samples_are_found_behind_whatever_a_program_has_written() {
        let plain = wav(16_000, &[(b"data", &[1, 2, 3, 4])]);
        assert_eq!(samples(&plain).unwrap(), [1, 2, 3, 4]);
        let with_a_name = wav(16_000, &[(b"LIST", b"abc"), (b"data", &[5, 6])]);
        assert_eq!(samples(&with_a_name).unwrap(), [5, 6]);
        for wrong in [
            wav(48_000, &[(b"data", &[1, 2])]),
            wav(16_000, &[]),
            b"RIFF".to_vec(),
            Vec::new(),
        ] {
            assert!(samples(&wrong).is_err());
        }
    }
}
