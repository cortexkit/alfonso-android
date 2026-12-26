//! The state machine: takes an event, applies it, and then looks at what has to be done.

use std::collections::{BTreeMap, BTreeSet};

use crate::ends::{Done, End, Reply};
use crate::events::{
    Action, ChangeId, Command, CommandId, ComputerId, Event, Given, Millis, Now, Outcome, Untold,
};
use crate::hire::Hires;
use crate::limits::FINDING;
use crate::owed::{CardAnswer, Debts, Owed, OwedLine};
use crate::records::Publishing;
use crate::resets::{self, OpenResets, Resets};
use crate::table::{AfterADoubt, AfterAStart, Kind, Tap};
use crate::taps::OpenTap;
use crate::turn::Turn;
use crate::vault::{Asks, Card, Early, Granted, VaultEnd, VaultLine, VaultState, VaultYes};

/// What the store has kept.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// The lines of commands without a reply, of whatever kind.
    pub lines: Vec<FoundLine>,
    /// The owed things of the computers that are paired, the oldest first.
    pub owed: Vec<(ComputerId, OwedLine)>,
}

/// The line of a command without a reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundLine {
    /// The command.
    pub id: CommandId,
    /// What the line says that it does. One that isn't a [`Kind::word`] belongs to somebody else and is left alone.
    pub kind: String,
    /// The computer it went to. `None` if it isn't paired any more.
    pub computer: Option<ComputerId>,
}

/// Everything about one computer.
#[derive(Debug)]
struct Computer {
    /// There is a session.
    is_here: bool,
    is_updating: bool,
    /// The oldest first.
    taps: Vec<OpenTap>,
    /// The answers that its vault has to hear.
    asks: Asks,
    publishing: Publishing,
    debts: Debts,
}

/// Decides how a change gets to its computer, and what the person hears of it. See the [crate] for how it's used.
#[derive(Debug)]
pub struct Changes {
    turn: Turn,
    computers: BTreeMap<ComputerId, Computer>,
    hires: Hires,
    /// The uses of saved resets whose end isn't known. They concern all computers, because several can have one account.
    resets: Resets,
    untold: Vec<Untold>,
    /// The commands whose line was there at some moment since the start.
    kept: BTreeSet<CommandId>,
    /// The cards that already had to hear of a yes at the start. Their vaults have granted it, so none of them needs another
    /// one, also when it has heard meanwhile.
    granted: BTreeSet<Card>,
    /// Every yes that came before the lines from before the start. `None` once they are known.
    early: Option<Vec<Early>>,
    /// The computers that were unpaired before the lines from before the start were known. Those lines can still name them.
    gone_early: Vec<ComputerId>,
}

/// The end of a command that nobody waits for any more.
const NOBODY_KNOWS: End = End::MaybeArrived {
    looked: false,
    word: None,
};

impl Early {
    /// Nobody will say any more whether there's a line of it.
    fn gives_up(&self, turn: &mut Turn) {
        let end = match self.again {
            true => NOBODY_KNOWS,
            false => End::NotSent,
        };
        let id = self.command;
        turn.act(Action::Reply(Reply { id, end }));
    }
}

impl Changes {
    /// Begins with what the store has kept. No computer counts as connected until the first
    /// [`SessionUp`](Event::SessionUp).
    pub fn start(found: Found, now: Now) -> (Self, Vec<Action>) {
        let mut changes = Self {
            turn: Turn::new(now),
            computers: BTreeMap::new(),
            hires: Hires::default(),
            resets: Resets::default(),
            untold: Vec::new(),
            kept: BTreeSet::new(),
            granted: BTreeSet::new(),
            early: Some(Vec::new()),
            gone_early: Vec::new(),
        };
        for line in found.lines {
            let Some(kind) = Kind::from_word(&line.kind) else {
                continue;
            };
            if matches!(kind.rules().doubt, AfterADoubt::SaySo | AfterADoubt::Repeat) {
                changes.untold.push(Untold {
                    id: line.id,
                    kind,
                    computer: line.computer,
                });
            } else {
                // The page reads the thing when it's opened.
                changes.turn.act(Action::EndLine(line.id, NOBODY_KNOWS));
            }
        }
        if !changes.untold.is_empty() {
            changes.tell();
        }
        for (computer, line) in found.owed {
            let known = of(&mut changes.computers, computer);
            if line.key.starts_with(resets::KEY) {
                changes.resets.found(computer, line, &mut changes.turn);
                continue;
            }
            known.debts.found(line, &mut changes.turn);
        }
        for computer in changes.computers.values() {
            for (card, command) in computer.debts.cards() {
                changes.granted.insert(card);
                changes.kept.insert(command);
            }
        }
        changes.settle();
        let actions = std::mem::take(&mut changes.turn.actions);
        (changes, actions)
    }

