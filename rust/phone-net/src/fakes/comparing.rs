//! A [`FakeComputer`] that adds a phone after a code was compared on another computer: the side of the computer that the phone wants, with
//! the real handshake and the real exchange.
//!
//! What the two computers say to each other goes through memory here, because no phone ever sees it. The person at the other one is the
//! test: they [begin](FakeComputer::adds), see the [code](FakeComputer::shown_code), and [confirm](FakeComputer::confirms) it or not.

use std::num::NonZeroU64;
use std::sync::{Arc, Weak};

use fed_core::identity::{DeviceKeypair, PublicKey};
use fed_core::pairing::remote_pairing_trial;
use fed_core::remote_pair::{
    Attempt, Binding, ByeCode, Class, ConfirmerName, Decoder, Exchange, Frame, Mode, Outcome,
    Purpose, ReceivedFrame, Window, code,
};
use fed_core::transport::{NoiseSession, RecordReader};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use super::computer::{FakeComputer, Inside, Seen};
use super::offering::News;
use crate::computer::lock;

/// The computer waits for this phone, because somebody at another one has begun.
pub(super) struct Opened {
    phone: PublicKey,
    binding: Binding,
    /// The computer whose offer it's part of. That one compares for the two people.
    offered_by: Option<Weak<Inside>>,
}

/// A phone has come, and both have computed the code.
pub(super) struct Comparing {
    code: String,
    ends: UnboundedSender<End>,
}

/// The end of one that has got as far as a code. The phone can ask for it a day later.
pub(super) struct Kept {
    phone: PublicKey,
    attempt: Attempt,
    granted: bool,
}

enum End {
    Confirms(bool),
    Says(ByeCode),
    HangsUp,
}

/// What goes wrong at the last moment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Slip {
    #[default]
    Nothing,
    /// It decides, and the connection dies before the phone hears of it.
    LosesTheAnswer,
    /// Its answer names another computer.
    NamesAnother,
}

impl FakeComputer {
    /// Somebody at `other`, which is paired with this computer, adds this phone to it: this computer waits for the phone now.
    pub fn adds(&self, phone: PublicKey, other: &Self, name: &str) {
        self.opens(phone, other.key(), name, Class::Phone, None);
    }

    /// The same, and it takes only the apps of computers.
    pub fn adds_only_apps(&self, phone: PublicKey, other: &Self, name: &str) {
        self.opens(phone, other.key(), name, Class::App, None);
    }

    pub(super) fn opens(
        &self,
        phone: PublicKey,
        confirmer: PublicKey,
        name: &str,
        class: Class,
        offered_by: Option<&Arc<Inside>>,
    ) -> Window {
        let mut state = self.state();
        state.windows += 1;
        let window = Window {
            id: [u8::try_from(state.windows).expect("so few"); 16],
            generation: NonZeroU64::new(state.windows).expect("it's more than none"),
        };
        let name = ConfirmerName::new(name.to_owned()).expect("a name that can be shown");
        state.opened = Some(Opened {
            phone,
            binding: Binding {
                window,
                class,
                confirmer_key: *confirmer.as_bytes(),
                confirmer_name: name,
            },
            offered_by: offered_by.map(Arc::downgrade),
        });
        window
    }

    /// The code that the other computer shows, once there is one.
    pub fn shown_code(&self) -> Option<String> {
        self.state().comparing.as_ref().map(|its| its.code.clone())
    }

    /// The person at the other computer compares this code with the one on its screen, and confirms it when it's the same. Returns whether
    /// it was.
    pub fn confirms(&self, code: &str) -> bool {
        let is_same = self.shown_code().as_deref() == Some(code);
        self.decides(is_same);
        is_same
    }

    /// The other computer has compared, or its person has.
    pub fn decides(&self, yes: bool) {
        self.says_to_comparing(End::Confirms(yes));
    }

    /// This computer ends it, because its two minutes are over.
    pub fn is_out_of_time(&self) {
        self.state().opened = None;
        self.says_to_comparing(End::Says(ByeCode::Expired));
    }

    /// The connection for comparing dies.
    pub fn hangs_up_on_comparing(&self) {
        self.says_to_comparing(End::HangsUp);
    }

