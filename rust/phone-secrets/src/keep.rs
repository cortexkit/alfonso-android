//! Keeping a secret on one computer only, and sharing it with all of them again.
//!
//! The computer that is asked keeps its row, and every other one deletes its own as soon as it hears of that. So two mistakes
//! would be bad: **the secret stays on another computer than the one that the person has named, and the last good copy is
//! deleted.** What follows from that:
//!
//! - The person names the computer. The page takes the list of one out of several, and they don't know which.
//! - Each vault has a number of its own for a row. So what goes out is that vault's own row, from its own list, and only if it
//!   has the same versions as the row on the page.
//! - A computer that can't use what it has never keeps it, and where there are two values, one is chosen first.
//! - Until the others have heard of it, they list their copies as before. Nobody can keep or delete one of those meanwhile.
//!
//! The vault asks the person itself, on this phone, in both directions. So a change goes out once, and after a lost answer the
//! list of that computer decides: a second one could ask the person twice.

use std::{collections::BTreeSet, sync::Arc};

use phone_merge::ComputerKey;
use phone_signed::SyncedVersion;
use serde::Deserialize;
use serde_json::json;

use crate::{
    home::{Kept, Said},
    limits,
    list::{List, Secret},
    orders::Params,
    rows::{
        CardKey, ChangeBlocked, ChoiceState, Ended, HowFar, KeepChange, KeepChoice, KeepEnd,
        KeepOffer, KeepQuestion, Keeping, NotTheSame, SecretKind, SheetId,
    },
    secrets::{For, Heard, Lane, Open, Secrets, Sheet},
    why::Why,
};

const OPERATION: &str = "manage.secret_set_this_computer_only";

fn keeping_or_sharing(is_kept: bool) -> ChangeBlocked {
    if is_kept {
        ChangeBlocked::Keeping
    } else {
        ChangeBlocked::Sharing
    }
}

type Versions = Option<Vec<SyncedVersion>>;

/// A row of the vault that is asked, as its own list has it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Row {
    incarnation: Arc<str>,
    versions: Versions,
}

impl Row {
    fn of(secret: &Secret) -> Self {
        Self {
            incarnation: secret.incarnation.clone(),
            versions: secret.versions.clone(),
        }
    }
}

/// What a computer has under the name of a secret.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Found {
    Row(Row),
    Not(NotTheSame),
    NoList(Why),
}

/// Looks for the row on the page in the list of another computer.
fn find(list: &List, name: &str, versions: &Versions) -> Found {
    let Some(row) = list.secret(name) else {
        // One that can't be read may be this one.
        return Found::Not(match list.unreadable {
            0 => NotTheSame::Gone,
            _ => NotTheSame::CantBeRead,
        });
    };
    if row.only_here {
        Found::Not(NotTheSame::OnlyThereAlready)
    } else if row.is_in_conflict {
        Found::Not(NotTheSame::ChooseVersionFirst)
    } else if row.broken.is_some() || row.has_unclear_versions {
        Found::Not(NotTheSame::CantBeRead)
    } else if versions.is_none() || row.versions != *versions {
        // Without versions a secret is no other computer's, whatever they have under its name.
        Found::Not(NotTheSame::Another)
    } else {
        Found::Row(Row::of(row))
    }
}

/// Whether a computer may keep this row alone at all. A password for `sudo` never leaves its computer anyway.
fn can_be_kept(secret: &Secret) -> bool {
    secret.secret_kind() != SecretKind::Sudo
        && secret.broken.is_none()
        && !secret.has_unclear_versions
        && !secret.only_here
}

fn is_it(secret: &Secret, card: &CardKey) -> bool {
    secret.name == card.name && secret.incarnation == card.incarnation
}

/// The open question which computer keeps a secret.
#[derive(Clone, Debug)]
pub(crate) struct KeepSheet {
    card: CardKey,
    versions: Versions,
    pick: Option<Pick>,
}

#[derive(Clone, Debug)]
struct Pick {
    computer: ComputerKey,
    /// Only a list that was asked for later than this counts.
    after: u64,
    /// `None` until it has come.
    found: Option<Found>,
}

