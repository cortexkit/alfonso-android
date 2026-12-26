//! An approval with a text that has to be read first, on its way through the whole core: the text comes to the screen once, a yes
//! carries its challenge, and nothing of it stays anywhere.

use phone_core::phone_approval::{By, State, TextId, TextIs};
use phone_core::{OnApproval, View};

use crate::asked::challenge_of;
use crate::support::{MINUTE, SECOND};
use crate::world::{World, at_rest};

const TEXT: &str = "To: Zoe\n\nThe orchard is in flower.";
const OPEN: &str = "consent.preview_open";

impl World {
    fn files_a_text(&mut self, needs_check: bool) -> String {
        let mut id = String::new();
        self.change_truth(|truth| {
            let fonso = truth.fonsos.keys().next().expect("there are some").clone();
            id = truth.file_card(0, &fonso, None);
            let card = truth.cards.get_mut(&(0, id.clone()));
            let card = card.expect("it was just filed");
            card.needs_check = needs_check;
            card.text = Some(TEXT.to_owned());
        });
        self.run(MINUTE);
        id
    }

    fn text_is(&self) -> TextIs {
        self.approval().text.as_ref().expect("it has a text").is
    }

    /// The text that stands on the screen.
    fn text_there(&self) -> TextId {
        let TextIs::Here { text, .. } = self.text_is() else {
            panic!("{:?}", self.approval())
        };
        assert_eq!(self.screens.text.as_ref().map(|its| its.number), Some(text));
        text
    }

    fn reads_the_text(&mut self) {
        let text = self.text_there();
        self.on_approval(OnApproval::TextWasRead(text));
        self.run(SECOND);
        assert!(self.offers_a_yes());
    }

    fn offers_a_yes(&self) -> bool {
        let mut offers = self.approval().options.iter();
        offers.any(|offer| offer.allows && offer.is_ready)
    }

    fn openings(&self) -> u32 {
        self.tally.looks.get(OPEN).copied().unwrap_or_default()
    }

    fn is_allowed_here(&self) -> bool {
        matches!(&self.approval().state, State::Settled(settled) if settled.by == By::ThisPhone)
    }
}

/// A card with a text, on its page. The text is there and wasn't read yet.
fn on_a_text(needs_check: bool) -> (World, String) {
    let mut world = at_rest(3);
    let id = world.files_a_text(needs_check);
    world.open_approval(0, &id);
    world.run(MINUTE);
    assert!(!world.offers_a_yes());
    (world, id)
}

/// 80 KB don't cross to the screen again because a name or a face has changed, or the person has scrolled.
#[test]
fn the_text_comes_once_and_the_yes_carries_its_challenge() {
    let (mut world, id) = on_a_text(false);
    let paragraphs = &world.screens.text.as_ref().expect("it's there").paragraphs;
    assert_eq!(paragraphs.len(), 3);
    world.reads_the_text();
    world.change_truth(|truth| truth.names_changed += 1);
    world.run(MINUTE);
    assert_eq!((world.screens.texts_given, world.openings()), (1, 1));
    world.tap_option("allow");
    world.run(SECOND);
    assert!(world.is_allowed_here(), "{:?}", world.approval());
    assert!(world.screens.text.is_none(), "its page doesn't name it now");
    let (_, _, params) = world.truth.asked.done.last().expect("the yes");
    assert_eq!(params["previewChallenge"], *challenge_of(&id));
}

/// Its row in the bell is one like all others.
#[test]
fn a_card_with_a_text_waits_in_the_bell() {
    let mut world = at_rest(3);
    let before = world.screens.bell.rows.len();
    let id = world.files_a_text(false);
    assert_eq!(world.screens.bell.rows.len(), before + 1);
    let rows = format!("{:?}", world.screens.bell.rows);
    assert!(rows.contains(&format!("May I do {id}?")), "{rows}");
    assert_eq!(world.openings(), 0, "nobody has opened it");
}

#[test]
fn the_back_and_the_end_of_the_session_drop_it() {
    let (mut world, _) = on_a_text(false);
    world.reads_the_text();
    let first = world.text_there();
    world.go_back();
    world.run(SECOND);
    assert!(world.screens.text.is_none());
    world.run(MINUTE);
    assert_eq!(world.openings(), 1, "nothing is opened in the back");
    world.go_front();
    world.run(MINUTE);
    assert_ne!(world.text_there(), first);
    assert!(!world.offers_a_yes(), "it has to be read again");

    world.reads_the_text();
    let second = world.text_there();
    world.break_session(0, 0);
    world.run(SECOND);
    assert!(!world.offers_a_yes());
    world.run(MINUTE);
    assert_ne!(world.text_there(), second);
    world.reads_the_text();
    world.tap_option("allow");
    world.run(SECOND);
    assert!(world.is_allowed_here());
}

/// "Verify it's you" takes the app out of the front.
#[test]
fn during_the_check_the_text_stays() {
    let (mut world, _) = on_a_text(true);
    world.reads_the_text();
    let text = world.text_there();
    world.tap_option("allow");
    world.settle();
    world.go_back();
    world.run(SECOND);
    assert_eq!(world.text_there(), text);
    world.answer_the_check(phone_core::phone_approval::Checked::Verified);
    world.go_front();
    world.run(SECOND);
    assert!(world.is_allowed_here(), "{:?}", world.approval());
    assert_eq!(world.openings(), 1);
}

/// A screen that has lost its page gets the text once more, and the computer isn't asked for it.
#[test]
fn a_lost_page_gets_its_text_again() {
    let (mut world, _) = on_a_text(false);
    world.reads_the_text();
    world.screens.approval = None;
    world.screens.text = None;
    if let Some(given) = world.core().next(Some(View::Approval))
        && let Some(answer) = world.screens.take(given)
    {
        world.core().command(answer);
    }
    world.run(SECOND);
    assert!(world.offers_a_yes(), "it was read, and that still counts");
    world.text_there();
    assert_eq!((world.screens.texts_given, world.openings()), (2, 1));
}

#[test]
fn nothing_of_the_text_is_written_down() {
    let (mut world, id) = on_a_text(false);
    world.reads_the_text();
    // The answer to the yes is lost, so its line stays.
    world.manners.insert(0, crate::changing::Manner::Vanishes);
    world.tap_option("allow");
    world.run(SECOND);
    let notes = format!("{:?}", world.notes.lock().expect("nobody panics with it"));
    let words = ["orchard".to_owned(), challenge_of(&id)];
    let is_clean = |bytes: &[u8]| {
        words
            .iter()
            .all(|word| !bytes.windows(word.len()).any(|its| its == word.as_bytes()))
    };
    assert!(is_clean(notes.as_bytes()));
    let mut count = 0;
    for file in std::fs::read_dir(world.folder.path()).expect("the folder is there") {
        let path = file.expect("a file").path();
        if path.is_file() {
            let bytes = std::fs::read(&path).expect("it can be read");
            assert!(is_clean(&bytes), "{}", path.display());
            count += 1;
        }
    }
    assert!(count > 0);
}
