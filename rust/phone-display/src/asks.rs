//! Who is asked for what, and what is on its way.

use std::collections::{BTreeMap, HashSet};

use phone_merge::{ComputerKey, Millis};

use crate::events::{Action, Digest, Pin, QuestionId};
use crate::limits::{CALL, PINS, REPORT, TEMPLATES};
use crate::reply::{ask_template, ask_views};
use crate::turn::Turn;

/// What a question is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum About {
    Views {
        pins: Vec<Pin>,
        /// Those that the phone had then. An answer says nothing about them if there is nothing better.
        held: HashSet<Pin>,
    },
    Template(Digest),
}

#[derive(Debug)]
pub(crate) struct Asked {
    pub computer: ComputerKey,
    pub about: About,
    until: Millis,
}

#[derive(Debug, Default)]
pub(crate) struct Asks {
    /// These answer.
    up: HashSet<ComputerKey>,
    away: BTreeMap<QuestionId, Asked>,
    /// These computers couldn't give these templates. They are asked again in their next session, or when a chat is opened.
    without: HashSet<(ComputerKey, Digest)>,
}

impl Asks {
    pub fn answers(&mut self, computer: ComputerKey) {
        // A new session, and nobody has said that the old one is over.
        self.silent(&computer);
        self.ask_anew(&computer);
        self.up.insert(computer);
    }

    /// Everything that was asked there is over. It's asked again once the computer is back.
    pub fn silent(&mut self, computer: &ComputerKey) {
        self.up.remove(computer);
        self.away.retain(|_, asked| asked.computer != *computer);
    }

    pub fn all_silent(&mut self) {
        self.up.clear();
        self.away.clear();
    }

    pub fn ask_anew(&mut self, computer: &ComputerKey) {
        self.without.retain(|(its, _)| its != computer);
    }

    pub fn takes(&mut self, question: QuestionId) -> Option<Asked> {
        self.away.remove(&question)
    }

    pub fn gave_no_template(&mut self, computer: ComputerKey, digest: Digest) {
        self.without.insert((computer, digest));
    }

    /// The questions whose end nobody has reported for too long.
    pub fn overdue(&mut self, turn: &mut Turn) -> Vec<Asked> {
        let mut gone = Vec::new();
        for (question, asked) in &self.away {
            if turn.is_overdue(asked.until) {
                gone.push(*question);
            }
        }
        let gone = gone.iter();
        gone.filter_map(|question| self.away.remove(question))
            .collect()
    }

    /// The machine wants to be woken when the first question is overdue.
    pub fn wait(&self, turn: &mut Turn) {
        if let Some(until) = self.away.values().map(|asked| asked.until).min() {
            turn.wake_at(until);
        }
    }

    /// Whether this computer answers.
    pub fn is_up(&self, computer: &ComputerKey) -> bool {
        self.up.contains(computer)
    }

    /// Whether this computer couldn't give this template.
    pub fn is_without(&self, computer: &ComputerKey, digest: &Digest) -> bool {
        (self.without.iter()).any(|(its, one)| its == computer && one == digest)
    }

    fn is_pin_away(&self, pin: &Pin) -> bool {
        let mut away = self.away.values();
        away.any(|asked| matches!(&asked.about, About::Views { pins, .. } if pins.contains(pin)))
    }

    fn is_template_away(&self, digest: &Digest) -> bool {
        let mut away = self.away.values();
        away.any(|asked| matches!(&asked.about, About::Template(its) if its == digest))
    }

    /// Asks a computer for the first of these pins that nobody is asked for yet, in one question at a time. `held` says which
    /// revision the phone has.
    pub fn ask_views(
        &mut self,
        computer: &ComputerKey,
        pins: impl Iterator<Item = Pin>,
        held: impl Fn(&Pin) -> Option<u64>,
        turn: &mut Turn,
    ) {
        let mut away = self.away.values();
        let is_busy = away
            .any(|asked| asked.computer == *computer && matches!(asked.about, About::Views { .. }));
        if is_busy || !self.up.contains(computer) {
            return;
        }
        let mut due: Vec<Pin> = pins.filter(|pin| !self.is_pin_away(pin)).collect();
        // Those that the phone knows nothing of are waited for.
        due.sort_by_key(|pin| held(pin).is_some());
        due.truncate(PINS);
        if due.is_empty() {
            return;
        }
        let revisions = (due.iter()).filter_map(|pin| Some((pin.clone(), held(pin)?)));
        let revisions: BTreeMap<Pin, u64> = revisions.collect();
        let ask = ask_views(&due, &revisions);
        let about = About::Views {
            held: revisions.into_keys().collect(),
            pins: due,
        };
        self.send(computer, about, ask, turn);
    }

    /// Asks a computer for the first of these templates that nobody is asked for yet, a few at the same time.
    pub fn ask_templates(
        &mut self,
        computer: &ComputerKey,
        digests: impl Iterator<Item = Digest>,
        turn: &mut Turn,
    ) {
        if !self.up.contains(computer) {
            return;
        }
        let away = self.away.values().filter(|asked| {
            asked.computer == *computer && matches!(asked.about, About::Template(_))
        });
        let free = TEMPLATES.saturating_sub(away.count());
        let due: Vec<Digest> = digests
            .filter(|digest| {
                let place = (computer.clone(), digest.clone());
                !self.is_template_away(digest) && !self.without.contains(&place)
            })
            .take(free)
            .collect();
        for digest in due {
            let ask = ask_template(&digest);
            self.send(computer, About::Template(digest), ask, turn);
        }
    }

    fn send(
        &mut self,
        computer: &ComputerKey,
        about: About,
        ask: crate::events::Ask,
        turn: &mut Turn,
    ) {
        let question = turn.question_number();
        let until = turn.after(CALL + REPORT);
        let asked = Asked {
            computer: computer.clone(),
            about,
            until,
        };
        self.away.insert(question, asked);
        turn.act(Action::Ask {
            question,
            computer: computer.clone(),
            ask,
            time: CALL,
        });
    }
}