/// A secret that the person has kept on one computer, or shared again.
///
/// It's remembered as long as the app lives, also when it's done: the page of another computer still offers the same secret
/// then, and a second yes would leave it on two. **After a new start of the app that is forgotten.** At worst the secret then
/// stays on two computers, and the page shows that.
#[derive(Clone, Debug)]
pub(crate) struct Keep {
    id: u64,
    pub vault: ComputerKey,
    name: Arc<str>,
    /// Those on the page. The other computers have the same.
    versions: Versions,
    is_kept: bool,
    stage: Stage,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Stage {
    /// Nothing has left. The list that was asked for later than this has the row.
    Checking(u64),
    Out(Row),
    /// The vault has said that it's done. A list that is asked for later than this shows it.
    Done(Row, u64),
    /// Nobody knows. A list that is asked for later than this does.
    NotKnown(Row, u64),
    /// Its list has shown it. The others may not have heard of it yet.
    Kept(Row),
}

impl Keep {
    /// Whether it's about this row in the list of this vault.
    fn is_about(&self, vault: &ComputerKey, secret: &Secret) -> bool {
        if self.name != secret.name {
            return false;
        }
        if self.vault != *vault {
            let is_a_copy = secret.versions.is_some() && secret.versions == self.versions;
            return self.is_kept && !secret.only_here && is_a_copy;
        }
        match &self.stage {
            // From here on the row says it itself.
            Stage::Kept(_) => false,
            Stage::Checking(_) => true,
            Stage::Out(row) | Stage::Done(row, _) | Stage::NotKnown(row, _) => {
                row.incarnation == secret.incarnation
            }
        }
    }

    /// The moment of its end, while only a list can say more.
    fn waits_after(&self) -> Option<u64> {
        match &self.stage {
            Stage::Done(_, after) | Stage::NotKnown(_, after) => Some(*after),
            _ => None,
        }
    }
}

impl Secrets {
    // What a card offers

    /// How it stands with a row of the list of this computer.
    pub(crate) fn keeping(&self, lane: &Lane, secret: &Secret) -> Keeping {
        let vault = &lane.computer.key;
        let offers = self.keep_offer(lane, secret);
        let change = (self.keeps.iter()).find(|keep| keep.is_about(vault, secret));
        let change = change.and_then(|keep| self.keep_change(keep, vault));
        let is_ending = |card: &CardKey| is_it(secret, card) && card.vault == *vault;
        let works = if let Some(change) = &change {
            Err(keeping_or_sharing(change.is_kept))
        } else if self
            .deletions
            .iter()
            .any(|one| one.target.card().is_some_and(is_ending))
        {
            Err(ChangeBlocked::Deleting)
        } else {
            self.change_list_at(vault)
                .and_then(|_| self.keep_readiness(lane, &offers))
        };
        Keeping {
            works,
            offers,
            change,
        }
    }

    fn keep_readiness(&self, lane: &Lane, offers: &KeepOffer) -> Result<(), ChangeBlocked> {
        use ChangeBlocked::*;

        let ready = |one: &Lane| match self.choice(one) {
            ChoiceState::Free => Ok(()),
            ChoiceState::NoChanges(why) => Err(NoChanges(why)),
            ChoiceState::NotConnected => Err(NoAnswer),
            _ if one.said == Some(Said::NoAnswer) => Err(NoAnswer),
            _ if one.said.is_none() && one.asking.is_some() => Err(Reading),
            _ => Err(NotKnownYet),
        };
        match offers {
            KeepOffer::Nothing => Err(NotOffered),
            KeepOffer::ChooseVersionFirst => Err(ChooseVersionFirst),
            KeepOffer::Share if lane.is_here => Ok(()),
            KeepOffer::Share => Err(NoAnswer),
            KeepOffer::KeepOn(at) => ready(self.lane(&at.key).ok_or(NotOffered)?),
            KeepOffer::Choose => {
                let mut reasons = self.keepers().map(ready);
                let first = reasons.next().unwrap_or(Err(NotOffered));
                if first.is_ok() || reasons.any(|result| result.is_ok()) {
                    Ok(())
                } else {
                    first
                }
            }
        }
    }

