//! Opens a persona's Make-up as a separate read-only page.

use std::{fmt, sync::Arc};

use phone_feature::{
    Call, ComputerKey, ComputerName, Event, Facts, Failure, Feature, Millis, Now, Number, Offer,
    Order, PageNumber, Random, Reach, Session,
};
use phone_hiring::PersonaPreview;
use phone_makeup::{Page, Preview, PreviewTab};
use phone_wire::{PersonaInfo, services::PREFRONTAL};

/// Opens the read-only Make-up of a persona selected on the hiring form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenMakeupPreview {
    /// The computer on which the form would hire.
    pub computer: ComputerKey,
    /// The persona selected on the form.
    pub persona: PersonaPreview,
    /// The tab in front, normally Tools on the first opening.
    pub tab: PreviewTab,
}

/// The only things a person may do in the preview.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnMakeupPreview {
    /// Another tab comes to the front.
    Shows(PreviewTab),
    /// Ask for the same persona again.
    TryAgain,
}

/// How far the reading has come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewState {
    /// The phone is waiting for the computer or its answer.
    Reading,
    /// The computer has answered about the chosen persona.
    Ready,
    /// This persona is no longer installed on the computer.
    PersonaGone,
    /// The computer doesn't know this question about a persona.
    NotOffered,
    /// Nothing readable came back. A person can ask again.
    NotRead,
}

/// The preview, without a draft, save bar or approval sheet.
#[derive(Clone, PartialEq, Eq)]
pub struct MakeupPreviewPage {
    /// The computer asked about this persona, while paired.
    pub computer: Option<Arc<ComputerName>>,
    /// The persona's display title and source, never the selector sent to the computer.
    pub persona: Option<PersonaInfo>,
    /// Which of Tools, Flows and Skills is selected.
    pub tab: PreviewTab,
    /// Whether there are rows to show.
    pub state: PreviewState,
    /// Rows of the selected tab, after a matching answer.
    pub rows: Option<Arc<Page>>,
}

impl fmt::Debug for MakeupPreviewPage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MakeupPreviewPage")
            .field("tab", &self.tab)
            .field("state", &self.state)
            .field("rows", &self.rows.as_ref().map(|page| page.lines.len()))
            .finish()
    }
}

type Orders = Vec<Order<OpenMakeupPreview, MakeupPreviewPage>>;

struct Opened {
    number: PageNumber,
    target: OpenMakeupPreview,
    state: PreviewState,
    has_seen_computer: bool,
    asked: Option<(Number, Session)>,
    answer: Option<Preview>,
    rows: Option<Arc<Page>>,
    shown: Option<MakeupPreviewPage>,
}

impl Opened {
    fn asks(&mut self, facts: &Facts, last: &mut u64, orders: &mut Orders) {
        let computer = facts.computer_with_key(&self.target.computer);
        if computer.is_none() && self.has_seen_computer {
            self.answer = None;
            self.rows = None;
            self.state = PreviewState::NotRead;
        }
        self.has_seen_computer |= computer.is_some();
        let session = computer.and_then(|its| its.session);
        if let Some((number, asked_in)) = self.asked {
            if Some(asked_in) != session {
                self.asked = None;
                self.state = PreviewState::NotRead;
                orders.push(Order::Forget(number));
            }
            return;
        }
        if self.state != PreviewState::Reading || !facts.in_front {
            return;
        }
        let Some(computer) = computer else {
            // A restored page can be opened before the paired computers have been read.
            return;
        };
        let Some(session) = session else {
            if !matches!(
                computer.reach,
                Reach::Connecting { .. } | Reach::Updating | Reach::Answering
            ) {
                self.state = PreviewState::NotRead;
            }
            return;
        };
        match computer.offers.of(PREFRONTAL, Preview::OPERATION) {
            Offer::No => self.state = PreviewState::NotOffered,
            Offer::NotKnownYet => {}
            Offer::Yes => {
                *last += 1;
                let number = Number(*last);
                self.asked = Some((number, session));
                orders.push(Order::Ask {
                    number,
                    session,
                    call: Call {
                        service: PREFRONTAL,
                        operation: Preview::OPERATION,
                        params: Preview::params(&self.target.persona.selector),
                    },
                    patience: 20_000,
                });
            }
        }
    }

