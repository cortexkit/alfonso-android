//! The state machine of the form: takes an event, applies it, and then says what is due.

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId, QuestionId};
use phone_pictures::Creature;
use phone_programs::ModelsWhy;
use phone_views::{Asker, ComputerName};
use serde_json::{Value, json};

use crate::answer::Heard;
use crate::form::{
    Action, Event, Field, FormPage, MadeOf, Model, ModelRow, NotYet, Opening, PersonaNow,
    PersonaPreview, PersonaRow, ReportsTo, Runner, RunnerRow, TextField,
};
use crate::hire::{HireFacts, HireNow, HirePage, HireRequest, Stage};
use crate::key::{Standing, hex, key_of};
use crate::limits::{NAME, PURPOSE};
use crate::names::Names;
use crate::places::{Place, PlaceKind};
use crate::proposal::{Persona, Proposal};
use crate::wire::{PersonaChoice, read_personas};
use crate::words::Words;

/// The persona that every computer has. It's used as long as nobody knows the choices.
const EVERYWHERE: &str = "swe-head";

/// The form for a new Fonso. See the [crate] for how it's used.
#[derive(Debug)]
pub struct Hiring {
    /// Its own random id. With it, two forms with the same words hire two Fonsos, and the same form only one.
    pub(crate) id: [u8; 32],
    pub(crate) computer: ComputerKey,
    pub(crate) computer_name: Arc<ComputerName>,
    pub(crate) place: Place,
    pub(crate) runners: Vec<Runner>,
    pub(crate) proposal: Option<Proposed>,

    pub(crate) purpose: TextField,
    pub(crate) name: TextField,
    pub(crate) persona: Pick,
    pub(crate) harness: Arc<str>,
    /// Who offers the model, and the word for it.
    pub(crate) model: Option<(Arc<str>, Arc<str>)>,
    pub(crate) reports_to: Option<FonsoId>,
    pub(crate) creature: Creature,

    has_picture: bool,
    personas: Vec<PersonaChoice>,
    models: Vec<Model>,
    /// Why the last list of models for the chosen runner was empty, for the page to say.
    models_empty: Option<ModelsWhy>,
    made_of: Option<MadeOf>,

    pub(crate) last: Option<Last>,
    /// The page of the hire stands in front of the form.
    pub(crate) is_hiring: bool,
    pub(crate) now: Option<HireNow>,
    /// Every hire that somebody has spoken of, by its key. Android can bring back a form from before a press, or from before the
    /// last letter. The person then fills it in once more, and with the same words it's still the same hire.
    known: BTreeMap<String, Known>,
    /// Android has brought the form back, and the hires from before aren't known yet.
    pub(crate) is_checking: bool,
    /// Android has brought the form back, perhaps from before a press that nobody remembers.
    pub(crate) is_restored: bool,
    /// How often the computer has refused for good what this form has said, for each text that it has sent. A text is known by the number
    /// that `print` makes of it. The next key needs it.
    pub(crate) refusals: BTreeMap<u64, u32>,
    /// What the last hire is about.
    facts: Arc<HireFacts>,

    page: FormPage,
    /// Something that a hire would carry has changed, and it wasn't the person.
    has_changed_by_itself: bool,
    /// The number of the first page that shows all values as they are now, but for what the person has typed or chosen since.
    values_since: u64,
    actions: Vec<Action>,
}

/// The proposal that the form changes.
#[derive(Clone, Debug)]
pub(crate) struct Proposed {
    pub question: QuestionId,
    pub proposal: Proposal,
    /// The persona and the changes were too long for the saved state, and this is a print of them. Until they come back, nothing
    /// can be sent.
    pub missing: Option<u64>,
}

/// A hire that somebody has spoken of.
#[derive(Clone, Debug)]
struct Known {
    facts: Arc<HireFacts>,
    now: HireNow,
    /// Whoever sends the hires still has this hire. If not, only what is known about its key is left.
    is_there: bool,
}

/// Which persona is chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Pick {
    /// Nobody has chosen yet, and the choices aren't known.
    Everywhere,
    /// The one of the proposal, with all that the proposal has changed about it.
    Proposed,
    /// One of the choices.
    Chosen(String),
}