    /// Takes one event and says what to do now.
    ///
    /// `now` is the time at which the event is handled, not the time at which it happened. A steady time earlier than the
    /// last one counts as the last one.
    pub fn handle(&mut self, event: Event, now: Now) -> Vec<Action> {
        self.turn.now = Now {
            steady: self.turn.now.steady.max(now.steady),
            real: now.real,
        };
        self.turn.wake = None;
        self.turn.is_tick = event == Event::Tick;
        // Before the event, because that can be a hold which was offered a moment too early or too late.
        self.resets.drop_the_old(&mut self.turn);
        self.take(event);
        self.tell_the_cards();
        self.settle();
        std::mem::take(&mut self.turn.actions)
    }

    /// When [`Event::Tick`] is to be sent, on the steady clock, unless something else happens before. `None` if there is
    /// nothing to wait for. Every call of [`handle`](Self::handle) can change it.
    pub fn wake_at(&self) -> Option<Millis> {
        self.turn.wake
    }

    /// What this computer is still owed of what the person has done. The pages show all of it as done already.
    pub fn owed(&self, computer: ComputerId) -> impl Iterator<Item = &Owed> {
        (self.computers.get(&computer).into_iter()).flat_map(|computer| computer.debts.iter())
    }

    /// The computers that signed records still have to reach.
    pub fn publishes_to(&self) -> impl Iterator<Item = ComputerId> {
        let all = self.computers.iter();
        all.filter(|(_, computer)| computer.publishing.is_busy())
            .map(|(id, _)| *id)
    }

    /// Every use of a saved reset that isn't settled. It can change with every call of [`handle`](Self::handle), and the page needs it for
    /// its buttons.
    pub fn resets(&self) -> OpenResets {
        self.resets.open()
    }

