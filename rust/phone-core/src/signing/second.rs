//! The phone's second key, which signs a single everyday permission without asking the person.
//!
//! The first key introduces it once, by signing a statement with the finger that the person gives for the first such permission. The
//! statement names no computer, so it's kept with both signatures and the certificates, and each computer gets the same four things.
//!
//! **The second key has signed the statement before that, right after Android has made it.** With this it shows a computer that the phone has
//! it. It's the only thing that it ever signs without a card on the screen, and it allows nothing: no computer takes the statement without
//! the first key's signature. Until its own signature is there and right, no card hears of the key.
//!
//! | When | What |
//! |---|---|
//! | a card is open on which a tap would be enough, its computer knows the first key, and there's no second one | the computer is asked whether it takes one. If so, a line in `sent.db` says that Android may have one, Android makes it, and it signs the statement |
//! | the finger has introduced it | it's kept, and then the card's computer gets it |
//! | a session begins, and it was introduced before | [`TAP_KEY_STATUS`], and the four things again if the computer has none or another |
//!
//! In a session all of this comes after the first key's own steps, those at the vault included, however they end. Only for a card that is
//! open and could use it the vault isn't waited for.
//!
//! **What a computer refuses is refused for this session.** Nothing of it is kept, so a computer that takes the key later gets it by
//! itself.
//!
//! **It goes with the first key.** As soon as that one is gone, is another one, or can't exist because there's no screen lock, Android
//! deletes the second. When Android just doesn't answer, nothing is deleted, and the second one signs nothing until the first is known to be
//! there.

use phone_approval::phone_signed::{Introduction, PublicKey};
use phone_approval::{Introduce, Introduced, SecondKey};
use phone_store::TapKey;
use phone_wire::{TAP_KEY_REGISTER, TAP_KEY_STATUS, TapKeyReason, TapKeyRefusal, tap_key};

use super::*;

/// What there is of the second key.
#[derive(Default)]
pub(super) enum Second {
    /// None that could be used.
    #[default]
    None,
    /// The storage writes that there may be one, and then Android makes it.
    Making,
    /// Android couldn't make one, or the one that it has made couldn't sign its statement. It's tried again with the next card.
    Failed,
    /// Android has made it, and has it sign its statement.
    Proving(Box<New>),
    /// It has signed that, and nobody has introduced it.
    Made(Box<New>),
    /// It's introduced, and that's being written down.
    Keeping(PublicKey, Box<TapKey>),
    Kept(PublicKey, Box<TapKey>),
    /// Android deletes it.
    Going,
}

/// A second key that the first one hasn't introduced yet.
pub(super) struct New {
    public: PublicKey,
    chain: Vec<Vec<u8>>,
    /// It names this key and the first one that was there when it was made.
    statement: Vec<u8>,
    /// Its own signature of that. Empty as long as it's awaited.
    own_signature: Vec<u8>,
}

/// How far it is at one computer, in one session.
#[derive(Debug)]
pub(super) struct AtComputer {
    part: Part,
    /// The computer has answered the question for it, so it takes such keys.
    is_offered: bool,
    /// It has asked for the first key once more, because it doesn't have that one any more.
    has_sent_back: bool,
}

impl AtComputer {
    pub fn new(now: Millis) -> Self {
        Self {
            part: Part::new(Step::Due(now)),
            is_offered: false,
            has_sent_back: false,
        }
    }

    /// The computer offers other operations now.
    pub fn offers_others(&mut self, now: Millis) {
        if self.part.step == Step::Stopped(Again::Once) {
            self.part.begins_again(now);
        }
    }
}

/// Whether the first key's own steps are over at the vault, in whatever way.
fn is_over_at_the_vault(session: &InSession) -> bool {
    let vault = &session.at_vault;
    vault.vain > 0 || matches!(vault.step, Step::Done | Step::Stopped(_))
}

impl InSession {
    /// Whether this computer is asked about the second key now.
    fn needs_the_second(&self, second: &Second, is_for_a_card: bool) -> bool {
        let is_kept = matches!(second, Second::Kept(..));
        self.at_computer.is_done() && (is_for_a_card || is_kept && is_over_at_the_vault(self))
    }
}