/// The last hire of this form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Last {
    pub key: String,
    /// A print of everything that it carried beside the key.
    pub print: u64,
    /// The refusals for good before it, out of which its key was made.
    pub refusals: u32,
    pub standing: Standing,
    /// The hire whose line it takes the place of, until its own is written.
    pub instead_of: Option<String>,
}

/// What to do after an event.
#[derive(Clone, Debug, PartialEq)]
pub struct Output {
    /// To be done in this order.
    pub actions: Vec<Action>,
    /// The page is another one, and the screen has to draw it. A text that the person types is no change by itself.
    pub has_changed: bool,
}

impl Hiring {
    /// Opens the form.
    pub fn open(opening: Opening) -> (Self, Output) {
        let Opening {
            id,
            computer,
            computer_name,
            place,
            reports_to,
            taken_names,
            runners,
            creature,
            proposal,
        } = opening;
        let proposed = proposal.as_ref().map(|(_, proposal)| proposal);
        let name = match proposed {
            Some(proposal) => proposal.name().into(),
            None => suggested_name(&place, &taken_names),
        };
        let purpose = proposed.and_then(Proposal::purpose).unwrap_or_default();
        let harness = proposed.and_then(Proposal::harness).map(Arc::from);
        let first = || runners.first().map(|runner| runner.harness.clone());
        let model = proposed.and_then(Proposal::model);
        let its_head = proposed
            .and_then(Proposal::placement)
            .and_then(|place| place.reports_to.as_deref().map(FonsoId::from));
        let form = Self::with(Parts {
            id,
            purpose: purpose.into(),
            name: name.as_str().into(),
            persona: match proposed {
                Some(_) => Pick::Proposed,
                None => Pick::Everywhere,
            },
            harness: harness.or_else(first).unwrap_or_default(),
            model: model.map(|its| (its.provider.as_str().into(), its.model.as_str().into())),
            reports_to: its_head.or(reports_to),
            creature,
            last: None,
            refusals: BTreeMap::new(),
            is_hiring: false,
            now: None,
            proposal: proposal.map(|(question, proposal)| Proposed {
                question,
                proposal,
                missing: None,
            }),
            computer,
            computer_name,
            place,
            runners,
        });
        form.begins()
    }

    pub(crate) fn begins(mut self) -> (Self, Output) {
        if self.is_hiring {
            let words = self.words_of_the_hire().unwrap_or_default();
            self.facts = Arc::new(HireFacts::read(&words.to_string()));
        }
        self.actions = vec![
            Action::ReadPersonas,
            Action::ReadModels {
                harness: self.harness.clone(),
            },
            Action::Draw(self.creature.clone()),
        ];
        self.reads_what_its_made_of();
        let output = self.finish();
        (self, output)
    }

    pub(crate) fn with(parts: Parts) -> Self {
        let field = |text: Words, most| TextField {
            number: 1,
            text,
            most,
        };
        let page = FormPage {
            number: 0,
            place: parts.place.clone(),
            computer: parts.computer_name.clone(),
            purpose: TextField::default(),
            needs_purpose: false,
            name: TextField::default(),
            known_as: None,
            persona: PersonaNow {
                title: None,
                from: None,
                is_proposed: false,
            },
            personas: Vec::new(),
            proposed_persona: None,
            made_of: None,
            preview: None,
            changes: Vec::new(),
            reports_to: None,
            runners: Vec::new(),
            models: Vec::new(),
            model: None,
            models_empty: None,
            creature: parts.creature.fingerprint(),
            has_picture: false,
            folders: Vec::new(),
            is_proposed: false,
            can: Ok(()),
            hire: None,
        };
        Self {
            id: parts.id,
            computer: parts.computer,
            computer_name: parts.computer_name,
            place: parts.place,
            runners: parts.runners,
            proposal: parts.proposal,
            purpose: field(parts.purpose, PURPOSE),
            name: field(parts.name, NAME),
            persona: parts.persona,
            harness: parts.harness,
            model: parts.model,
            reports_to: parts.reports_to,
            creature: parts.creature,
            has_picture: false,
            personas: Vec::new(),
            models: Vec::new(),
            models_empty: None,
            made_of: None,
            last: parts.last,
            is_hiring: parts.is_hiring,
            now: parts.now,
            known: BTreeMap::new(),
            is_checking: false,
            is_restored: false,
            refusals: parts.refusals,
            facts: Arc::default(),
            page,
            has_changed_by_itself: true,
            values_since: 0,
            actions: Vec::new(),
        }
    }

