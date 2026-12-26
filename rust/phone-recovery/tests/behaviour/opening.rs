//! Opening a file and seeing the words.

use phone_approval::Now;
use phone_recovery::opening::{Action, ChooseEnd, Event, NotOpened, Opening, Page, Trouble};
use phone_recovery::{Gave, LARGEST_FILE, LockingValue, PasskeyEnd, Which, may_be_a_file};

use crate::support::{Passkey, REAL, SECOND, output};

struct Phone {
    opening: Opening,
    now: Now,
    file: Vec<u8>,
    passkey: Passkey,
}

impl Phone {
    fn new() -> Self {
        let now = Now {
            steady: 0,
            real: REAL,
        };
        let passkey = Passkey::new(1);
        let input = [5; 32];
        let value = output(&passkey.value(&input));
        let key = cortexkit_recovery_file::RecoveryKey::new([0x42; 32]);
        let file = cortexkit_recovery_file::seal_passkey_file(&key, &passkey.id, &input, &value);
        Self {
            opening: Opening::new(now),
            now,
            file: file.expect("right"),
            passkey,
        }
    }

    fn does(&mut self, event: Event) -> Vec<Action> {
        self.opening.handle(event, self.now)
    }

    fn chooses(&mut self, end: ChooseEnd) -> Vec<Action> {
        let Action::ChooseFile(id) = self.does(Event::Choose).remove(0) else {
            panic!("a dialog");
        };
        assert!(matches!(
            self.opening.page(),
            Page::Start { is_busy: true, .. }
        ));
        assert!(self.does(Event::Choose).is_empty(), "one at a time");
        self.does(Event::Chosen(id, end))
    }

    fn asks(&mut self) -> phone_recovery::AskPasskey {
        let file = self.file.clone();
        match self.chooses(ChooseEnd::File(file)).remove(0) {
            Action::AskPasskey(ask) => ask,
            other => panic!("a passkey, not {other:?}"),
        }
    }

    fn sees_the_words(&mut self) {
        let ask = self.asks();
        let end = self.passkey.gives(&ask.input);
        self.does(Event::Passkey(ask.id, end));
        assert!(self.has_words());
    }

    fn has_words(&self) -> bool {
        matches!(self.opening.page(), Page::Words { .. })
    }

    fn trouble(&self) -> Option<Trouble> {
        match self.opening.page() {
            Page::Start {
                trouble,
                is_busy: false,
            } => trouble,
            other => panic!("the first page, not {other:?}"),
        }
    }

    fn passes(&mut self, span: i64) {
        self.now.steady += span;
    }
}

#[test]
fn a_file_its_passkey_and_the_words() {
    let mut phone = Phone::new();
    let ask = phone.asks();
    // The one that the file names, with the file's own input. Another device may have it.
    let credential = phone.passkey.id.clone();
    assert_eq!(
        ask.which,
        Which::This {
            credential,
            only_here: false
        }
    );
    assert_eq!(ask.input, [5; 32]);
    let end = phone.passkey.gives(&ask.input);
    phone.does(Event::Passkey(ask.id, end));
    let Page::Words { words, short_key } = phone.opening.page() else {
        panic!("the words");
    };
    assert_eq!(words.list().len(), 24);
    assert_eq!(short_key, "ec6a 224f");
    phone.does(Event::Back);
    assert_eq!(phone.trouble(), None);
}

#[test]
fn the_words_go_after_half_a_minute_in_the_back() {
    let mut phone = Phone::new();
    phone.sees_the_words();
    phone.does(Event::InFront(false));
    assert_eq!(phone.opening.wake_at(), Some(30 * SECOND));
    phone.passes(30 * SECOND - 1);
    phone.does(Event::InFront(true));
    assert!(phone.has_words());
    assert_eq!(phone.opening.wake_at(), None);
    phone.passes(60 * SECOND);
    phone.does(Event::Tick);
    assert!(phone.has_words(), "in front they stay");

    phone.does(Event::InFront(false));
    phone.passes(30 * SECOND);
    phone.does(Event::Tick);
    assert!(!phone.has_words());

    // Android had stopped the app, so nothing could drop them earlier. Coming back does it.
    phone.sees_the_words();
    phone.does(Event::InFront(false));
    phone.passes(3_600 * SECOND);
    phone.does(Event::InFront(true));
    assert!(!phone.has_words());
}