    /// Only writes down what is true now. What follows from it is decided in [`settle`](Self::settle).
    fn take(&mut self, event: Event) {
        let turn = &mut self.turn;
        let computers = &mut self.computers;
        match event {
            // From here on it stands in the list.
            Event::Paired(id) => _ = of(computers, id),
            Event::SessionUp(id) => {
                let computer = of(computers, id);
                computer.session_down(turn);
                computer.is_here = true;
                computer.asks.session_up();
                computer.publishing.session_up();
                computer.debts.session_up();
                self.hires.session_up(id, turn);
            }
            Event::SessionDown(id) => of(computers, id).session_down(turn),
            Event::Updating(id, is_updating) => of(computers, id).is_updating = is_updating,
            Event::Unpaired(id) => {
                self.hires.unpaired(id, turn);
                if let Some(mut computer) = computers.remove(&id) {
                    computer.unpaired(turn);
                }
                self.resets.hear(turn);
                self.resets.unpaired(id, turn);
                for computer in computers.values_mut() {
                    computer.asks.cards_are_gone(id, turn);
                }
                if let Some(early) = &mut self.early {
                    self.gone_early.push(id);
                    early.retain(|early| {
                        let is_its = early.yes.vault == id || early.yes.card.computer == id;
                        if is_its {
                            early.gives_up(turn);
                        }
                        !is_its
                    });
                }
            }

            Event::Tap(command) => self.tap(command),
            Event::LineStored(id) => match by_command(computers, id) {
                Some(tap) => tap.line_stored(),
                // It has got its reply while the storage was busy, so nothing of it has gone out.
                None => turn.act(Action::EndLine(id, End::NotSent)),
            },
            Event::LineNotStored(id, trouble) => {
                if let Some(tap) = by_command(computers, id) {
                    tap.line_not_stored(trouble);
                }
            }
            Event::Ended(change, outcome) => {
                for computer in computers.values_mut() {
                    computer.ended(change, &outcome, turn);
                }
                self.hires.ended(change, &outcome, turn);
            }
            Event::Looked(look, answer) => {
                let mut taps = computers.values_mut().flat_map(|it| &mut it.taps);
                if let Some(tap) = taps.find(|tap| tap.looks_as(look)) {
                    tap.has_looked(answer.as_ref(), turn);
                }
            }
            Event::Runs(id, runs) => {
                if let Some(tap) = by_command(computers, id) {
                    tap.hears_where(runs, turn);
                }
            }
            Event::Brought(id, brought) => {
                if let Some(tap) = by_command(computers, id) {
                    tap.has_brought(brought, turn);
                }
            }
            Event::TakeBack(id) => {
                if let Some(tap) = by_command(computers, id) {
                    tap.taken_back();
                }
            }
            Event::Told(id) => {
                if self.is_told(id) {
                    self.turn.act(Action::EndLine(id, NOBODY_KNOWS));
                }
            }

            Event::Queue { ticket, computer } => {
                turn.act(match of(computers, computer).is_here {
                    true => Action::YourTurn(ticket),
                    false => Action::DidNotGo(ticket),
                });
            }

            Event::VaultYes { id, again, yes } => match &mut self.early {
                Some(early) => early.push(Early {
                    command: id,
                    again,
                    yes,
                    until: turn.after(FINDING),
                }),
                None => self.vault_yes(id, again, yes),
            },
            Event::VaultFound(lines) => self.vault_found(lines),
            Event::VaultStored(id) => {
                for computer in computers.values_mut() {
                    computer.asks.stored(id, turn);
                }
                self.kept.insert(id);
            }
            Event::VaultNotStored(id, trouble) => {
                for computer in computers.values_mut() {
                    computer.asks.not_stored(id, trouble, turn);
                }
            }
            Event::VaultDeleted(card) => {
                for computer in computers.values_mut() {
                    computer.asks.deleted(&card, turn);
                }
            }
            Event::VaultNotDeleted(card) => {
                for computer in computers.values_mut() {
                    computer.asks.not_deleted(&card, turn);
                }
            }
            Event::Registered(id) => of(computers, id).asks.registered(),
            Event::Locked => {
                for computer in computers.values_mut() {
                    computer.asks.locked(turn);
                }
                for early in self.early.iter_mut().flat_map(std::mem::take) {
                    early.gives_up(turn);
                }
            }

            Event::Publish(records) => {
                let computer = of(computers, records.computer);
                computer.publishing.begin(records, turn);
            }
            Event::RecordsFound(lines) => {
                for line in lines {
                    of(computers, line.computer).publishing.found(line, turn);
                }
            }
            Event::RecordsStored(id, key) => of(computers, id).publishing.stored(&key, turn),
            Event::RecordsNotStored(id, key, trouble) => {
                (of(computers, id).publishing).not_stored(&key, trouble, turn);
            }

            Event::Hire { id, again, hire } => self.hires.hire(id, again, hire, turn),
            Event::HireAgain(key) => self.hires.try_again(&key, turn),
            Event::HireSeen(key) => self.hires.seen(&key, turn),
            Event::HiresFound(lines) => self.hires.found(lines, turn),
            Event::HireStored(id) => self.hires.stored(id, turn),
            Event::HireNotStored(id, trouble) => self.hires.not_stored(id, trouble, turn),
            Event::InFront(in_front) => self.hires.in_front(in_front),

            Event::Owe(id, owed) => {
                let computer = of(computers, id);
                if computer.is_here || !owed.is_only_true_now() {
                    computer.debts.owe(owed, turn);
                }
            }
            Event::ResetIsRead(reset) => self.resets.is_read(&reset, turn),
            Event::Tick => {}
        }
    }