impl Signers {
    /// What was found at the start. `None` when Android was never asked for one, and without a content nobody has introduced it.
    pub fn second_was_found(&mut self, found: Option<TapKey>) {
        let public = found.as_ref().and_then(|key| PublicKey::new(&key.public));
        if let Some((public, key)) = public.zip(found) {
            self.second = Second::Kept(public, Box::new(key));
        }
        self.is_second_of_this_first();
    }

    /// The computer whose open card has something on it for which a tap would be enough.
    pub fn a_tap_would_do_at(&mut self, computer: Option<Number>) {
        self.tap_at = computer;
    }

    /// Another first key hasn't introduced it, and no computer would take it then.
    pub(super) fn is_second_of_this_first(&mut self) {
        let (public, statement) = match &self.second {
            Second::Proving(new) | Second::Made(new) => (&new.public, &new.statement),
            Second::Keeping(public, its) | Second::Kept(public, its) => (public, &its.statement),
            Second::None | Second::Making | Second::Failed | Second::Going => return,
        };
        let is_there = matches!(self.key, Key::There(_));
        if is_there && self.statement_for(public, statement).is_none() {
            self.second_goes();
        }
    }

    /// The statement of this second key, if these are its bytes with the first key that is there now.
    fn statement_for(&self, public: &PublicKey, bytes: &[u8]) -> Option<Introduction> {
        let Key::There(first) = &self.key else {
            return None;
        };
        Introduction::new(&first.public, public).filter(|its| its.bytes() == bytes)
    }

    /// The first key is gone, or the phone lets its keys go. Android deletes the second one with it.
    pub fn second_goes(&mut self) {
        if matches!(self.second, Second::None | Second::Failed | Second::Going) {
            return;
        }
        self.second = Second::Going;
        self.does.push(Does::DeleteTheSecond);
    }

    /// Android has deleted it, or couldn't. Then its line stays, and it goes when the person signs out.
    pub fn second_was_deleted(&mut self) {
        if matches!(self.second, Second::Going) {
            self.second = Second::None;
        }
    }

    /// Android can't use it any more. The next everyday yes makes another one.
    pub fn second_is_gone(&mut self) {
        if matches!(self.second, Second::Kept(..) | Second::Made(..)) {
            self.second = Second::None;
            self.does.push(Does::ForgetTheSecond);
        }
    }

    pub fn second_is_wanted(&self) -> bool {
        matches!(self.second, Second::Making)
    }

    /// Android has made it, or couldn't. One that comes after its first key has gone is deleted already.
    pub fn second_was_made(&mut self, made: Option<OwnKey>) {
        if !matches!(self.second, Second::Making) {
            return;
        }
        self.second = Second::Failed;
        let (Some(made), Key::There(first)) = (made, &self.key) else {
            return;
        };
        if let Some(statement) = Introduction::new(&first.public, &made.public)
            && !made.chain.is_empty()
        {
            let statement = statement.bytes().to_vec();
            self.does.push(Does::SignTheStatement(statement.clone()));
            self.second = Second::Proving(Box::new(New {
                public: made.public,
                chain: made.chain,
                statement,
                own_signature: Vec::new(),
            }));
        }
    }

    /// It has signed its statement, or couldn't. Then it's as if Android couldn't have made it.
    pub fn second_has_signed(&mut self, signature: Option<&[u8]>) {
        self.second = match std::mem::take(&mut self.second) {
            Second::Proving(mut new) => {
                let statement = self.statement_for(&new.public, &new.statement);
                let its = statement.zip(signature);
                match its.and_then(|(its, by)| its.signed(by, &new.public).ok()) {
                    Some(signature) => {
                        new.own_signature = signature;
                        Second::Made(new)
                    }
                    None => Second::Failed,
                }
            }
            // The first key has changed meanwhile, and this one is being deleted.
            other => other,
        };
    }

    /// The finger has introduced it. `false` when that's of no use, because the key is another one by now or no computer would take it.
    pub fn second_is_introduced(&mut self, by: Introduce) -> bool {
        let Second::Made(new) = &self.second else {
            return false;
        };
        if new.public != by.key || new.statement != by.statement {
            return false;
        }
        let key = Box::new(TapKey {
            public: new.public.to_bytes(),
            chain: new.chain.clone(),
            statement: by.statement,
            signature: by.signature,
            own_signature: new.own_signature.clone(),
        });
        // Without certificates that can be sent, there's nothing that a computer would take.
        if params_of(&key).is_none() {
            return false;
        }
        self.does.push(Does::KeepTheSecond(key.clone()));
        self.second = Second::Keeping(new.public.clone(), key);
        true
    }

