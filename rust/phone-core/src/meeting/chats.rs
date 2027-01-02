//! What an open chat has to know from the lists and the connections, and what it knows about them.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use phone_chat::Life;
use phone_feature::causes::outbox::ModelNames;
use phone_feature::causes::{KnownNames, Language, Names, Of, Reasons};
use phone_feature::{ImportIs, ImportedChats, Offer, Offers};
use phone_link::{ComputerId, Event};
use phone_views::{FonsoId, ImportCard, Now, Reach};
use phone_wire::services::PREFRONTAL;
use phone_wire::{IMPORT_RETRY, Repository};

use super::Meeting;
use crate::chatting::SeenComputer;
use crate::driver::SessionId;

/// Names a model as the lists of models do, and everything else as the pages do.
struct WithModels<'a> {
    names: &'a KnownNames<'a>,
    models: [Option<&'a ModelNames>; 2],
}

impl Names for WithModels<'_> {
    fn name(&self, of: Of, id: &str) -> Option<String> {
        if of != Of::Model {
            return self.names.name(of, id);
        }
        // The cause names the model without the one who offers it. Two of them can have a model of the same id, and then the name counts only
        // if it's the same, too.
        let is_it = |full: &str| full == id || full.split_once('/').is_some_and(|its| its.1 == id);
        let all = self.models.iter().flatten().copied().flatten();
        let mut names = all.filter(|(full, _)| is_it(full)).map(|(_, name)| name);
        let first = names.next()?;
        names.all(|name| name == first).then(|| first.to_string())
    }
}

/// What the card of an imported chat needs beside the lists.
pub(crate) struct ForImports<'a> {
    /// What the panel of models knows.
    pub panel: Option<&'a ImportedChats>,
    /// The models that other lists have named.
    pub other_names: &'a ModelNames,
    /// What a computer offers in this session. It's asked here because the facts of the features can be a moment behind it.
    pub offers: &'a dyn Fn(SessionId) -> Offers,
}

/// The card of an imported chat that hasn't started. `None` where this phone may not start it again: then everything is as for any other
/// Fonso whose chat couldn't start.
fn import_card(
    fonso: &FonsoId,
    card: ImportCard<'_>,
    facts: &phone_feature::Facts,
    language: Language,
    offers: &Offers,
    its: &ForImports<'_>,
) -> Option<phone_chat::Admission> {
    if *card.is == ImportIs::Starting {
        return Some(phone_chat::Admission::ImportStarting);
    }
    if offers.of(PREFRONTAL, IMPORT_RETRY) != Offer::Yes {
        return None;
    }
    let mut cause = serde_json::json!({"code": "import_model_not_usable", "group": "limit"});
    if let Some(id) = card.model {
        cause["values"] = serde_json::json!({"model": {"id": id}});
    }
    let names = KnownNames::new(facts, card.computer);
    let with_models = WithModels {
        names: &names,
        models: [its.panel.map(|its| &its.models), Some(its.other_names)],
    };
    let mut view = names.view(PREFRONTAL);
    (view.language, view.names) = (language, &with_models);
    let reasons = Reasons::in_list(&serde_json::json!([cause]))?;
    Some(phone_chat::Admission::ImportStopped {
        says: reasons.show_explanation(&view, None)?.says,
        offers_models: !(its.panel).is_some_and(|its| its.under_way.contains(fonso)),
    })
}

impl Meeting {
    /// Why this Fonso can't take messages, for the card in its chat. The names of models are those that the panel and the other lists have
    /// read already.
    pub fn admission(
        &self,
        fonso: &FonsoId,
        facts: &phone_feature::Facts,
        language: Language,
        imports: &ForImports<'_>,
    ) -> Option<phone_chat::Admission> {
        if let Some(card) = self.views.import_card(fonso) {
            let computer = self.computers.iter().find(|its| its.key == *card.computer);
            let session = computer.and_then(|its| self.session_for_all(its.id, its.session));
            let offers = session.map(imports.offers).unwrap_or_default();
            return import_card(fonso, card, facts, language, &offers, imports);
        }
        use phone_chat::AdmissionPage;
        let (computer, reason, temporary) = self.views.admission(fonso)?;
        if !matches!(
            (reason, temporary),
            (
                "folder_not_approved"
                    | "residence_pending"
                    | "replacement_summary_pending"
                    | "restored_chat_pending",
                true
            ) | ("computer_replaced" | "restored_chat_missing", false)
        ) {
            return Some(phone_chat::Admission::Status { temporary });
        }
        let names = KnownNames::new(facts, computer);
        let mut view = names.view("prefrontal");
        view.language = language;
        let reasons = Reasons::in_list(&serde_json::json!([{
            "code":"fonso_admission_wait", "group":"other", "values":{"reason":reason}
        }]))?;
        let words = reasons.show_explanation(&view, None)?;
        Some(phone_chat::Admission::Explained {
            says: words.says,
            help: words.help?,
            opens: match reason {
                "folder_not_approved" => Some(AdmissionPage::Folders {
                    computer: computer.as_str().to_owned(),
                }),
                "computer_replaced" => Some(AdmissionPage::Computers),
                _ => None,
            },
        })
    }

    pub fn approval_glances(&self, computer: ComputerId) -> phone_chat::ApprovalGlances {
        self.computers
            .iter()
            .find(|its| its.id == computer)
            .map(|its| self.views.approval_glances(&its.key))
            .unwrap_or_default()
    }

    /// Whether the lists or the connections can be others since the last call. It's asked with each word that a Fonso writes, so
    /// it looks at nothing.
    pub fn chats_may_differ(&mut self) -> bool {
        std::mem::take(&mut self.chats_may_differ)
    }

