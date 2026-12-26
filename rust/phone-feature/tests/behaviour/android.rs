//! Android's own pages, sealed lines and rows of the bell in the toy world: every end is reached, and each order has one.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use phone_feature::world::{Dice, Promise, Said, Toy, run, run_one};
use phone_feature::{
    AndroidEnd, AskAndroid, AskPasskey, Boxed, Call, ComputerKey, Event, Facts, Feature, Found,
    Key, Millis, Now, Number, Order, PageNumber, PasskeyGave, Random, Waits, Which, WipedBytes,
};
use phone_recovery::PasskeyId;

/// The most bytes of a file that the page opens.
const MOST: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
enum OnSafe {
    Make,
    Save,
    Look,
    /// Nobody wants what is open at Android's any more.
    GiveUp,
}

/// Whether the page was opened by a row of the bell.
type ByARow = bool;

/// A page that makes one thing with a passkey and saves it as a file. What was made and isn't saved is kept sealed, and waits in the bell.
#[derive(Default)]
struct Safe {
    page: Option<PageNumber>,
    last: u64,
    /// What is open at Android's, and whether it was forgotten.
    open: BTreeMap<Number, bool>,
    /// When it was made.
    made: Option<Millis>,
    waits: Arc<[Waits<ByARow>]>,
    has_begun: bool,
    /// It has the same row twice in the bell.
    doubles: bool,
    seen: Seen,
}

/// Everything that has happened to it, in a few words each.
type Seen = Arc<Mutex<BTreeSet<String>>>;
type Orders = Vec<Order<ByARow, bool>>;

impl Safe {
    fn asks(&mut self, what: AskAndroid) -> Orders {
        self.last += 1;
        let number = Number(self.last);
        self.open.insert(number, false);
        vec![Order::Android { number, what }]
    }

    fn is_made(&mut self, since: Option<Millis>) {
        self.made = since;
        let row = since.map(|since| Waits {
            code: "unsaved",
            computer: "studio".into(),
            since,
            opens: true,
        });
        let rows = row.into_iter();
        let count = if self.doubles { 2 } else { 1 };
        self.waits = rows.flat_map(|row| vec![row; count]).collect();
    }

    fn sees(&self, what: &str) {
        let mut seen = self.seen.lock().expect("nobody panics with it");
        seen.insert(what.to_owned());
    }

    fn has_ended(&mut self, number: Number, end: AndroidEnd, now: Now) -> Orders {
        let was_forgotten = self.open.remove(&number);
        let was_forgotten = was_forgotten.expect("one end for each, and none for anything else");
        self.sees(&format!("{end:?}"));
        if was_forgotten && end != AndroidEnd::Cancelled {
            self.sees("forgotten, and done all the same");
        }
        let line = Key::sealed("made");
        let value = match end {
            AndroidEnd::Passkey {
                gave: PasskeyGave::Value(_),
                ..
            } => {
                self.is_made(Some(now.real));
                Some(now.real.to_be_bytes().to_vec())
            }
            AndroidEnd::Saved => {
                self.is_made(None);
                None
            }
            AndroidEnd::Opened(bytes) => {
                assert!(bytes.bytes().len() <= MOST + 1);
                if bytes.bytes().len() > MOST {
                    self.sees("too long");
                }
                return Vec::new();
            }
            _ => return Vec::new(),
        };
        vec![Order::Keep {
            key: line,
            about: None,
            value,
        }]
    }
}

impl Feature for Safe {
    const NAME: &'static str = "safe";
    const CHANGES: &'static [(&'static str, &'static str)] = &[];
    const KEEPS: usize = 0;
    const LASTS: usize = 100;
    type Open = ByARow;
    type Input = OnSafe;
    /// Whether something waits to be saved.
    type Page = bool;

    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(&mut self, event: Event<ByARow, OnSafe>, _: &Arc<Facts>, now: Now) -> Orders {
        let mut orders = match event {
            Event::Facts if !std::mem::replace(&mut self.has_begun, true) => {
                vec![Order::Find(Key::sealed("made"))]
            }
            Event::Opened(page, by_a_row) => {
                self.page = Some(page);
                if by_a_row {
                    self.sees("opened by a row");
                }
                Vec::new()
            }
            Event::Closed(_) => {
                self.page = None;
                Vec::new()
            }
            Event::Found(_, found) => {
                self.sees(&format!("found {found:?}"));
                match found {
                    Found::Value(value) if self.made.is_none() => {
                        let since = value.try_into().expect("a moment");
                        self.is_made(Some(Millis::from_be_bytes(since)));
                    }
                    _ => {}
                }
                Vec::new()
            }
            Event::Input(_, OnSafe::Make) => self.asks(AskAndroid::Passkey(AskPasskey {
                id: PasskeyId::of_a_test(1),
                which: match self.made {
                    None => Which::New {
                        shown_as: "The garden".to_owned(),
                    },
                    Some(_) => Which::AnyHere,
                },
                input: [7; 32],
            })),
            Event::Input(_, OnSafe::Save) => self.asks(AskAndroid::SaveFile {
                name: "garden".to_owned(),
                bytes: WipedBytes::new(vec![1; 3]),
            }),
            Event::Input(_, OnSafe::Look) => self.asks(AskAndroid::OpenFile { most: MOST }),
            Event::Input(_, OnSafe::GiveUp) => {
                let mut orders = Vec::new();
                for (number, was_forgotten) in &mut self.open {
                    *was_forgotten = true;
                    orders.push(Order::Forget(*number));
                }
                orders
            }
            Event::Android(number, end) => self.has_ended(number, end, now),
            _ => return Vec::new(),
        };
        let shown = self
            .page
            .map(|page| Order::Shows(page, self.made.is_some()));
        orders.extend(shown);
        orders
    }