    fn keep_change(&self, keep: &Keep, vault: &ComputerKey) -> Option<KeepChange> {
        let lane = self.lane(&keep.vault)?;
        Some(KeepChange {
            computer: lane.at.clone(),
            is_kept: keep.is_kept,
            how_far: match &keep.stage {
                Stage::Checking(_) => HowFar::Checking,
                Stage::Out(_) => HowFar::UnderWay {
                    waits_for_person: lane.asks_person,
                },
                Stage::Done(..) if keep.vault == *vault => HowFar::Done,
                Stage::Done(..) | Stage::Kept(_) => HowFar::NotHeardHere,
                Stage::NotKnown(..) => HowFar::NotKnown,
            },
        })
    }

    /// Whether this secret is about to be kept on one computer or shared again, or another computer keeps it and this one hasn't
    /// heard of that yet. "Delete" says that every computer deletes it, and the one that keeps it wouldn't.
    pub(crate) fn keeping_blocks_delete(&self, card: &CardKey) -> Option<ChangeBlocked> {
        let (_, list) = self.list_of(&card.vault)?;
        let secret = list.secrets.iter().find(|one| is_it(one, card))?;
        let keep = self
            .keeps
            .iter()
            .find(|keep| keep.is_about(&card.vault, secret))?;
        Some(keeping_or_sharing(keep.is_kept))
    }

    fn keep_offer(&self, lane: &Lane, secret: &Secret) -> KeepOffer {
        if secret.only_here {
            let can_be_shared = lane.computer.keeps_alone == Some(true)
                && secret.secret_kind() != SecretKind::Sudo
                && secret.broken.is_none();
            return match can_be_shared {
                true => KeepOffer::Share,
                false => KeepOffer::Nothing,
            };
        }
        let is_offered = |lane: &Lane| lane.computer.keeps_alone == Some(true);
        if !can_be_kept(secret) || !self.keepers().any(is_offered) {
            return KeepOffer::Nothing;
        }
        if secret.is_in_conflict {
            return KeepOffer::ChooseVersionFirst;
        }
        let mut keepers = self.keepers();
        match (keepers.next(), keepers.next()) {
            (Some(only), None) => KeepOffer::KeepOn(only.at.clone()),
            _ => KeepOffer::Choose,
        }
    }

    /// Every computer that could keep a secret of the page alone, as far as anybody knows. One that surely can't isn't among them.
    fn keepers(&self) -> impl Iterator<Item = &Lane> {
        let everywhere = matches!(
            self.kept,
            Some(Kept::At {
                everywhere: true,
                ..
            })
        );
        (self.lanes.iter()).filter(move |lane| {
            let is_the_page = self.vault.as_ref() == Some(&lane.computer.key);
            let may_share = !matches!(lane.said, Some(Said::Itself(_) | Said::Other(_)));
            lane.computer.keeps_secrets != Some(false)
                && lane.computer.keeps_alone != Some(false)
                && (is_the_page || everywhere && may_share)
        })
    }

    fn choice(&self, lane: &Lane) -> ChoiceState {
        let is_the_page = self.vault.as_ref() == Some(&lane.computer.key);
        if !lane.is_here {
            ChoiceState::NotConnected
        } else if let Some(why) = lane.no_changes {
            ChoiceState::NoChanges(why)
        } else if lane.computer.keeps_alone != Some(true)
            || !(is_the_page || lane.said == Some(Said::Everywhere))
        {
            ChoiceState::NotKnownYet
        } else {
            ChoiceState::Free
        }
    }

    fn can_keep(&self, lane: &Lane) -> bool {
        self.choice(lane) == ChoiceState::Free
    }

    /// The row of this card, if it offers this now.
    fn offered(&self, card: &CardKey, what: impl FnOnce(&KeepOffer) -> bool) -> Option<Secret> {
        let (lane, list) = self.changeable_at(&card.vault)?;
        let secret = list.secrets.iter().find(|one| is_it(one, card))?;
        let keeping = self.keeping(lane, secret);
        (keeping.works.is_ok() && what(&keeping.offers)).then(|| secret.clone())
    }