    fn hears(&mut self, number: Number, result: Result<Vec<u8>, Failure>, facts: &Facts) {
        let Some((asked, session)) = self.asked else {
            return;
        };
        if asked != number {
            return;
        }
        self.asked = None;
        let current = facts
            .computer_with_key(&self.target.computer)
            .and_then(|its| its.session);
        if current != Some(session) {
            self.state = PreviewState::NotRead;
            return;
        }
        self.state = match result {
            Ok(body) => match Preview::read(&self.target.persona.selector, &body) {
                Ok(answer) => {
                    self.answer = Some(answer);
                    self.make_rows();
                    PreviewState::Ready
                }
                Err(_) => PreviewState::NotRead,
            },
            Err(Failure::Refused { code, .. }) if code == "persona_not_found" => {
                PreviewState::PersonaGone
            }
            Err(Failure::Refused { code, .. })
                if matches!(
                    code.as_str(),
                    "unknown_method" | "invalid_params" | "invalid_request"
                ) =>
            {
                PreviewState::NotOffered
            }
            Err(_) => PreviewState::NotRead,
        };
    }

    fn make_rows(&mut self) {
        self.rows = self
            .answer
            .as_ref()
            .map(|answer| Arc::new(answer.page(self.target.tab)));
    }

    fn show(&mut self, facts: &Facts, orders: &mut Orders) {
        let wire = self.answer.as_ref().and_then(Preview::persona_info);
        let choice = self.target.persona.info.as_ref();
        let info = PersonaInfo {
            title: wire
                .and_then(|info| info.title.clone())
                .or_else(|| choice?.title.clone()),
            source: wire
                .and_then(|info| info.source.clone())
                .or_else(|| choice?.source.clone()),
        };
        let page = MakeupPreviewPage {
            computer: facts
                .computer_with_key(&self.target.computer)
                .map(|its| its.name.clone()),
            persona: (info != PersonaInfo::default()).then_some(info),
            tab: self.target.tab,
            state: self.state,
            rows: self.rows.clone(),
        };
        if self.shown.as_ref() != Some(&page) {
            self.shown = Some(page.clone());
            orders.push(Order::Shows(self.number, page));
        }
    }
}

/// A separate feature so the hiring form can stay open under the preview.
#[derive(Default)]
pub struct MakeupPreview {
    last: u64,
    page: Option<Opened>,
}

impl Feature for MakeupPreview {
    const NAME: &'static str = "makeup-preview";
    const CHANGES: &'static [(&'static str, &'static str)] = &[];
    const KEEPS: usize = 0;
    type Open = OpenMakeupPreview;
    type Input = OnMakeupPreview;
    type Page = MakeupPreviewPage;

    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(
        &mut self,
        event: Event<Self::Open, Self::Input>,
        facts: &Arc<Facts>,
        _: Now,
    ) -> Orders {
        let mut orders = Vec::new();
        let matches = |page: &Opened, id| page.number == id;
        let forget = |page: Option<Opened>, orders: &mut Orders| {
            if let Some((number, _)) = page.and_then(|page| page.asked) {
                orders.push(Order::Forget(number));
            }
        };
        match event {
            Event::Opened(number, target) => {
                forget(self.page.take(), &mut orders);
                self.page = Some(Opened {
                    number,
                    target,
                    state: PreviewState::Reading,
                    has_seen_computer: false,
                    asked: None,
                    answer: None,
                    rows: None,
                    shown: None,
                });
            }
            Event::Closed(id) => {
                forget(self.page.take_if(|page| matches(page, id)), &mut orders);
            }
            Event::Input(id, input) => {
                if let Some(page) = self.page.as_mut().filter(|page| matches(page, id)) {
                    match input {
                        OnMakeupPreview::Shows(tab) if page.target.tab != tab => {
                            page.target.tab = tab;
                            page.make_rows();
                        }
                        OnMakeupPreview::TryAgain if page.state != PreviewState::Reading => {
                            page.state = PreviewState::Reading;
                            page.answer = None;
                            page.rows = None;
                        }
                        _ => {}
                    }
                }
            }
            Event::Answered(number, result) => {
                if let Some(page) = &mut self.page {
                    page.hears(number, result, facts);
                }
            }
            Event::Facts => {}
            _ => return orders,
        }
        if let Some(page) = &mut self.page {
            page.asks(facts, &mut self.last, &mut orders);
            page.show(facts, &mut orders);
        }
        orders
    }

    fn wake_at(&self) -> Option<Millis> {
        None
    }
}
