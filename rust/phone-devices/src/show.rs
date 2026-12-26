//! Makes the facts that the screens show.

use cortexkit_fed_client::approvals::Card;

use crate::cards;
use crate::events::Millis;
use crate::facts::{
    Approvals, Arrival, CardRow, Check, Deletion, Key, Kind, Page, Replaced, Row, Section, State,
};
use crate::machine::{Devices, Known, Open};
use crate::private::Digits;

impl Devices {
    /// The section "Account" of the bell, as it is now.
    pub fn section(&self) -> Section {
        let Some(known) = &self.member else {
            return Section {
                rows: Vec::new(),
                count: 0,
                check: Check::NotYet,
                nothing_waits: false,
            };
        };
        let rows = known.rows(self.turn.now.real);
        let check = known.reads.check();
        Section {
            count: u32::try_from(rows.len()).unwrap_or(u32::MAX),
            nothing_waits: rows.is_empty() && check == Check::Checked,
            rows,
            check,
        }
    }

    /// What the open page shows now. `None` if none is open.
    pub fn page(&self) -> Option<Page> {
        let known = self.member.as_ref()?;
        let open = known.open.as_ref()?;
        Some(known.page(open, self.turn.now.real))
    }

    /// The deletion of the account, for its row and for its page. It's there as long as one waits, and after its end until
    /// [`Event::DeletionSeen`](crate::Event::DeletionSeen).
    pub fn deletion(&self) -> Option<Deletion> {
        self.member.as_ref()?.deletions.facts(self.turn.now.real)
    }

    /// What is shown after a tap on an alert until there's a place to go. `None` if there was none, or it has led somewhere.
    pub fn arrival(&self) -> Option<Arrival> {
        self.target.as_ref().map(|target| target.arrival)
    }

    /// How this phone stands with its approval key, for the settings. The page of a card has the same.
    pub fn approvals(&self) -> Approvals {
        self.member.as_ref().map_or(
            Approvals {
                key: Key::NotLooked,
                is_setting_up: false,
                line: None,
            },
            Known::approvals,
        )
    }
}

impl Known {
    fn approvals(&self) -> Approvals {
        Approvals {
            key: self.key,
            is_setting_up: self.set_up.is_some(),
            line: self.set_up_line,
        }
    }

    fn rows(&self, real: Millis) -> Vec<Row> {
        let mut rows = Vec::with_capacity(self.count_rows());
        rows.extend(self.deletions.waits().map(|_| Row::Deletion));
        for kind in [Kind::Removal, Kind::Link, Kind::Device] {
            let cards = self.held.iter().filter(|held| held.id.kind == kind);
            rows.extend(cards.map(|held| {
                Row::Card(CardRow {
                    id: held.id.clone(),
                    about: cards::about(&held.card),
                    who: cards::who(&held.card, &self.own_device),
                    name: cards::name(&held.card),
                    silence: cards::silence(&held.card, real),
                })
            }));
            let unreadable = self.unreadable.iter().filter(|(of, _)| *of == kind);
            rows.extend(unreadable.map(|(kind, id)| Row::Unreadable {
                kind: *kind,
                id: id.clone(),
            }));
        }
        rows
    }

    fn page(&self, open: &Open, real: Millis) -> Page {
        let card = &open.card;
        let state = self.state(open);
        let has_ended = matches!(state, State::Ended(_));
        Page {
            id: open.id.clone(),
            version: open.version,
            about: cards::about(card),
            who: cards::who(card, &self.own_device),
            name: cards::name(card),
            sign_in: cards::sign_in(card),
            system: cards::system(card),
            asked: cards::asked(card),
            joins_as_whole_computer: cards::is_whole_computer(card),
            replaces: self.replaces(card),
            silence: (!has_ended).then(|| cards::silence(card, real)),
            code: self.code(card),
            state,
            no: self.no(open),
            yes: self.yes(open),
            line: open.line,
            check: self.reads.check(),
            approvals: self.approvals(),
        }
    }

    fn replaces(&self, card: &Card) -> Option<Replaced> {
        let old = cards::predecessor(card)?;
        let key = (old.device_id.clone(), old.approval_fingerprint.clone());
        Some(Replaced {
            name: self.names.get(&key).cloned(),
            is_computer: cards::is_machine(card),
        })
    }

    /// The code to be shown, which only a removal has.
    fn code(&self, card: &Card) -> Option<Digits> {
        if !matches!(card, Card::Removal(_)) || self.same_device_joins(card) {
            return None;
        }
        cards::digits(card).map(|digits| Digits(digits.to_owned()))
    }
}