    // The sheet

    /// The person has tapped "Keep on one computer" on a card, and [`KeepOffer::Choose`] stands there. Then
    /// [`sheet`](Self::sheet) has the computers. `None` if the card doesn't offer it any more.
    pub fn press_keep(&mut self, card: &CardKey) -> Option<SheetId> {
        let secret = self.offered(card, |offer| *offer == KeepOffer::Choose)?;
        let sheet = Sheet::Keep(KeepSheet {
            card: card.clone(),
            versions: secret.versions,
            pick: None,
        });
        Some(self.opens(card.vault.clone(), sheet))
    }

    /// The person picks a computer on the sheet. It's asked for its own row, and only then the button works. Nothing happens if it
    /// can't be picked.
    pub fn pick(&mut self, sheet: SheetId, computer: &ComputerKey) {
        let is_free =
            (self.keepers()).any(|lane| lane.computer.key == *computer && self.can_keep(lane));
        let after = self.number();
        let Some(Open {
            id,
            vault,
            what: Sheet::Keep(open),
        }) = &self.sheet
        else {
            return;
        };
        let is_on_its_way = (open.pick.as_ref())
            .is_some_and(|pick| pick.computer == *computer && pick.found.is_none());
        if *id != sheet || !is_free || is_on_its_way {
            return;
        }
        let is_the_page = *vault == *computer;
        // The row on the page is this computer's own, and the sheet ends as soon as it's another one.
        let own = match is_the_page {
            true => (self.list_of(vault))
                .and_then(|(_, list)| list.secrets.iter().find(|one| is_it(one, &open.card)))
                .map(|secret| Found::Row(Row::of(secret))),
            false => None,
        };
        if let Some(Open {
            what: Sheet::Keep(open),
            ..
        }) = &mut self.sheet
        {
            open.pick = Some(Pick {
                computer: computer.clone(),
                after,
                found: own,
            });
        }
        if !is_the_page {
            self.ask_beside(computer);
        }
    }

    /// The person has tapped the button of the sheet, and this computer stood on it. It goes out once. Nothing happens if another one
    /// is picked meanwhile, or if this one can't keep it now.
    pub fn keep_picked(&mut self, sheet: SheetId, computer: &ComputerKey) {
        let row = match &self.sheet {
            Some(open) if open.id == sheet => self.ready_row(open),
            _ => None,
        };
        let Some((picked, row)) = row else {
            return;
        };
        if picked != *computer {
            return;
        }
        let Some(Open {
            what: Sheet::Keep(open),
            ..
        }) = self.sheet.take()
        else {
            return;
        };
        self.keep_leaves(picked, open.card.name, open.versions, true, row);
    }

    /// The picked computer with its own row, if the button works.
    fn ready_row(&self, open: &Open) -> Option<(ComputerKey, Row)> {
        let Sheet::Keep(sheet) = &open.what else {
            return None;
        };
        let pick = sheet.pick.as_ref()?;
        let Some(Found::Row(row)) = &pick.found else {
            return None;
        };
        let is_free =
            (self.keepers()).any(|lane| lane.computer.key == pick.computer && self.can_keep(lane));
        let is_offered = self.offered(&sheet.card, |_| true).is_some();
        (is_free && is_offered).then(|| (pick.computer.clone(), row.clone()))
    }

    pub(crate) fn keep_question(&self, open: &Open, sheet: &KeepSheet) -> KeepQuestion {
        let choice = |lane: &Lane| {
            let pick = sheet.pick.as_ref();
            let pick = pick.filter(|pick| pick.computer == lane.computer.key);
            let state = match (self.choice(lane), pick) {
                (ChoiceState::Free, Some(pick)) => match &pick.found {
                    None => ChoiceState::Checking,
                    Some(Found::Row(_)) => ChoiceState::Ready,
                    Some(Found::Not(why)) => ChoiceState::NotTheSame(*why),
                    Some(Found::NoList(why)) => ChoiceState::NoList(why.clone()),
                },
                (state, _) => state,
            };
            KeepChoice {
                computer: lane.at.clone(),
                is_picked: pick.is_some(),
                state,
            }
        };
        KeepQuestion {
            id: open.id,
            name: sheet.card.name.clone(),
            computers: self.keepers().map(choice).collect(),
            can_keep: self.ready_row(open).is_some(),
        }
    }