    /// It's written down, or it couldn't be. Then nobody hears of it: with the end of the app nobody could bring it anywhere any more.
    pub fn second_was_kept(&mut self, is_kept: bool, now: Millis) {
        match std::mem::take(&mut self.second) {
            Second::Keeping(public, key) if is_kept => {
                self.second = Second::Kept(public, key);
                for (number, session) in &mut self.sessions {
                    let is_waited_for = self.tap_at == Some(*number);
                    if is_waited_for && session.tap.is_offered && session.at_computer.is_done() {
                        // It was asked a moment ago whether it takes one, and somebody waits for this.
                        self.does
                            .extend(brings_the_second(*number, session, &self.second));
                    } else {
                        session.tap.part.begins_again(now);
                    }
                }
            }
            Second::Keeping(public, key) => {
                self.second = Second::Made(Box::new(New {
                    public,
                    chain: key.chain,
                    statement: key.statement,
                    own_signature: key.own_signature,
                }));
            }
            other => self.second = other,
        }
    }

    /// The answer to the question whether a computer has it, or that there is none.
    pub fn second_was_looked_for(
        &mut self,
        number: Number,
        run: Run,
        answer: Option<Answer>,
        now: Millis,
    ) {
        let own = self.own_device.as_deref();
        let Some(session) = self.sessions.get_mut(&number) else {
            return;
        };
        if session.run != run {
            return;
        }
        let said = match &answer {
            None => return is_in_vain(&mut session.tap.part, NotHere::NotAccepted, now),
            // An older computer doesn't know the question.
            Some(Answer::Refused { .. }) => None,
            Some(Answer::Body(body)) => read_consent_key(body).ok(),
        };
        let said = said.filter(|said| facts_of(said, &session.computer, own).is_some());
        let Some(said) = said else {
            return (session.tap.part).stops(NotHere::NotAccepted, Again::Once);
        };
        session.tap.is_offered = true;
        match &self.second {
            Second::Kept(public, _) if has_this(&said, public) => session.tap.part.is_known(),
            Second::Kept(..) => {
                let does = brings_the_second(number, session, &self.second);
                self.does.extend(does);
            }
            // There's nothing to bring yet.
            _ => session.tap.part.step = Step::Stopped(Again::Never),
        }
    }

    /// The end of a registration of the second key.
    pub(super) fn second_was_registered(&mut self, number: Number, end: &ChangeEnd, now: Millis) {
        let own = self.own_device.as_deref();
        let (Some(session), Second::Kept(public, _)) =
            (self.sessions.get_mut(&number), &self.second)
        else {
            return;
        };
        let refused = match end {
            ChangeEnd::Ran(Answer::Body(body)) => {
                let said = read_consent_key(body).ok();
                let is_it = said.is_some_and(|said| {
                    has_this(&said, public) && facts_of(&said, &session.computer, own).is_some()
                });
                match is_it {
                    true => session.tap.part.is_known(),
                    false => (session.tap.part).stops(NotHere::NotAccepted, Again::Never),
                }
                return;
            }
            ChangeEnd::Ran(Answer::Refused { code, detail, .. }) => {
                (code.clone(), detail.as_deref().and_then(read_refused_key))
            }
            ChangeEnd::DidNotRun(NotRun::NotOffered | NotRun::TooLarge) => {
                return (session.tap.part).stops(NotHere::NotAccepted, Again::Once);
            }
            // The same four things once more change nothing. Whether they have arrived, the next question says.
            ChangeEnd::DidNotRun(_) | ChangeEnd::Unknown(_) => {
                return is_in_vain(&mut session.tap.part, NotHere::NotAccepted, now);
            }
        };
        let (code, reason) = refused;
        let misses_the_first = TapKeyRefusal::from(code.clone()) == TapKeyRefusal::Refused
            && (reason.clone().map(TapKeyReason::from)).is_some_and(|reason| {
                matches!(
                    reason,
                    TapKeyReason::NoApprovalKey | TapKeyReason::OtherApprovalKey
                )
            });
        if misses_the_first && !session.tap.has_sent_back {
            // It has lost the first key since that was looked for. So that one goes first, and then this one again.
            session.at_computer = Part::new(Step::Due(now));
            session.facts = None;
            session.tap.has_sent_back = true;
            session.tap.part.begins_again(now);
        } else {
            (session.tap.part).stops(NotHere::NotAccepted, Again::Never);
        }
        (self.does).push(Does::Refused(number, Where::TheSecond, code, reason));
    }

