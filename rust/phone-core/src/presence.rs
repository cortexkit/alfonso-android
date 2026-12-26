//! Where the person is: what each computer has to hear of it, and when.
//!
//! A computer decides whether an alert goes to the phone or to the screen beside the person. While the last word that it has heard says
//! that somebody has the app in front of them, the alerts go to the phone. **So the worst that can happen here is an old "in front" that
//! nothing takes back.** It holds for two minutes at most, because each word ends by itself, and the rules are there to keep it shorter.
//!
//! | What | When it goes |
//! |---|---|
//! | in front, also with another chat | when nothing has changed for [`SETTLES`], so a walk through three chats is one word |
//! | the same once more | every [`AGAIN`], before it ends by itself |
//! | in the back, locked | at once, and not again: when it ends, the computer sends to the phone anyway |
//! | the same after it was lost | after [`ONCE_MORE`], [`TIMES`] times at most, because nothing else would come behind it |
//! | whatever is true just now | at once to a computer with a new session, and to one whose service has just come back |
//!
//! After a refusal nothing goes to this computer any more in the same session.
//!
//! This only decides. That there's never a second word under way to a computer, and never an old one behind a newer one, is the matter of
//! [`Owed::Here`](phone_changes::Owed::Here). It has no clock and no connection.

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use phone_changes::{HereHeard, PersonIs};
use phone_feature::Offer;
use phone_views::{ComputerKey, Millis};
use phone_wire::PRESENCE_REPORT;
use phone_wire::services::CINGULATE;

use crate::clock::Time;
use crate::doing::Number;
use crate::driver::SessionId;
use crate::kotlin::{Note, View};
use crate::work::Work;

/// A new page or chat is told when nothing has changed for this long.
const SETTLES: Millis = 500;

/// "In front" is said again after this time. A word holds for [`PERSON_HOLDS`](phone_wire::PERSON_HOLDS), and the rest is for the way.
const AGAIN: Millis = 90_000;

/// A lost "in the back" or "locked" goes once more after this time.
const ONCE_MORE: Millis = 5_000;

/// So many times.
const TIMES: u32 = 2;

/// Where the person is, and who has heard it.
#[derive(Default)]
pub(crate) struct Presence {
    /// `None` until somebody has said it for the first time.
    person: Option<PersonIs>,
    /// A change waits until this moment for the next one.
    settles_at: Option<Millis>,
    computers: BTreeMap<Number, Computer>,
    /// The last word to each computer, also after its session.
    told: BTreeMap<Number, Told>,
    /// Something in `told` is new.
    has_news: bool,
}

/// A computer with a session that everybody may use.
struct Computer {
    session: SessionId,
    /// It takes words at the moment.
    listens: bool,
    has_refused: bool,
    said: Option<Said>,
}

/// The last word to a computer in this session.
struct Said {
    person: PersonIs,
    /// The same goes again then.
    again_at: Option<Millis>,
    /// How often it was said once more because it was lost.
    repeats: u32,
}

/// What a computer was told last.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Told {
    pub person: PersonIs,
    pub at: Millis,
    /// `None` while it's on its way.
    pub heard: Option<HereHeard>,
}

impl Presence {
    /// The person is here now. It can be said as often as one likes.
    pub fn person_is(&mut self, person: PersonIs, now: Millis) {
        if self.person.as_ref() == Some(&person) {
            return;
        }
        let is_in_front = matches!(person, PersonIs::InFront { .. });
        self.settles_at = is_in_front.then(|| now.saturating_add(SETTLES));
        self.person = Some(person);
        for said in self
            .computers
            .values_mut()
            .filter_map(|its| its.said.as_mut())
        {
            if !matches!(said.person, PersonIs::InFront { .. }) {
                // It isn't true any more, so nobody needs it once more.
                said.again_at = None;
            }
        }
    }