    /// The list of the page is another one. The question ends if the secret isn't what it was asked about any more.
    pub(crate) fn look_at_keep(&mut self) {
        let Some(Open {
            vault,
            what: Sheet::Keep(sheet),
            ..
        }) = &self.sheet
        else {
            return;
        };
        let row = self
            .list_of(vault)
            .and_then(|(_, list)| (list.secrets.iter()).find(|one| is_it(one, &sheet.card)));
        let is_the_same = row.is_some_and(|row| {
            can_be_kept(row) && !row.is_in_conflict && row.versions == sheet.versions
        });
        if !is_the_same {
            let (name, vault) = (sheet.card.name.clone(), vault.clone());
            self.end_sheet();
            self.says(&name, &vault, Ended::KeptOnOne(KeepEnd::RowChanged));
        }
    }

    // Without a sheet

    /// The person has tapped the button with this computer's name, and [`KeepOffer::KeepOn`] stands there. If the page lives from
    /// another vault, this one is asked for its own row first. Nothing happens if the card doesn't offer exactly this any more.
    pub fn keep_on(&mut self, card: &CardKey, computer: &ComputerKey) {
        let is_it =
            |offer: &KeepOffer| matches!(offer, KeepOffer::KeepOn(at) if at.key == *computer);
        let Some(secret) = self.offered(card, is_it) else {
            return;
        };
        if card.vault == *computer {
            let row = Row::of(&secret);
            self.keep_leaves(computer.clone(), secret.name, secret.versions, true, row);
            return;
        }
        let after = self.number();
        let id = self.next();
        self.remembers_keep(Keep {
            id,
            vault: computer.clone(),
            name: secret.name,
            versions: secret.versions,
            is_kept: true,
            stage: Stage::Checking(after),
        });
        self.ask_beside(computer);
    }

    /// The person has tapped "Share again" on a card. It goes to the computer that keeps the secret, once.
    pub fn share(&mut self, card: &CardKey) {
        if let Some(secret) = self.offered(card, |offer| *offer == KeepOffer::Share) {
            let row = Row::of(&secret);
            self.keep_leaves(card.vault.clone(), secret.name, None, false, row);
        }
    }

    /// A computer asks on this phone who is there, for something that this phone wants, or has stopped asking.
    pub fn asks_person(&mut self, computer: &ComputerKey, is_asking: bool) {
        if let Some(lane) = self.lane_mut(computer) {
            lane.asks_person = is_asking;
        }
    }

    // The way of the change

    fn remembers_keep(&mut self, keep: Keep) {
        let is_over = |one: &Keep| matches!(one.stage, Stage::Kept(_));
        // A "share" can be refused, and then it's still kept. Its list says when that's over.
        (self.keeps).retain(|one| {
            let is_another = one.vault != keep.vault || one.name != keep.name;
            is_another || is_over(one) && !keep.is_kept
        });
        // Of two changes to one secret at the same time only one can be what the person wants.
        if let Some(Open {
            what: Sheet::Delete(sheet),
            ..
        }) = &self.sheet
            && sheet
                .target
                .card()
                .is_some_and(|card| card.name == keep.name)
        {
            self.end_sheet();
        }
        self.keeps.push(keep);
        if self.keeps.len() > limits::KEPT
            && let Some(oldest) = self.keeps.iter().position(is_over)
        {
            self.keeps.remove(oldest);
        }
    }