    /// Takes one event and says what to do now.
    pub fn handle(&mut self, event: Event) -> Output {
        self.take(event);
        self.finish()
    }

    /// What the page shows now.
    pub fn page(&self) -> &FormPage {
        &self.page
    }

    /// The question of the proposal that this form changes.
    pub fn question(&self) -> Option<&QuestionId> {
        self.proposal.as_ref().map(|proposed| &proposed.question)
    }

    /// The key of the last hire of this form, by which it's found again after a start of the app.
    pub fn key(&self) -> Option<&str> {
        self.last.as_ref().map(|last| last.key.as_str())
    }

    fn take(&mut self, event: Event) {
        match event {
            Event::Typed {
                field,
                number,
                text,
            } => self.typed(field, number, text),
            Event::Persona(id) => {
                let is_the_proposed = self.proposed_persona_id() == Some(&id);
                let mut choices = self.personas.iter();
                if is_the_proposed {
                    self.picks(Pick::Proposed);
                } else if choices.any(|choice| choice.id == id && choice.can_be_chosen) {
                    self.picks(Pick::Chosen(id));
                }
            }
            Event::ProposedPersona => {
                if self.proposal.is_some() {
                    self.picks(Pick::Proposed);
                }
            }
            Event::ReportsTo(head) => {
                let is_one = |id: &FonsoId| self.heads().iter().any(|head| head.fonso == *id);
                if self.is_free() && self.place.is_workspace() && head.as_ref().is_none_or(is_one) {
                    self.reports_to = head;
                }
            }
            Event::Runner(harness) => {
                let is_one = self.runners.iter().any(|runner| runner.harness == harness);
                if self.is_free() && is_one && self.harness != harness {
                    self.harness = harness;
                    self.model = None;
                    self.reads_the_models();
                }
            }
            Event::Model { provider, model } => {
                let mut models = self.models.iter();
                if self.is_free()
                    && models.any(|one| (&one.provider, &one.model) == (&provider, &model))
                {
                    self.model = Some((provider, model));
                }
            }
            Event::Another(seed) => {
                if self.is_free() {
                    self.creature.seed = seed;
                    self.has_picture = false;
                    self.actions.push(Action::Draw(self.creature.clone()));
                }
            }

            Event::Hire { page } => {
                if page >= self.values_since && self.can().is_ok() {
                    self.hires();
                }
            }
            Event::TryAgain => {
                let page = self.hire_page();
                if page.is_some_and(|page| page.offers.try_again)
                    && let Some(last) = &self.last
                {
                    self.actions.push(Action::TryAgain(last.key.clone()));
                    self.now = Some(under_way(&last.standing));
                }
            }
            Event::Back => self.goes_back(),
            Event::Seen => {
                if self.now.as_ref().is_some_and(HireNow::rests)
                    && let Some(key) = self.key().map(str::to_owned)
                {
                    self.has_seen(&key);
                }
            }

            Event::Personas(body) => {
                if let Some(personas) = body.and_then(|body| read_personas(&body)) {
                    self.has_the_personas(personas);
                }
            }
            Event::Models {
                harness,
                models,
                why,
            } => {
                if let Some(models) = models.filter(|_| harness == self.harness) {
                    self.models = models;
                    let is_named = self.runners.iter().any(|runner| {
                        runner.harness == self.harness && !runner.name.trim().is_empty()
                    });
                    self.models_empty = why.filter(|why| {
                        self.models.is_empty() && (is_named || matches!(why, ModelsWhy::Program(_)))
                    });
                    let mut models = self.models.iter();
                    if self.model.is_none()
                        && !self.is_hiring
                        && let Some(first) = models.find(|model| !model.only_by_hand)
                    {
                        self.model = Some((first.provider.clone(), first.model.clone()));
                        self.has_changed_by_itself = true;
                    }
                }
            }
            Event::MadeOf { persona, made_of } => {
                if self.persona_id().as_deref() == Some(&persona) {
                    self.made_of = made_of;
                }
            }
            Event::Picture {
                fingerprint,
                is_there,
            } => {
                if fingerprint == self.creature.fingerprint() {
                    self.has_picture = is_there;
                }
            }
            Event::Hired { key, facts, now } => self.hears_of_a_hire(key, facts, now),
            Event::HiresAreKnown => {
                self.is_checking = false;
                let print = self
                    .words_of_the_hire()
                    .map(|words| print(&words.to_string()));
                if let Some(key) = print.and_then(|print| self.same_hire(print)) {
                    self.shows_the_hire(&key);
                } else if self.is_hiring && self.now.is_none() {
                    // Perhaps it was sent all the same, and only the page of its end was kept too late. The key is still the right
                    // one for the same words.
                    if let Some(last) = self
                        .last
                        .as_mut()
                        .filter(|last| last.standing == Standing::Free)
                    {
                        last.standing = Standing::MayHaveHired;
                    }
                    self.is_hiring = false;
                }
            }
            Event::Proposal(proposal) => self.has_the_proposal_again(&proposal),
        }
    }