    /// These computers take a word now: all that have a session which everybody may use, and that offer it.
    pub fn listen(&mut self, now: &[(Number, SessionId)]) {
        for (number, computer) in &mut self.computers {
            if computer.listens && !now.contains(&(*number, computer.session)) {
                computer.listens = false;
                computer.said = None;
                // Nobody says any more what became of it.
                if let Some(told) = self.told.get_mut(number)
                    && told.heard.is_none()
                {
                    told.heard = Some(HereHeard::Lost);
                    self.has_news = true;
                }
            }
        }
        for (number, session) in now {
            let computer = self.computers.entry(*number).or_insert(Computer {
                session: *session,
                listens: true,
                has_refused: false,
                said: None,
            });
            if computer.session != *session {
                *computer = Computer {
                    session: *session,
                    listens: true,
                    has_refused: false,
                    said: None,
                };
            }
            computer.listens = true;
        }
    }

    /// Only these computers are paired.
    pub fn are_paired(&mut self, paired: &[(Number, ComputerKey)]) {
        let is_paired = |number: &Number| paired.iter().any(|(its, _)| its == number);
        self.computers.retain(|number, _| is_paired(number));
        let before = self.told.len();
        self.told.retain(|number, _| is_paired(number));
        self.has_news |= self.told.len() != before;
    }

    /// What has become of the last word to this computer. Gives the code of a refusal, once for each session.
    pub fn was_heard(&mut self, number: Number, heard: HereHeard, now: Millis) -> Option<String> {
        if let Some(told) = self.told.get_mut(&number) {
            told.heard = Some(heard.clone());
            self.has_news = true;
        }
        let computer = self.computers.get_mut(&number)?;
        match heard {
            HereHeard::Taken => {}
            HereHeard::Refused(code) => {
                return (!std::mem::replace(&mut computer.has_refused, true)).then_some(code);
            }
            HereHeard::Lost => {
                if let Some(said) = &mut computer.said
                    && !matches!(said.person, PersonIs::InFront { .. })
                    && Some(&said.person) == self.person.as_ref()
                    && said.repeats < TIMES
                {
                    said.again_at = Some(now.saturating_add(ONCE_MORE));
                }
            }
        }
        None
    }

    /// Everybody who has to hear something now, and where the person is. It counts as said from then on.
    ///
    /// `is_quiet` says that nothing else waits to be heard. Android can stop the app for an hour, and then the word that the person has
    /// left stands in the queue behind others. So what only the time brings is said when the queue is empty, or an "in front" that
    /// is long over would go out once more.
    pub fn due(&mut self, is_quiet: bool, now: Millis) -> Option<(Vec<Number>, PersonIs)> {
        let person = self.person.clone()?;
        let has_come = |at: Millis| is_quiet && at <= now;
        let has_settled = self.settles_at.is_none_or(has_come);
        let mut numbers = Vec::new();
        for (number, computer) in &mut self.computers {
            if !computer.listens || computer.has_refused {
                continue;
            }
            let repeats = match &computer.said {
                None => 0,
                Some(said) if said.again_at.is_some_and(has_come) => {
                    let is_lost = !matches!(said.person, PersonIs::InFront { .. });
                    said.repeats + u32::from(is_lost)
                }
                Some(said) if has_settled && said.person != person => 0,
                Some(_) => continue,
            };
            let is_in_front = matches!(person, PersonIs::InFront { .. });
            computer.said = Some(Said {
                person: person.clone(),
                again_at: is_in_front.then(|| now.saturating_add(AGAIN)),
                repeats,
            });
            let told = Told {
                person: person.clone(),
                at: now,
                heard: None,
            };
            self.told.insert(*number, told);
            self.has_news = true;
            numbers.push(*number);
        }
        if has_settled {
            self.settles_at = None;
        }
        (!numbers.is_empty()).then_some((numbers, person))
    }

    /// When [`due`](Self::due) has something to say, unless something changes before. `None` while nobody listens, and while everybody
    /// knows that the person is in the back.
    pub fn wake_at(&self) -> Option<Millis> {
        let listens = |its: &&Computer| its.listens && !its.has_refused;
        let times = self.computers.values().filter(listens).flat_map(|its| {
            let said = its.said.as_ref();
            let is_news = said.is_some_and(|said| Some(&said.person) != self.person.as_ref());
            let settles_at = self.settles_at.filter(|_| is_news);
            [settles_at, said.and_then(|said| said.again_at)]
        });
        times.flatten().min()
    }