    /// Asks for what is due. It comes behind everything of the first key.
    pub(super) fn second_goes_on(&mut self, now: Millis) {
        if !matches!(self.key, Key::There(_)) {
            return;
        }
        let could = self.tap_at;
        for (number, session) in &mut self.sessions {
            let is_due = matches!(session.tap.part.step, Step::Due(at) if at <= now);
            if is_due && session.needs_the_second(&self.second, could == Some(*number)) {
                session.tap.part.step = Step::Out;
                let call = Call {
                    service: CALLOSUM,
                    operation: TAP_KEY_STATUS,
                    params: "{}".to_owned(),
                };
                let look = Does::LookForTheSecond(*number, session.run, call);
                self.does.push(look);
            }
        }
        let session = could.and_then(|number| self.sessions.get(&number));
        let is_of_use = session.is_some_and(|its| its.at_computer.is_done() && its.tap.is_offered);
        if is_of_use && matches!(self.second, Second::None) {
            self.second = Second::Making;
            self.does.push(Does::MakeTheSecond);
        }
    }

    /// When [`second_goes_on`](Self::second_goes_on) has something to do in this session.
    pub(super) fn second_is_due(&self, number: Number, session: &InSession) -> Option<Millis> {
        let is_for_a_card = self.tap_at == Some(number);
        match session.tap.part.step {
            Step::Due(at) if session.needs_the_second(&self.second, is_for_a_card) => Some(at),
            _ => None,
        }
    }

    /// Such a card was opened just now, so what Android couldn't make is tried once more.
    pub(super) fn second_is_tried_again(&mut self) {
        if matches!(self.second, Second::Failed) {
            self.second = Second::None;
        }
    }

    /// What a card of this computer hears of it.
    pub fn second(&self, number: Number) -> SecondKey {
        let session = self.sessions.get(&number);
        let session = session.filter(|its| its.at_computer.is_done());
        let (Some(session), Key::There(_)) = (session, &self.key) else {
            return SecondKey::Not;
        };
        match &self.second {
            Second::Made(new) if session.tap.is_offered => SecondKey::New(new.public.clone()),
            Second::Kept(public, _) if session.tap.part.is_done() => {
                SecondKey::Known(public.clone())
            }
            _ => SecondKey::Not,
        }
    }

    /// What has come of the introduction at this computer. `None` as long as nobody knows it.
    pub fn second_at(&self, number: Number) -> Option<Introduced> {
        match &self.second {
            Second::Keeping(..) => None,
            Second::Kept(..) => match self.sessions.get(&number)?.tap.part.step {
                Step::Done => Some(Introduced::Taken),
                Step::Stopped(_) => Some(Introduced::NotTaken),
                Step::Due(_) | Step::Out => None,
            },
            _ => Some(Introduced::NotTaken),
        }
    }
}

fn has_this(said: &ConsentKey, key: &PublicKey) -> bool {
    let its = said.fingerprint.as_deref();
    said.state != ConsentKeyState::NoKey && its == Some(key.fingerprint().as_str())
}

/// The parameters of that call. `None` if its certificates can't be sent.
fn params_of(key: &TapKey) -> Option<String> {
    tap_key(
        &key.statement,
        &key.signature,
        &key.own_signature,
        &key.chain,
    )
}

/// The call that brings a computer the four things, unchanged. **It never goes without the certificates.**
fn brings_the_second(number: Number, session: &mut InSession, second: &Second) -> Option<Does> {
    let Second::Kept(_, key) = second else {
        return None;
    };
    let Some(params) = params_of(key) else {
        (session.tap.part).stops(NotHere::NotAccepted, Again::Never);
        return None;
    };
    session.tap.part.step = Step::Out;
    let call = Call {
        service: CALLOSUM,
        operation: TAP_KEY_REGISTER,
        params,
    };
    Some(Does::Change(number, session.run, Where::TheSecond, call))
}