    /// From now on it decides, and the connection dies before the phone hears how. Or it doesn't any more.
    pub fn loses_the_answer(&self, does: bool) {
        self.state().slip = if does {
            Slip::LosesTheAnswer
        } else {
            Slip::Nothing
        };
    }

    /// From now on its yes names another computer.
    pub fn answers_for_another(&self) {
        self.state().slip = Slip::NamesAnother;
    }

    fn says_to_comparing(&self, end: End) {
        if let Some(comparing) = &self.state().comparing {
            let _ = comparing.ends.send(end);
        }
    }
}

/// Reads one frame after the other.
#[derive(Default)]
struct Reader {
    records: Option<RecordReader>,
    decoder: Decoder,
    rest: Vec<u8>,
}

impl Reader {
    async fn next<S: AsyncRead + AsyncWrite + Unpin>(
        &mut self,
        noise: &mut NoiseSession,
        stream: &mut S,
    ) -> Option<ReceivedFrame> {
        loop {
            if !self.rest.is_empty() {
                let (count, frame) = self.decoder.feed(&self.rest).ok()?;
                self.rest.drain(..count);
                if frame.is_some() {
                    return frame;
                }
            }
            let records = self.records.get_or_insert_with(RecordReader::new);
            records
                .recv_chunk(noise, stream, &mut self.rest)
                .await
                .ok()?;
        }
    }
}

/// 32 bytes that nobody has seen before.
fn nonce() -> [u8; 32] {
    let keys = DeviceKeypair::generate().expect("the system has random numbers");
    *keys.public().as_bytes()
}

impl Inside {
    /// A first message that isn't from a paired phone and not about a code that it shows: perhaps it's from one that somebody adds here,
    /// or that asks what has become of that.
    pub(super) async fn is_new_to<S: AsyncRead + AsyncWrite + Unpin>(
        &self,
        message: &[u8; 96],
        stream: &mut S,
    ) {
        let trials = [
            (Purpose::Pair, Mode::Direct),
            (Purpose::Pair, Mode::DeviceRelay),
            (Purpose::Status, Mode::Direct),
            (Purpose::Status, Mode::DeviceRelay),
        ];
        for (purpose, mode) in trials {
            let trial = remote_pairing_trial(message, self.keys.clone(), purpose, mode);
            let Ok(Some(handshake)) = trial else {
                continue;
            };
            let phone = handshake.initiator_static;
            let opened = {
                let mut state = lock(&self.state);
                let opened = state.opened.take_if(|its| its.phone == phone);
                let knows = state.kept.iter().any(|its| its.phone == phone);
                match purpose {
                    Purpose::Pair if opened.is_none() => return,
                    Purpose::Status if !knows => return,
                    _ => opened,
                }
            };
            let Ok(finished) = handshake.finish() else {
                return;
            };
            let Ok(noise) = finished.send_message2(stream).await else {
                return;
            };
            match opened {
                Some(opened) => {
                    self.compares(opened, noise, mode, stream).await;
                    lock(&self.state).comparing = None;
                    self.log.push(Seen::ComparingOver);
                }
                None => self.says_what_became(phone, noise, stream).await,
            }
            return;
        }
    }