    /// The person can change something. While a hire is on its way, the form stands still.
    fn is_free(&self) -> bool {
        !self.is_hiring
    }

    fn typed(&mut self, field: Field, number: u32, text: Words) {
        let is_free = self.is_free();
        let its = match field {
            Field::Purpose => &mut self.purpose,
            Field::Name => &mut self.name,
        };
        let is_too_much = match field {
            // One that is too long already can get shorter step by step.
            Field::Purpose => {
                let length = |text: &Words| text.as_str().trim().chars().count();
                length(&text) > PURPOSE && length(&text) >= length(&its.text)
            }
            Field::Name => text.as_str().trim().contains(is_line_break),
        };
        if !is_free || is_too_much {
            // The screen writes back what was there.
            its.number = its.number.max(number) + 1;
            return;
        }
        if number != its.number {
            // The field was written anew at the same moment. What was typed counts, and the screen has to be told.
            its.number = its.number.max(number) + 1;
        }
        its.text = text;
    }

    fn picks(&mut self, persona: Pick) {
        if self.is_free() && persona != self.persona {
            self.persona = persona;
            self.reads_what_its_made_of();
        }
    }

    fn has_the_personas(&mut self, personas: Vec<PersonaChoice>) {
        self.personas = personas;
        if self.persona != Pick::Everywhere || self.is_hiring {
            return;
        }
        let mut choices = (self.personas.iter()).filter(|choice| choice.can_be_chosen);
        let first = choices.clone().next();
        if let Some(choice) = choices.find(|choice| choice.is_default).or(first) {
            self.persona = Pick::Chosen(choice.id.clone());
            self.has_changed_by_itself = true;
            self.reads_what_its_made_of();
        }
    }

    fn has_the_proposal_again(&mut self, proposal: &Proposal) {
        if let Some(proposed) = &mut self.proposal
            && let Some(missing) = proposed.missing
            && print_of_the_long_parts(proposal.decision()) == missing
        {
            proposed.proposal = proposal.clone();
            proposed.missing = None;
        }
    }

    fn reads_the_models(&mut self) {
        self.models.clear();
        self.models_empty = None;
        self.actions.push(Action::ReadModels {
            harness: self.harness.clone(),
        });
    }

    fn reads_what_its_made_of(&mut self) {
        self.made_of = None;
        if let Some(persona) = self.persona_id() {
            self.actions.push(Action::ReadMadeOf { persona });
        }
    }

    // The hire.