    /// The only place where such a change leaves. `row` is from the list of this very vault.
    fn keep_leaves(
        &mut self,
        vault: ComputerKey,
        name: Arc<str>,
        versions: Versions,
        is_kept: bool,
        row: Row,
    ) {
        let mut params = json!({
            "name": name, "incarnation": row.incarnation, "this_computer_only": is_kept,
        });
        // The vault refuses the call when they are missing, and also when there are none to name.
        if is_kept && let Some(versions) = &row.versions {
            let one = |one: &SyncedVersion| json!({"item_id": one.item_id, "version": one.version});
            params["items"] = versions.iter().map(one).collect();
        }
        let id = self.next();
        self.remembers_keep(Keep {
            id,
            vault: vault.clone(),
            name,
            versions,
            is_kept,
            stage: Stage::Out(row),
        });
        let params = Params(params.to_string().into());
        self.call(&vault, OPERATION, params, For::Keep(id));
    }

    /// How a change has ended.
    pub(crate) fn has_kept(&mut self, id: u64, heard: &Heard<'_>) {
        #[derive(Deserialize)]
        struct Wire {
            this_computer_only: bool,
        }
        let after = self.number();
        let Some(place) = self.keeps.iter().position(|one| one.id == id) else {
            return;
        };
        let keep = self.keeps[place].clone();
        let Stage::Out(row) = keep.stage.clone() else {
            return;
        };
        let end = match heard {
            Heard::Done(raw) => {
                let wire: Option<Wire> = serde_json::from_str(raw.get()).ok();
                // Any other answer than this one is none.
                let is_done = wire.is_some_and(|wire| wire.this_computer_only == keep.is_kept);
                is_done.then_some(KeepEnd::Done)
            }
            Heard::Lost => None,
            Heard::Refused(refusal) => Some(match refusal.code.as_str() {
                // "Outdated" means: the computers have begun to share it since the list was read.
                "row_changed" | "statement_outdated" => KeepEnd::RowChanged,
                "not_found" if keep.is_kept && row.versions.is_some() => KeepEnd::RowChanged,
                "not_found" => KeepEnd::Gone,
                // It's about the pairing here, and not about the keys that this phone has told the vault.
                "phone_not_registered" => KeepEnd::NotDone(Why::PhoneNotListed),
                _ => KeepEnd::NotDone(heard.why()),
            }),
            Heard::NotSent | Heard::NotStored => Some(KeepEnd::NotDone(heard.why())),
        };
        match end {
            None => self.keeps[place].stage = Stage::NotKnown(row, after),
            Some(end) => {
                match end {
                    KeepEnd::Done => self.keeps[place].stage = Stage::Done(row, after),
                    _ => _ = self.keeps.remove(place),
                }
                self.says_of(&keep, end);
            }
        }
        if !matches!(heard, Heard::NotSent | Heard::NotStored) {
            self.read_after_a_change(&keep.vault);
        }
    }

    fn says_of(&mut self, keep: &Keep, end: KeepEnd) {
        let what = match keep.is_kept {
            true => Ended::KeptOnOne(end),
            false => Ended::SharedAgain(end),
        };
        self.says(&keep.name, &keep.vault, what);
    }

    /// Lets the list of a computer decide about everything that waits for it.
    pub(crate) fn settle_keeps(&mut self, computer: &ComputerKey, list: &List, asked: u64) {
        for keep in std::mem::take(&mut self.keeps) {
            if keep.vault != *computer {
                self.keeps.push(keep);
                continue;
            }
            let row = list.secret(&keep.name);
            let is_as_wanted = |old: &Row| {
                row.is_some_and(|row| {
                    row.incarnation == old.incarnation && row.only_here == keep.is_kept
                })
            };
            match &keep.stage {
                Stage::Checking(after) if asked > *after => {
                    match find(list, &keep.name, &keep.versions) {
                        Found::Row(row) => {
                            let Keep { name, versions, .. } = keep;
                            self.keep_leaves(computer.clone(), name, versions, true, row);
                        }
                        Found::Not(why) => self.says_of(&keep, KeepEnd::NotTheSame(why)),
                        Found::NoList(why) => self.says_of(&keep, KeepEnd::NotDone(why)),
                    }
                }
                Stage::NotKnown(old, after) if asked > *after => {
                    let end = match row {
                        None if list.unreadable > 0 => KeepEnd::NotKnown,
                        None => KeepEnd::Gone,
                        Some(row) if row.incarnation != old.incarnation => KeepEnd::RowChanged,
                        Some(_) if is_as_wanted(old) => KeepEnd::Done,
                        Some(_) => KeepEnd::NotConfirmedStillAsBefore,
                    };
                    let is_done = end == KeepEnd::Done;
                    self.says_of(&keep, end);
                    if is_done {
                        self.stays_kept(&keep, old.clone());
                    }
                }
                Stage::Done(old, after) if asked > *after => {
                    if is_as_wanted(old) {
                        self.stays_kept(&keep, old.clone());
                    }
                }
                Stage::Kept(old) => {
                    let is_unclear = row.is_none() && list.unreadable > 0;
                    if is_as_wanted(old) || is_unclear {
                        self.keeps.push(keep);
                    }
                }
                _ => self.keeps.push(keep),
            }
        }
        let Some(Open {
            what: Sheet::Keep(sheet),
            ..
        }) = &mut self.sheet
        else {
            return;
        };
        if let Some(pick) = &mut sheet.pick
            && pick.computer == *computer
            && pick.computer != sheet.card.vault
            && asked > pick.after
        {
            pick.found = Some(find(list, &sheet.card.name, &sheet.versions));
        }
    }