/// A password manager may be in front for a while.
#[test]
fn the_half_minute_begins_with_the_words() {
    let mut phone = Phone::new();
    let ask = phone.asks();
    phone.does(Event::InFront(false));
    phone.passes(50 * SECOND);
    let end = phone.passkey.gives(&ask.input);
    phone.does(Event::Passkey(ask.id, end));
    assert!(phone.has_words());
    phone.passes(30 * SECOND);
    phone.does(Event::Tick);
    assert!(!phone.has_words());
}

#[test]
fn closing_drops_everything() {
    let mut phone = Phone::new();
    phone.sees_the_words();
    phone.does(Event::Closed);
    assert_eq!(phone.trouble(), None);
    let ask = phone.asks();
    assert_eq!(phone.does(Event::Closed), [Action::EndPasskey(ask.id)]);
    let end = phone.passkey.gives(&ask.input);
    phone.does(Event::Passkey(ask.id, end));
    assert!(!phone.has_words(), "an old answer opens nothing");
}

#[test]
fn what_isnt_a_recovery_file() {
    let mut phone = Phone::new();
    let mut longer = phone.file.clone();
    longer.push(0);
    for end in [
        ChooseEnd::NotRead,
        ChooseEnd::File(Vec::new()),
        ChooseEnd::File(longer),
        ChooseEnd::File(vec![0; LARGEST_FILE + 1]),
    ] {
        assert!(phone.chooses(end).is_empty());
        assert_eq!(phone.trouble(), Some(Trouble::NotAFile));
    }
    assert!(phone.chooses(ChooseEnd::Closed).is_empty());
    assert_eq!(phone.trouble(), None);
}

#[test]
fn a_file_that_no_passkey_opens() {
    let value = |bytes: Vec<u8>| Gave::Value(LockingValue::new(bytes));
    let gives = |id: u8, gave| PasskeyEnd::Passkey {
        credential: vec![id; 20],
        gave,
    };
    let mut phone = Phone::new();
    let right = phone.passkey.value(&[5; 32]);
    for (end, why) in [
        (PasskeyEnd::NoneThere, NotOpened::NoPasskey),
        (PasskeyEnd::Failed, NotOpened::Failed),
        (PasskeyEnd::NotOnThisPhone, NotOpened::NotOnThisPhone),
        (gives(1, Gave::Nothing), NotOpened::NoValue),
        (gives(1, Gave::CannotLock), NotOpened::NoValue),
        (gives(1, value(vec![0; 32])), NotOpened::NoValue),
        (gives(2, value(right)), NotOpened::NoValue),
        (gives(1, value(vec![9; 32])), NotOpened::WrongValue),
    ] {
        let ask = phone.asks();
        phone.does(Event::Passkey(ask.id, end));
        assert_eq!(phone.trouble(), Some(Trouble::NotOpened(why)));
    }
    let ask = phone.asks();
    phone.does(Event::Passkey(ask.id, PasskeyEnd::Cancelled));
    assert_eq!(phone.trouble(), None);
}

#[test]
fn a_changed_file_never_shows_words() {
    for place in 0..Phone::new().file.len() {
        let mut phone = Phone::new();
        phone.file[place] ^= 1 << (place % 8);
        let file = phone.file.clone();
        if let Some(Action::AskPasskey(ask)) = phone.chooses(ChooseEnd::File(file)).pop() {
            // The passkey answers for what it's asked, and as whom it's asked.
            let Which::This { credential, .. } = ask.which else {
                panic!("exactly this one");
            };
            let gave = Gave::Value(LockingValue::new(phone.passkey.value(&ask.input)));
            phone.does(Event::Passkey(
                ask.id,
                PasskeyEnd::Passkey { credential, gave },
            ));
        }
        assert!(phone.trouble().is_some(), "byte {place}");
    }
}

/// What is surely none is never copied, because it may be something private that was chosen by mistake.
#[test]
fn a_look_at_the_beginning_tells_most_other_files_apart() {
    let file = Phone::new().file;
    assert!(may_be_a_file(&file));
    assert!(!may_be_a_file(b"dear diary"));
    assert!(!may_be_a_file(&file[..10]));
    let mut long = file;
    long.resize(LARGEST_FILE + 1, 0);
    assert!(!may_be_a_file(&long));
}