    fn hires(&mut self) {
        let Some(words) = self.words_of_the_hire() else {
            return;
        };
        let text = words.to_string();
        let print = print(&text);
        let same = self
            .same_hire(print)
            .filter(|same| self.key() != Some(same));
        let is_there = |key: &String| self.known.get(key).is_some_and(|known| known.is_there);
        if let Some(same) = same.as_ref().filter(|same| is_there(same)) {
            // This very form was sent already, and the person doesn't know it.
            return self.shows_the_hire(same);
        }
        let mut refusals = self.refusals.get(&print).copied().unwrap_or_default();
        let mut key = key_of(&self.id, &self.computer, &text, refusals);
        // A form from before a refusal walks past the keys that are used up as far as somebody has told it of them. The others it tries
        // again, and the computer repeats the refusal.
        while (self.known.get(&key)).is_some_and(|known| known.now.is_refused_for_good()) {
            refusals += 1;
            key = key_of(&self.id, &self.computer, &text, refusals);
        }
        let last = self.last.take();
        // The person can have changed something and changed it back. Then it's the old key once more, with all that is known about it.
        let standing = (self.known.get(&key).map(|known| &known.now.standing)).or(last
            .as_ref()
            .filter(|last| last.key == key)
            .map(|last| &last.standing));
        let standing = match standing.cloned().unwrap_or_default() {
            // The app can have sent it after the moment out of which the form has come back.
            Standing::Free if self.is_restored => Standing::MayHaveHired,
            standing => standing,
        };
        let instead_of = last.and_then(|last| match last.key == key {
            true => last.instead_of,
            // If the last hire was never written down, the line of the hire before that one is still there.
            false => Some(last.instead_of.unwrap_or(last.key)),
        });
        // It can have its own old key again, and nothing takes the place of itself.
        let instead_of = instead_of.filter(|old| *old != key);
        if let Some(old) = instead_of.as_ref().and_then(|old| self.known.get_mut(old)) {
            old.is_there = false;
        }
        let mut params = json!({ "request_key": key });
        if let (Some(params), Value::Object(words)) = (params.as_object_mut(), words) {
            params.extend(words);
        }
        let params = params.to_string();
        self.facts = Arc::new(HireFacts::read(&params));
        self.now = Some(under_way(&standing));
        self.last = Some(Last {
            key: key.clone(),
            print,
            refusals,
            standing: standing.clone(),
            instead_of: instead_of.clone(),
        });
        self.is_hiring = true;
        self.actions.push(Action::Hire(HireRequest {
            key,
            computer: self.computer.clone(),
            params,
            standing,
            instead_of,
        }));
    }

    /// Everything that the hire carries, but for the key. `None` if something is missing.
    ///
    /// The computer compares a repeated request with the first one. So the same form has to give the same words each time.
    pub(crate) fn words_of_the_hire(&self) -> Option<Value> {
        let (provider, model) = self.model.as_ref()?;
        let proposed = self.proposal.as_ref().map(|proposed| &proposed.proposal);
        let name = self.name.text.as_str().trim();
        let purpose = self.purpose.text.as_str().trim();
        let mut words = json!({
            "name": name,
            "tag": proposed.and_then(Proposal::tag).unwrap_or(name),
            "placement": self.placement(proposed),
            "persona": self.persona_as_sent(proposed)?,
            "harness": &*self.harness,
            "model": { "provider": &**provider, "model": &**model },
            "purpose": (!purpose.is_empty()).then_some(purpose),
            "avatar": {
                "type": &*self.creature.kind,
                "version": self.creature.version,
                "genome": hex(&self.creature.genome()),
            },
        });
        if let Some(Proposed {
            question, proposal, ..
        }) = &self.proposal
        {
            words["proposal"] = question.as_str().into();
            if let Some(folder) = proposal.starts_in() {
                words["start_folder"] = (&**folder).into();
            }
            if self.persona == Pick::Proposed {
                if let Some(changes) = proposal.configuration() {
                    words["configuration"] = changes;
                }
                // Without it the computer would take whatever has this name by now. A written persona is in the request itself.
                if let (Some(Persona::Package { .. }), Some(digest)) = (
                    proposal.persona(),
                    proposal
                        .decision()
                        .get("persona_digest")
                        .and_then(Value::as_str),
                ) {
                    words["persona_digest"] = digest.into();
                }
            }
        }
        Some(words)
    }

    fn placement(&self, proposed: Option<&Proposal>) -> Value {
        let of_the_proposal = proposed.and_then(|its| its.decision().get("placement").cloned());
        let mut placement = of_the_proposal.unwrap_or_else(|| match &self.place.kind {
            PlaceKind::Project { id, .. } => json!({ "project_id": id, "hire": true }),
            PlaceKind::Workspace { id, .. } => {
                json!({ "role": "workspace_head", "workspace_id": id })
            }
        });
        if let Some(members) = placement
            .as_object_mut()
            .filter(|_| self.place.is_workspace())
        {
            match &self.reports_to {
                Some(head) => members.insert("reports_to".into(), head.as_str().into()),
                None => members.shift_remove("reports_to"),
            };
        }
        placement
    }