    /// The paired computers for everything that shows something. A session that is there only for what waits isn't one for them.
    pub fn computers_for_chats(&self) -> Vec<SeenComputer> {
        let mut computers = self.computers_for_calls();
        for its in &mut computers {
            its.session = self.session_for_all(its.id, its.session);
        }
        computers
    }

    /// This session, if everybody may use it.
    pub(super) fn session_for_all(
        &self,
        computer: ComputerId,
        session: Option<SessionId>,
    ) -> Option<SessionId> {
        session.filter(|_| {
            let both = [&self.apart.only_for_what_waits, &self.apart.held];
            !both.iter().any(|its| its.contains(&computer.0))
        })
    }

    /// The same for the calls, whose ends are among what waits.
    pub fn computers_for_calls(&self) -> Vec<SeenComputer> {
        let reaches = self.views.computers();
        let computers = self.computers.iter().map(|its| {
            let listed = reaches.iter().find(|(key, ..)| *key == its.key);
            SeenComputer {
                id: its.id,
                key: its.key.clone(),
                name: listed.map(|(_, name, _)| name.name.clone()),
                session: (its.session).filter(|_| !self.apart.held.contains(&its.id.0)),
                answers: listed.is_some_and(|(.., reach)| *reach == Reach::Answering),
                refuses_phone: its.refuses_phone,
                retry_offered: false,
                files: phone_chat::phone_display::FileReader {
                    computer: its.machine.as_deref().map(str::to_owned),
                    answers: false,
                    offers: false,
                },
            }
        });
        computers.collect()
    }

    /// A route supplied by one session must not be used by a replacement session or a computer being removed.
    pub fn keeps_call_session(&self, on: u32, session: SessionId) -> bool {
        !self.apart.held.contains(&on)
            && self
                .computers
                .iter()
                .any(|its| its.id.0 == on && its.session == Some(session))
    }

    /// What these Fonsos are called now. The second one is what they were called when somebody last asked; only those come back
    /// that have another name.
    pub fn names_of(
        &self,
        fonsos: &BTreeMap<String, Option<String>>,
    ) -> Vec<(String, Option<String>)> {
        let others = fonsos.iter().filter_map(|(fonso, before)| {
            let id = FonsoId::from(fonso.as_str());
            let mut names = self.views.fonso_names();
            let name = names.find(|(its, _)| **its == id);
            let name = name.and_then(|(_, name)| Some(name?.to_string()));
            (name != *before).then(|| (fonso.clone(), name))
        });
        others.collect()
    }

    /// Which Fonsos these names call, by the same rule: only what is different comes back. Names are in small letters.
    pub fn who_is_called(
        &self,
        names: &BTreeMap<String, Option<String>>,
    ) -> Vec<(String, Option<String>)> {
        if names.is_empty() {
            return Vec::new();
        }
        let mut fonsos = BTreeMap::new();
        for (id, name) in self.views.fonso_names() {
            let Some(name) = name else { continue };
            // Of two with the same name it's always the same one, whatever order the lists have.
            let its = fonsos.entry(name.to_lowercase()).or_insert(id);
            *its = (*its).min(id);
        }
        let others = names.iter().filter_map(|(name, before)| {
            let fonso = fonsos.get(name).map(|id| id.as_str().to_owned());
            (fonso != *before).then(|| (name.clone(), fonso))
        });
        others.collect()
    }

    /// All Fonsos that some computer names, by their ids.
    pub fn all_fonsos(&self) -> BTreeSet<String> {
        let all = self.views.fonso_names();
        all.map(|(id, _)| id.as_str().to_owned()).collect()
    }

    /// The repository that this Fonso works in.
    pub fn repository_of(&self, fonso: &FonsoId) -> Option<Arc<Repository>> {
        self.views.repository_of(fonso).cloned()
    }

    /// The pieces of work of this Fonso whose card the page of its history could show, by their ids, as far as they are known.
    pub fn works_of(&self, fonso: &FonsoId) -> Arc<BTreeSet<String>> {
        self.views.works_of(fonso).cloned().unwrap_or_default()
    }

    /// What this Fonso is called now, if a list says it.
    pub fn fonso_is_called(&self, fonso: &FonsoId) -> Option<String> {
        let mut names = self.views.fonso_names();
        let (_, name) = names.find(|(its, _)| *its == fonso)?;
        Some(name?.to_string())
    }

    /// Whether this question is in the list of what waits for the person.
    pub fn lists_question(&self, id: &str) -> bool {
        self.views.listed_question(&id.into()).is_some()
    }

    /// The computers whose questions are all known, so that one of theirs which isn't listed doesn't wait for the person.
    pub fn computers_with_questions(&self) -> BTreeSet<ComputerId> {
        let there = self.computers.iter();
        let there = there.filter(|its| self.views.questions_are_here(&its.key));
        there.map(|its| its.id).collect()
    }

    /// A chat or a feature has heard something from a computer, or has waited in vain.
    pub fn hears_from_a_chat(&mut self, sign: Life, now: Now) {
        let (event, id) = match sign {
            Life::Heard(id) => (Event::Heard(id), id),
            Life::Waits(id) => (Event::Waits(id), id),
        };
        let computer = self.computers.iter().find(|its| its.id == id);
        if let (Life::Heard(_), Some(key)) = (sign, computer.map(|its| its.key.clone())) {
            // Nobody knows here when it was asked, so it counts only while the app is surely awake.
            self.heard(&key, None, now);
        }
        self.tell(event, now);
    }
}