    fn tap(&mut self, mut command: Command) {
        let id = command.id;
        if by_command(&mut self.computers, id).is_some() {
            return;
        }
        let asks = command.tap.kind().rules().after_a_start == AfterAStart::Asks;
        let end = match command.given {
            Given::AgainStarted => {
                // This reply is how the person hears of it.
                self.is_told(id);
                NOBODY_KNOWS
            }
            Given::AgainWithoutLine if asks => End::NotSent,
            Given::First | Given::AgainWithoutLine => {
                let computer = command.computer;
                let line = match &mut command.tap {
                    Tap::UseSavedReset(tap) => {
                        (self.resets.begin(id, computer, tap, &self.turn)).map(Some)
                    }
                    _ => Ok(None),
                };
                match line {
                    Ok(line) => {
                        let tap = OpenTap::new(command, &self.turn).with_line(line);
                        return of(&mut self.computers, computer).taps.push(tap);
                    }
                    // Another one for the same account isn't settled.
                    Err(()) => End::NotSent,
                }
            }
        };
        self.turn.act(Action::Reply(Reply { id, end }));
    }

    /// The person has said yes to a card whose permission a vault gives.
    fn vault_yes(&mut self, id: CommandId, again: bool, yes: VaultYes) {
        let turn = &mut self.turn;
        let mut computers = self.computers.values();
        if computers.any(|computer| computer.asks.stores(id)) {
            // It's the same one, and its reply comes.
            return;
        }
        let mut computers = self.computers.values();
        let end = if self.kept.contains(&id) {
            End::Done(Done::Kept)
        } else if again
            || self.granted.contains(&yes.card)
            || computers.any(|computer| computer.asks.is_about(&yes))
            || yes.is_too_old(turn.now)
        {
            End::NotSent
        } else {
            let vault = of(&mut self.computers, yes.vault);
            return vault.asks.begin(id, yes, turn);
        };
        turn.act(Action::Reply(Reply { id, end }));
    }

    /// The lines from before the start are known, and with them whether a yes that has waited for them is another one.
    fn vault_found(&mut self, lines: Vec<VaultLine>) {
        let Some(early) = self.early.take() else {
            return;
        };
        for line in lines {
            // Then the vault has granted it, and the app has ended just before the line was deleted.
            let is_granted = self.granted.contains(&line.card);
            let vault = of(&mut self.computers, line.vault);
            let command = vault.asks.found(line, is_granted, &mut self.turn);
            self.kept.extend(command);
        }
        // No other yes is there yet, so this meets only those of the lines. Without it, one would be owed to a computer that is gone, or
        // wait for its vault for good.
        for id in std::mem::take(&mut self.gone_early) {
            if let Some(vault) = self.computers.get_mut(&id) {
                vault.asks.unpaired(&mut self.turn);
            }
            for computer in self.computers.values_mut() {
                computer.asks.cards_are_gone(id, &mut self.turn);
            }
        }
        for Early {
            command,
            again,
            yes,
            ..
        } in early
        {
            self.vault_yes(command, again, yes);
        }
    }

    /// The vaults have granted something. First it's written down that the card has to hear it, and then the line goes that
    /// was there for the vault. When the app ends in between, the next start finds both, and the first one counts.
    fn tell_the_cards(&mut self) {
        for granted in std::mem::take(&mut self.turn.granted) {
            let Granted {
                command,
                card,
                answer,
                until,
                left_out,
                card_is_gone,
            } = granted;
            if card_is_gone {
                self.turn.act(Action::DeleteVault(card.clone()));
                let heard = false;
                let end = VaultEnd::Allowed { left_out, heard };
                self.turn.act(Action::Vault(card, VaultState::Over(end)));
                continue;
            }
            let owed = Owed::CardAllowed {
                card: card.id.clone(),
                round: card.round,
                command: command.0,
                answer: CardAnswer(answer),
                until,
                left_out,
            };
            let computer = of(&mut self.computers, card.computer);
            computer.debts.owe(owed, &mut self.turn);
            self.turn.act(Action::DeleteVault(card));
        }
    }

    /// Takes a command from the list of those that the person hasn't heard of.
    fn is_told(&mut self, id: CommandId) -> bool {
        let before = self.untold.len();
        self.untold.retain(|untold| untold.id != id);
        let was_there = self.untold.len() < before;
        if was_there {
            self.tell();
        }
        was_there
    }

    fn tell(&mut self) {
        self.turn.act(Action::Untold(self.untold.clone()));
    }