    fn persona_as_sent(&self, proposed: Option<&Proposal>) -> Option<Value> {
        Some(match &self.persona {
            Pick::Everywhere => EVERYWHERE.into(),
            Pick::Chosen(id) => id.as_str().into(),
            Pick::Proposed => proposed?.decision().get("persona")?.clone(),
        })
    }

    fn hears_of_a_hire(&mut self, key: String, facts: Arc<HireFacts>, now: HireNow) {
        if let Some(last) = self.last.as_mut().filter(|last| last.key == key) {
            last.standing = now.standing.clone();
            if !matches!(now.stage, Stage::NotStored { .. }) {
                last.instead_of = None;
            }
            if now.is_refused_for_good() {
                let refusals = self.refusals.entry(last.print).or_default();
                *refusals = (*refusals).max(last.refusals + 1);
            }
            self.now = Some(now.clone());
        }
        let is_there = !matches!(now.stage, Stage::NotStored { .. });
        self.known.insert(
            key,
            Known {
                facts,
                now,
                is_there,
            },
        );
    }

    /// The hire that came from a form with just these words, if it can go on, or if it has ended and may have left a Fonso behind.
    /// One that the computer has refused for good is none.
    fn same_hire(&self, print: u64) -> Option<String> {
        let is_it = |known: &Known| {
            let is_over = matches!(
                known.now.stage,
                Stage::Rests(Heard::Started { .. } | Heard::Abandoned { .. })
            );
            known.facts.print == print && (is_over || !known.now.standing.needs_another_key())
        };
        let own = self.key().and_then(|key| self.known.get_key_value(key));
        let mut all = own.into_iter().chain(&self.known);
        let (key, _) = all.find(|(_, known)| is_it(known))?;
        Some(key.clone())
    }

    /// This hire is the one of the form, and its page stands in front from now on.
    fn shows_the_hire(&mut self, key: &str) {
        let Some(Known { facts, now, .. }) = self.known.get(key).cloned() else {
            return;
        };
        self.last = Some(Last {
            key: key.to_owned(),
            print: facts.print,
            refusals: self.refusals.get(&facts.print).copied().unwrap_or_default(),
            standing: now.standing.clone(),
            instead_of: None,
        });
        self.facts = facts;
        self.now = Some(now);
        self.is_hiring = true;
    }

    /// The person has seen how this hire has ended. Its line goes, unless only its key can find out whether somebody was hired.
    fn has_seen(&mut self, key: &str) {
        self.actions.push(Action::Seen(key.to_owned()));
        if let Some(known) = self.known.get_mut(key) {
            known.is_there &= !matches!(known.now.standing, Standing::Free | Standing::Settled);
        }
    }

    fn goes_back(&mut self) {
        let page = self.hire_page().filter(|page| page.offers.back);
        let (Some(_), Some(key)) = (page, self.key().map(str::to_owned)) else {
            return;
        };
        self.has_seen(&key);
        self.is_hiring = false;
        if let Some(HireNow {
            stage: Stage::Rests(Heard::Refused { why, .. }),
            ..
        }) = self.now.take()
            && why.is("model_not_offered")
        {
            self.reads_the_models();
        }
    }

    // The page.

    fn heads(&self) -> &[Asker] {
        match &self.place.kind {
            PlaceKind::Workspace { heads, .. } => heads,
            PlaceKind::Project { .. } => &[],
        }
    }

    fn proposed_persona_id(&self) -> Option<&str> {
        self.proposal.as_ref()?.proposal.persona()?.id()
    }

    fn persona_id(&self) -> Option<String> {
        match &self.persona {
            Pick::Everywhere => Some(EVERYWHERE.to_owned()),
            Pick::Chosen(id) => Some(id.clone()),
            Pick::Proposed => self.proposed_persona_id().map(str::to_owned),
        }
    }

    fn can(&self) -> Result<(), NotYet> {
        let name = self.name.text.as_str().trim();
        let is_missing = |proposed: &Proposed| proposed.missing.is_some();
        if self.is_hiring {
            Err(NotYet::Hiring)
        } else if self.is_checking {
            Err(NotYet::Checking)
        } else if self.persona == Pick::Proposed && self.proposal.as_ref().is_some_and(is_missing) {
            Err(NotYet::ProposalMissing)
        } else if name.is_empty() {
            Err(NotYet::NameMissing)
        } else if name.chars().count() > NAME {
            Err(NotYet::NameTooLong)
        } else if !self.place.is_workspace() && self.purpose.text.as_str().trim().is_empty() {
            Err(NotYet::PurposeMissing)
        } else if self.model.is_none() {
            Err(NotYet::ModelMissing)
        } else if !self.has_picture {
            Err(NotYet::PictureMissing)
        } else {
            Ok(())
        }
    }