    /// The last word to each computer, if one of them is new since the last call.
    pub fn take_told(&mut self) -> Option<&BTreeMap<Number, Told>> {
        std::mem::take(&mut self.has_news).then_some(&self.told)
    }
}

/// What a computer was told last about where the person is. Only the test program with real computers asks for it.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToldPerson {
    /// The computer.
    pub computer: ComputerKey,
    /// Where the person was.
    pub person: PersonIs,
    /// What has become of the word. `None` while it's on its way.
    pub heard: Option<HereHeard>,
    /// When it left, on the clock that also runs while the phone sleeps.
    pub at: Millis,
}

impl Work {
    /// Tells the computers where the person is, if they have to hear it. To be said after everything else of a turn, because each of the
    /// others can still change what is uppermost.
    pub(crate) fn look_at_presence(&mut self, is_quiet: bool, now: Time) {
        // Invented computers send no alerts.
        if self.is_a_demo() {
            return;
        }
        let person = self.where_the_person_is();
        self.presence.person_is(person, now.steady);
        let listen = self.who_listens();
        self.presence.listen(&listen);
        if let Some((numbers, person)) = self.presence.due(is_quiet, now.steady) {
            for number in numbers {
                self.doing(|doing| doing.says_where_the_person_is(number, &person, now.now()));
            }
            self.carry(now);
        }
        self.notes_what_was_told();
    }

    fn where_the_person_is(&self) -> PersonIs {
        // While a pairing runs, the app also counts as in front. But then the person types on the computer.
        let is_android_over_it = self.is_away_for_a_moment() && self.is_checking();
        if self.is_locked {
            PersonIs::Locked
        } else if self.is_in_front() || is_android_over_it {
            let chatting = self.chats.chatting.as_ref();
            let is_read = self.view == View::Chat && !self.features.hides_the_chat();
            let fonso = chatting
                .filter(|_| is_read)
                // The notices of a Fonso are read in its chat, and not in what somebody has written who works for it.
                .and_then(|chatting| chatting.whose_is_open()?.fonso());
            PersonIs::InFront {
                chat_of: fonso.map(|fonso| fonso.as_str().to_owned()),
            }
        } else {
            PersonIs::InBack
        }
    }

    /// Nobody while the phone leaves its account: nothing goes out then. If the person changes their mind, everybody hears it anew.
    fn who_listens(&self) -> Vec<(Number, SessionId)> {
        let (Some(meeting), Some(doing)) = (&self.meeting, &self.doing) else {
            return Vec::new();
        };
        if self.is_leaving() || self.ending.is_some() {
            return Vec::new();
        }
        let sessions = doing.sessions_for_all().iter().filter_map(|number| {
            let session = meeting.session_of(*number)?;
            let offers = self.features.offered_in(Some(session.0)).offers;
            let takes_it = offers.of(CINGULATE, PRESENCE_REPORT) == Offer::Yes;
            takes_it.then_some((*number, session))
        });
        sessions.collect()
    }

    /// A computer has heard where the person is, or hasn't. **The person never hears of it.**
    pub(crate) fn was_heard_where_the_person_is(
        &mut self,
        number: Number,
        heard: HereHeard,
        now: Time,
    ) {
        let refused = self.presence.was_heard(number, heard, now.steady);
        let computer = self.meeting.as_ref().and_then(|its| its.key_of(number));
        if let (Some(code), Some(computer)) = (refused, computer) {
            self.note(Note::PresenceRefused(computer, code));
        }
    }

    fn notes_what_was_told(&mut self) {
        let Some(told) = self.presence.take_told() else {
            return;
        };
        let all = told.iter().filter_map(|(number, told)| {
            Some(ToldPerson {
                computer: self.meeting.as_ref()?.key_of(*number)?,
                person: told.person.clone(),
                heard: told.heard.clone(),
                at: told.at,
            })
        });
        self.shared.was_told_where_the_person_is(all.collect());
    }
}