    /// The other computers may still have copies. Without versions there are none, and after "share" that's as it should be.
    fn stays_kept(&mut self, keep: &Keep, row: Row) {
        if keep.is_kept && keep.versions.is_some() {
            self.keeps.push(Keep {
                stage: Stage::Kept(row),
                ..keep.clone()
            });
        }
    }

    /// A computer hasn't told its list.
    pub(crate) fn keeps_werent_told(&mut self, computer: &ComputerKey, asked: u64, why: &Why) {
        let is_over = |keep: &Keep| {
            let waits = matches!(keep.stage, Stage::Checking(after) if asked > after);
            keep.vault == *computer && waits
        };
        for keep in self
            .keeps
            .extract_if(.., |keep| is_over(keep))
            .collect::<Vec<_>>()
        {
            // Nothing had left yet.
            self.says_of(&keep, KeepEnd::NotDone(why.clone()));
        }
        if let Some(Open {
            what: Sheet::Keep(sheet),
            ..
        }) = &mut self.sheet
            && let Some(pick) = &mut sheet.pick
            && pick.computer == *computer
            && pick.computer != sheet.card.vault
            && asked > pick.after
        {
            pick.found = Some(Found::NoList(why.clone()));
        }
    }

    /// Reads the list of each of these computers, or only of this one, for which a change or the open sheet still waits. The list of
    /// the page is read anyway.
    pub(crate) fn read_for_keeps(&mut self, only: Option<&ComputerKey>) {
        let picked = match self.sheet.as_ref().map(|open| &open.what) {
            Some(Sheet::Keep(sheet)) => sheet.pick.as_ref(),
            _ => None,
        };
        // Whoever has lost its session since may have another row now.
        let picked = picked.filter(|_| only.is_some());
        let picked = picked.map(|pick| (&pick.computer, pick.after));
        let keeps = (self.keeps.iter()).filter_map(|one| Some((&one.vault, one.waits_after()?)));
        let deletions = self.deletions.iter();
        let deletions = deletions.filter_map(|one| Some((&one.vault, one.waits_after()?)));
        let waiting = keeps.chain(deletions);
        let which: BTreeSet<ComputerKey> = (waiting.chain(picked))
            .filter(|(computer, after)| {
                let lane = self.lane(computer);
                only.is_none_or(|only| only == *computer)
                    && self.vault.as_ref() != Some(*computer)
                    && lane.is_some_and(|lane| lane.is_here && !lane.beside.is_read_after(*after))
            })
            .map(|(computer, _)| computer.clone())
            .collect();
        for computer in &which {
            self.ask_beside(computer);
        }
    }

    /// This computer isn't paired any more.
    pub(crate) fn keeps_are_unpaired(&mut self, computer: &ComputerKey) {
        self.keeps.retain(|keep| keep.vault != *computer);
        if let Some(Open {
            what: Sheet::Keep(sheet),
            ..
        }) = &mut self.sheet
        {
            sheet.pick.take_if(|pick| pick.computer == *computer);
        }
    }
}