    /// The names of what the form itself knows.
    fn names(&self) -> Names {
        let mut names = Names::default();
        for runner in &self.runners {
            (names.runners).insert(runner.harness.to_string(), runner.name.clone());
        }
        for model in &self.models {
            let id = format!("{}/{}", model.provider, model.model);
            names.models.insert(id, model.name.clone());
        }
        let mut knows = |head: &Asker| {
            names.fonsos.insert(head.fonso.clone(), head.clone());
        };
        match &self.place.kind {
            PlaceKind::Project { id, head } => {
                knows(head);
                names.heads = BTreeMap::from([(id.clone(), head.fonso.clone())]);
            }
            PlaceKind::Workspace { heads, .. } => heads.iter().for_each(knows),
        }
        names
    }

    fn hire_page(&self) -> Option<HirePage> {
        if !self.is_hiring {
            return None;
        }
        let standing = self.last.as_ref().map(|last| last.standing.clone());
        let now = self.now.clone();
        // After a start of the app, nobody has said yet how it stands.
        let now = now.unwrap_or_else(|| under_way(&standing.unwrap_or_default()));
        Some(HirePage::of(&self.facts, &now, &self.names()))
    }

    /// The title of the proposal's persona, when it isn't one of the choices.
    fn proposed_persona(&self) -> Option<Arc<str>> {
        match self.proposal.as_ref()?.proposal.persona()? {
            Persona::Written(written) => Some(written.title.clone()),
            Persona::Reference(id) | Persona::Package { package: id, .. } => {
                let is_a_choice = self.personas.iter().any(|choice| choice.id == *id);
                (!is_a_choice).then(|| id.as_str().into())
            }
        }
    }

    fn persona_now(&self) -> PersonaNow {
        let id = self.persona_id();
        let choice = (self.personas.iter()).find(|choice| Some(&choice.id) == id.as_ref());
        let is_proposed = self.persona == Pick::Proposed;
        let title = match (choice, &self.persona) {
            (Some(choice), _) => Some(choice.title.clone()),
            (None, Pick::Everywhere) => None,
            (None, Pick::Proposed) => self.proposed_persona(),
            (None, Pick::Chosen(id)) => Some(id.as_str().into()),
        };
        PersonaNow {
            title,
            from: choice.and_then(|choice| choice.from.clone()),
            is_proposed,
        }
    }

    fn shows(&self) -> FormPage {
        let proposed = self.proposal.as_ref().map(|proposed| &proposed.proposal);
        let is_chosen = |provider: &Arc<str>, model: &Arc<str>| {
            (self.model.as_ref()).is_some_and(|(its, one)| (its, one) == (provider, model))
        };
        let models = self.models.iter().map(|model| ModelRow {
            is_chosen: is_chosen(&model.provider, &model.model),
            model: model.clone(),
        });
        let models: Vec<_> = models.collect();
        let named = models.iter().find(|row| row.is_chosen);
        let named = named.map(|row| row.model.name.clone());
        let word = || self.model.as_ref().map(|(_, model)| model.clone());
        let persona = self.persona_id();
        let can_choose = self.personas.iter().any(|choice| choice.can_be_chosen);
        let tag = proposed.and_then(Proposal::tag);
        FormPage {
            number: self.page.number,
            place: self.place.clone(),
            computer: self.computer_name.clone(),
            purpose: self.purpose.clone(),
            needs_purpose: !self.place.is_workspace(),
            name: self.name.clone(),
            known_as: tag
                .filter(|tag| *tag != self.name.text.as_str().trim())
                .map(Into::into),
            persona: self.persona_now(),
            personas: (self.personas.iter())
                .filter(|_| can_choose)
                .map(|choice| PersonaRow {
                    persona: choice.clone(),
                    is_chosen: Some(&choice.id) == persona.as_ref(),
                })
                .collect(),
            proposed_persona: self.proposed_persona(),
            made_of: self.made_of,
            preview: self
                .made_of
                .and(persona.as_deref())
                .map(|selector| PersonaPreview {
                    selector: selector.into(),
                    info: self
                        .personas
                        .iter()
                        .find(|choice| choice.id == selector)
                        .map(|choice| choice.info.clone()),
                }),
            changes: proposed
                .filter(|_| self.persona == Pick::Proposed)
                .map(|proposal| proposal.changes().to_vec())
                .unwrap_or_default(),
            reports_to: self.place.is_workspace().then(|| ReportsTo {
                now: self.reports_to.clone(),
                heads: self.heads().to_vec(),
            }),
            runners: (self.runners.iter())
                .map(|runner| RunnerRow {
                    runner: runner.clone(),
                    is_chosen: runner.harness == self.harness,
                })
                .collect(),
            model: named.or_else(word),
            models,
            models_empty: self.models_empty.clone(),
            creature: self.creature.fingerprint(),
            has_picture: self.has_picture,
            folders: match proposed.and_then(Proposal::starts_in) {
                Some(folder) => vec![folder.clone()],
                None => self.place.folders.clone(),
            },
            is_proposed: self.proposal.is_some(),
            can: self.can(),
            hire: self.hire_page(),
        }
    }