    /// Looks at everything and does what is due. A second look at the same moment finds nothing.
    fn settle(&mut self) {
        let turn = &mut self.turn;
        if let Some(early) = &mut self.early {
            early.retain(|early| {
                let is_late = turn.is_overdue(early.until);
                if is_late {
                    early.gives_up(turn);
                }
                !is_late
            });
        }
        loop {
            self.follow_their_fonsos();
            for computer in self.computers.values_mut() {
                computer.settle(&mut self.turn);
            }
            // While it waits for a session, a tap can find out that it needs another one.
            let has_left = |(id, computer): (&ComputerId, &Computer)| {
                computer.taps.iter().any(|tap| tap.computer() != *id)
            };
            if !self.computers.iter().any(has_left) {
                break;
            }
        }
        let computers = &self.computers;
        let is_here = |id| computers.get(&id).is_some_and(|its| its.is_here);
        self.hires.go_on(is_here, &mut self.turn);
        self.resets.hear(&mut self.turn);
        (self.resets).go_on(self.computers.keys().copied(), &mut self.turn);
        for tap in self.computers.values_mut().flat_map(|it| &mut it.taps) {
            tap.tells(&mut self.turn);
        }
    }

    /// Puts each tap whose Fonso has moved among those of its new computer.
    fn follow_their_fonsos(&mut self) {
        let mut moved = Vec::new();
        for (id, computer) in &mut self.computers {
            moved.extend(computer.taps.extract_if(.., |tap| tap.computer() != *id));
        }
        for tap in moved {
            let (id, computer) = (tap.id, tap.computer());
            self.turn.act(Action::Goes { id, computer });
            of(&mut self.computers, computer).taps.push(tap);
        }
    }
}

impl Computer {
    fn new(id: ComputerId) -> Self {
        Self {
            is_here: false,
            is_updating: false,
            taps: Vec::new(),
            asks: Asks::default(),
            publishing: Publishing::default(),
            debts: Debts::new(id),
        }
    }

    fn session_down(&mut self, turn: &mut Turn) {
        self.is_here = false;
        self.asks.session_down();
        self.debts.session_down();
        for tap in &mut self.taps {
            tap.session_down(turn);
        }
    }

    fn unpaired(&mut self, turn: &mut Turn) {
        for tap in &mut self.taps {
            tap.unpaired(turn);
        }
        self.reply(turn);
        self.asks.unpaired(turn);
        self.publishing.unpaired(turn);
        self.debts.unpaired(turn);
    }

    /// A send has ended. Every number is given out once, so at most one of them has it.
    fn ended(&mut self, change: ChangeId, outcome: &Outcome, turn: &mut Turn) {
        if let Some(tap) = self.taps.iter_mut().find(|tap| tap.is_out_as(change)) {
            tap.ended(outcome, turn);
        }
        self.asks.ended(change, outcome, turn);
        self.publishing.ended(change, outcome, turn);
        self.debts.ended(change, outcome, turn);
    }

    fn settle(&mut self, turn: &mut Turn) {
        for place in 0..self.taps.len() {
            let tap = &self.taps[place];
            let is_free = !self.taps.iter().any(|other| tap.waits_for(other));
            self.taps[place].go_on(self.is_here, self.is_updating, is_free, turn);
        }
        self.reply(turn);
        self.asks.go_on(self.is_here, turn);
        self.publishing.go_on(self.is_here, turn);
        self.debts.go_on(self.is_here, turn);
    }

    /// Gives every tap that is over its reply.
    fn reply(&mut self, turn: &mut Turn) {
        self.taps.retain(|tap| {
            let Some(end) = tap.end() else {
                return true;
            };
            turn.holds.extend(tap.hold_end());
            turn.act(Action::Reply(Reply {
                id: tap.id,
                end: end.clone(),
            }));
            false
        });
    }
}

fn of(computers: &mut BTreeMap<ComputerId, Computer>, id: ComputerId) -> &mut Computer {
    computers.entry(id).or_insert_with(|| Computer::new(id))
}

fn by_command(
    computers: &mut BTreeMap<ComputerId, Computer>,
    id: CommandId,
) -> Option<&mut OpenTap> {
    let mut taps = computers
        .values_mut()
        .flat_map(|computer| &mut computer.taps);
    taps.find(|tap| tap.id == id)
}