    fn wake_at(&self) -> Option<Millis> {
        None
    }

    fn waits(&self) -> Arc<[Waits<ByARow>]> {
        self.waits.clone()
    }

    fn of_a_card(kind: &str, _: &ComputerKey, card: &str) -> Option<ByARow> {
        (kind == "safe").then_some(card == "a row")
    }
}

/// The person at that page.
#[derive(Default)]
struct Person {
    doubles: bool,
    seen: Seen,
    files: usize,
}

impl Toy for Person {
    type Feature = Safe;

    fn begins(&self, _: Random) -> Safe {
        Safe {
            doubles: self.doubles,
            seen: self.seen.clone(),
            ..Safe::default()
        }
    }

    fn opens(&mut self, _: &Facts, _: &mut Dice) -> Option<ByARow> {
        Some(false)
    }

    fn does(&mut self, _: &bool, dice: &mut Dice) -> Option<OnSafe> {
        let all = [OnSafe::Make, OnSafe::Save, OnSafe::Look, OnSafe::GiveUp];
        Some(all[dice.below(all.len())])
    }

    fn answers(&mut self, _: &ComputerKey, _: &Call) -> Said {
        unreachable!("it asks no computer")
    }

    fn frame(&mut self, _: &ComputerKey, _: &Call) -> Option<Vec<u8>> {
        None
    }

    fn changes(&mut self, _: &ComputerKey, _: &Call) -> Said {
        unreachable!("it changes nothing at one")
    }

    fn has_a_passkey(&mut self, ask: &AskPasskey) -> Option<(Vec<u8>, Vec<u8>)> {
        Some((vec![1; 16], ask.input.to_vec()))
    }

    fn saves_a_file(&mut self, name: &str, bytes: &[u8]) {
        assert_eq!((name, bytes), ("garden", &[1; 3][..]));
        self.files += 1;
        let mut seen = self.seen.lock().expect("nobody panics with it");
        seen.insert("a file is there".to_owned());
    }

    fn chooses_a_file(&mut self, dice: &mut Dice) -> Option<Vec<u8>> {
        (!dice.once_in(6)).then(|| vec![2; dice.below(9)])
    }

    fn moves(&mut self, _: &mut Dice) {}

    fn is_right(&self, _: &ByARow, page: &bool, _: &Facts) -> Result<(), String> {
        let _ = page;
        Ok(())
    }
}

/// Whoever builds on this has their page only tried out as far as the world goes. So nothing that Android can say may be missing in it.
#[test]
fn the_toy_world_has_every_end_of_androids_pages() {
    let seen = Seen::default();
    let person = |_: &mut Dice| Person {
        seen: seen.clone(),
        ..Person::default()
    };
    run(person, 0..300);
    let all = [
        "Passkey(Value(WipedBytes(..)))",
        "Passkey(Nothing)",
        "Passkey(CannotLock)",
        "NoneThere",
        "NotOnThisPhone",
        "Saved",
        "Opened(..)",
        "Cancelled",
        "Failed",
        "too long",
        "forgotten, and done all the same",
        "a file is there",
        "found Nothing",
        "found Value(8 bytes)",
        "found Unreadable",
        "opened by a row",
    ];
    let expected: BTreeSet<String> = all.map(str::to_owned).into();
    assert_eq!(*seen.lock().expect("nobody panics with it"), expected);
}

#[test]
fn two_rows_that_nobody_can_tell_apart_are_found() {
    let person = |_: &mut Dice| Person {
        doubles: true,
        ..Person::default()
    };
    let broken = (0..100).find_map(|seed| run_one(person, seed).err());
    let promise = broken.expect("somebody makes one").promise;
    assert_eq!(promise, Promise::RowsAreDifferent);
}

/// The core compares the piece and not what is in it. So a box may make a new one only when the feature has given another one.
#[test]
fn the_rows_go_through_a_box_and_stay_the_same_piece() {
    let mut safe = Safe::default();
    safe.is_made(Some(5));
    let mut boxed = Boxed::new(safe);
    let first = boxed.waits().clone();
    assert_eq!(
        (first.len(), first[0].code, first[0].since),
        (1, "unsaved", 5)
    );
    assert_eq!(first[0].opens.clone().open::<ByARow>(), Some(true));
    assert!(Arc::ptr_eq(&first, boxed.waits()));
    let mut none = Boxed::new(Safe::default());
    let first = none.waits().clone();
    assert!(first.is_empty() && Arc::ptr_eq(&first, none.waits()));

    let studio = ComputerKey::from("studio");
    let opens = none.of_a_card("safe", &studio, "a row");
    assert_eq!(opens.and_then(|what| what.open::<ByARow>()), Some(true));
    assert!(none.of_a_card("garden", &studio, "a row").is_none());
}