    fn finish(&mut self) -> Output {
        let mut page = self.shows();
        // What the screen has reported itself is no news for it.
        for (old, new) in [
            (&mut self.page.purpose, &page.purpose),
            (&mut self.page.name, &page.name),
        ] {
            if old.number == new.number {
                old.text = new.text.clone();
            }
        }
        let has_changed = page != self.page;
        if has_changed {
            page.number += 1;
        }
        if std::mem::take(&mut self.has_changed_by_itself) {
            self.values_since = page.number;
        }
        self.page = page;
        Output {
            actions: std::mem::take(&mut self.actions),
            has_changed,
        }
    }
}

/// What a form begins with, new or out of the saved state.
pub(crate) struct Parts {
    pub id: [u8; 32],
    pub computer: ComputerKey,
    pub computer_name: Arc<ComputerName>,
    pub place: Place,
    pub runners: Vec<Runner>,
    pub proposal: Option<Proposed>,
    pub purpose: Words,
    pub name: Words,
    pub persona: Pick,
    pub harness: Arc<str>,
    pub model: Option<(Arc<str>, Arc<str>)>,
    pub reports_to: Option<FonsoId>,
    pub creature: Creature,
    pub last: Option<Last>,
    pub refusals: BTreeMap<u64, u32>,
    pub is_hiring: bool,
    pub now: Option<HireNow>,
}

fn under_way(standing: &Standing) -> HireNow {
    HireNow {
        standing: standing.clone(),
        stage: Stage::Hiring {
            waits_for_computer: false,
        },
    }
}

fn is_line_break(sign: char) -> bool {
    matches!(sign, '\n'..='\r' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

/// The name of the head with the next free number, from 2 on: "Juniper-2". A workspace head gets none, because nobody stands
/// above it who it could be named after.
fn suggested_name(place: &Place, taken: &[Arc<str>]) -> String {
    let PlaceKind::Project { head, .. } = &place.kind else {
        return String::new();
    };
    let Some(head) = &head.name else {
        return String::new();
    };
    let taken: Vec<_> = taken.iter().map(|name| name.to_lowercase()).collect();
    // One of these is free, because there are more of them than names.
    let mut names = (2..=taken.len() + 2).map(|number| {
        let number = format!("-{number}");
        let head: String = head.chars().take(NAME - number.len()).collect();
        head + &number
    });
    names
        .find(|name| !taken.contains(&name.to_lowercase()))
        .unwrap_or_default()
}

/// A print of the parts of a proposal that can be long.
pub(crate) fn print_of_the_long_parts(decision: &Value) -> u64 {
    let part = |name| decision.get(name).unwrap_or(&Value::Null).to_string();
    print(&(part("persona") + "\n" + &part("configuration")))
}

/// A number made from a text, by which the same text is recognized again. It's written down, so it has to come out the same in every
/// version of the app, which Rust's own hasher doesn't promise. This is the hash FNV-1a. It protects nothing.
pub(crate) fn print(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |print, byte| {
        (print ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}
