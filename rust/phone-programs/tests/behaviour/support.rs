//! A computer that says what a test wants, and somebody who looks and presses.

pub use phone_programs::*;
pub use serde_json::{Value, json};

pub const CLAUDE: &str = "oauth:anthropic";
pub const OPEN: Offers = Offers {
    status: true,
    install: true,
};

pub fn key(name: &str) -> ComputerKey {
    ComputerKey::from(name)
}

/// The rules, with a clock that the test moves.
pub struct Phone {
    pub programs: Programs,
    pub now: Millis,
    /// The readings that wait for their answer.
    pub readings: Vec<(ReadId, ComputerKey)>,
    /// All installs that were ever asked for.
    pub installs: Vec<(InstallId, ComputerKey, String)>,
    pub reads: usize,
    pub notes: usize,
}

impl Phone {
    /// Paired with studio, which is there and lets a phone do everything.
    pub fn new() -> Self {
        let mut phone = Self {
            programs: Programs::new(),
            now: 1_000_000,
            readings: Vec::new(),
            installs: Vec::new(),
            reads: 0,
            notes: 0,
        };
        phone.tell(Event::Paired(vec![key("studio")]));
        phone.tell(Event::SessionUp(key("studio")));
        phone.tell(Event::Offers(key("studio"), OPEN));
        phone
    }

    pub fn tell(&mut self, event: Event) {
        for order in self.programs.handle(event, self.now) {
            match order {
                Order::Read { id, computer, .. } => {
                    self.reads += 1;
                    self.readings.push((id, computer));
                }
                Order::Install { id, computer, call } => {
                    self.installs.push((id, computer, call.params));
                }
                Order::Note(..) => self.notes += 1,
            }
        }
    }

    /// The only reading under way ends so.
    pub fn read(&mut self, came: Came) {
        assert_eq!(self.readings.len(), 1, "one reading is under way");
        let (id, _) = self.readings.remove(0);
        self.tell(Event::Read(id, came));
    }

    pub fn hears(&mut self, rows: &[Value]) {
        self.read(Came::Answer(status(rows)));
    }

    /// The last install ends so.
    pub fn ended(&mut self, end: End) {
        let id = self.installs.last().expect("an install").0;
        self.tell(Event::Ended(id, end));
    }

    pub fn opens(&mut self, program: Program) {
        self.tell(Event::Open {
            computer: key("studio"),
            program,
        });
    }

    pub fn sheet(&self) -> &Sheet {
        self.programs.sheet().expect("an open sheet")
    }

    pub fn page(&self) -> &Page {
        &self.sheet().page
    }

    pub fn presses(&mut self, button: Button) {
        let page = self.sheet().id;
        self.tell(Event::Press(page, button));
    }

    /// The sheet about Claude Code is open, and the computer has said this about it.
    pub fn with_sheet(row: Value) -> Self {
        let mut phone = Self::new();
        phone.opens(Program::ClaudeCode);
        phone.hears(&[row]);
        phone
    }

    /// "Install" is pressed, and the request is out.
    pub fn pressed() -> Self {
        let mut phone = Self::with_sheet(missing());
        phone.presses(Button::Install);
        assert_eq!(phone.installs.len(), 1);
        phone
    }

    pub fn is_refused(&mut self, card: &str, harness: &str, is_broken: bool) {
        self.tell(Event::Refused {
            card: CardId(card.into()),
            computer: key("studio"),
            harness: harness.into(),
            is_broken,
        });
    }

    pub fn sees(&mut self, card: &str) {
        self.tell(Event::InSight(vec![Shown::Card(CardId(card.into()))]));
    }

    pub fn card(&self, card: &str) -> Card {
        let card = self.programs.card(&CardId(card.into()));
        card.expect("a card")
    }

    pub fn needs(&self, sign_in: &str) -> Needs {
        self.programs.needs(&key("studio"), sign_in)
    }

    /// The time passes, and the clock rings when it was asked to.
    pub fn waits(&mut self, span: Millis) {
        let until = self.now + span;
        while let Some(at) = self.programs.wake_at().filter(|at| *at <= until) {
            self.now = at;
            self.tell(Event::Tick);
        }
        self.now = until;
    }
}

pub fn status(rows: &[Value]) -> Vec<u8> {
    json!({"result": {"harnesses": rows}}).to_string().into()
}

/// The answer to an install.
pub fn row(row: Value) -> End {
    End::Answer(json!({"result": row}).to_string().into())
}

/// `value` with the members of `more` put over its own.
pub fn with(mut value: Value, more: Value) -> Value {
    let members = value.as_object_mut().expect("an object");
    for (name, member) in more.as_object().expect("an object") {
        members.insert(name.clone(), member.clone());
    }
    value
}

pub fn claude(state: &str) -> Value {
    json!({"harness": "claude-code", "can_install": true, "sign_ins": [CLAUDE], "state": state})
}

pub fn missing() -> Value {
    with(
        claude("not_installed"),
        json!({"download_bytes": 231_000_000}),
    )
}

pub fn installing(received: u64) -> Value {
    with(
        claude("installing"),
        json!({"received_bytes": received, "total_bytes": 231_000_000}),
    )
}

pub fn asks() -> Page {
    Page::Asks {
        size: Some(231_000_000),
    }
}

pub fn runs(received: u64) -> Page {
    let total = Some(231_000_000);
    Page::Runs(Bar::Loading { received, total })
}

pub fn refused(code: &str) -> End {
    End::Refused {
        detail: None,
        code: code.into(),
        message: Some("their words".into()),
    }
}

/// Random numbers that are the same in every run (SplitMix64).
pub struct Random(pub u64);

impl Random {
    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }
}