    async fn compares<S: AsyncRead + AsyncWrite + Unpin>(
        &self,
        opened: Opened,
        mut noise: NoiseSession,
        mode: Mode,
        stream: &mut S,
    ) -> Option<()> {
        let mut reader = Reader::default();
        let binding = opened.binding;
        let window = Frame::Window(binding.clone()).encode();
        noise.send_all(stream, &window).await.ok()?;
        let ReceivedFrame::Frame(Frame::Commit(commit)) = reader.next(&mut noise, stream).await?
        else {
            return None;
        };
        let own = nonce();
        let frame = Frame::Nonce(own).encode();
        noise.send_all(stream, &frame).await.ok()?;
        let ReceivedFrame::Frame(Frame::Reveal(theirs)) = reader.next(&mut noise, stream).await?
        else {
            return None;
        };
        let handshake_hash = noise.handshake_hash();
        let target = self.keys.public();
        let exchange = Exchange {
            binding: &binding,
            device_key: opened.phone.as_bytes(),
            target_key: target.as_bytes(),
            mode,
            handshake_hash: &handshake_hash,
        };
        if !exchange.verify_reveal(&commit, &own, &theirs) {
            return None;
        }
        let transcript_hash = exchange.transcript_hash(&commit, &own, &theirs);
        reader.decoder.open_attestation_slot(Class::Phone).ok()?;
        let attempt = Attempt {
            window: binding.window,
            transcript_hash,
        };
        let shown = code(&transcript_hash).render();
        let (ends, mut end) = unbounded_channel();
        lock(&self.state).comparing = Some(Comparing {
            code: shown.clone(),
            ends,
        });
        self.log.push(Seen::Comparing(shown));
        let offered_by = opened.offered_by.as_ref().and_then(Weak::upgrade);
        let tell = |news| {
            if let Some(computer) = &offered_by {
                FakeComputer(computer.clone()).hears(target, news);
            }
        };
        tell(News::Code(attempt));
        let granted = self
            .both_say(&mut reader, &mut noise, stream, &mut end)
            .await;
        // Whoever has got as far as a code can ask later how it ended.
        let slip = {
            let mut state = lock(&self.state);
            if granted == Some(true) {
                state.phones.insert(opened.phone);
            }
            state.kept.push(Kept {
                phone: opened.phone,
                attempt,
                granted: granted == Some(true),
            });
            state.slip
        };
        let outcome = match granted {
            Some(true) => {
                let named = match slip {
                    Slip::NamesAnother => nonce(),
                    _ => *target.as_bytes(),
                };
                Some(Outcome::Granted {
                    target_key: named,
                    machine_id: None,
                })
            }
            Some(false) => Some(Outcome::NotGranted),
            None => None,
        };
        if let Some(outcome) = outcome
            && slip != Slip::LosesTheAnswer
        {
            let frame = Frame::Result(outcome).encode();
            let _ = noise.send_all(stream, &frame).await;
        }
        tell(News::Over(granted == Some(true)));
        Some(())
    }

    /// Waits for both people. `None` when it broke off before that.
    async fn both_say<S: AsyncRead + AsyncWrite + Unpin>(
        &self,
        reader: &mut Reader,
        noise: &mut NoiseSession,
        stream: &mut S,
        end: &mut UnboundedReceiver<End>,
    ) -> Option<bool> {
        let (mut here, mut there) = (None, None);
        while here != Some(false) && (here.is_none() || there.is_none()) {
            tokio::select! {
                biased;
                end = end.recv() => match end? {
                    End::Confirms(yes) => here = here.or(Some(yes)),
                    End::Says(why) => {
                        let _ = noise.send_all(stream, &Frame::Bye(why).encode()).await;
                        return None;
                    }
                    End::HangsUp => return None,
                },
                frame = reader.next(noise, stream) => match frame? {
                    ReceivedFrame::AndroidProof { chain } => {
                        self.log.push(Seen::Certificates(chain));
                    }
                    ReceivedFrame::Frame(Frame::Match(same)) => {
                        self.log.push(Seen::CodesMatch(same));
                        if !same {
                            return None;
                        }
                        there = Some(true);
                    }
                    _ => return None,
                },
            }
        }
        here
    }

    /// The phone asks how one has ended.
    async fn says_what_became<S: AsyncRead + AsyncWrite + Unpin>(
        &self,
        phone: PublicKey,
        mut noise: NoiseSession,
        stream: &mut S,
    ) {
        let mut reader = Reader::default();
        let asked = reader.next(&mut noise, stream).await;
        let Some(ReceivedFrame::Frame(Frame::Status(attempt))) = asked else {
            return;
        };
        self.log.push(Seen::AskedAgain);
        let granted = (lock(&self.state).kept.iter())
            .any(|its| its.phone == phone && its.attempt == attempt && its.granted);
        let outcome = if granted {
            Outcome::Granted {
                target_key: *self.keys.public().as_bytes(),
                machine_id: None,
            }
        } else {
            Outcome::NotGranted
        };
        let frame = Frame::Result(outcome).encode();
        let _ = noise.send_all(stream, &frame).await;
    }
}
