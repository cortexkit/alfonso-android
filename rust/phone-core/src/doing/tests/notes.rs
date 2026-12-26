//! The notes on a document, when the storage has trouble.

use phone_notes::{Document, Takes};
use phone_store::Error;

use super::*;
use crate::notes::{OnNotes, OpenNotes};

/// Nobody knows what the storage has of the document. So nothing is written over it, and the page says that no notes can be
/// written now.
#[test]
fn notes_that_cannot_be_read_are_not_written_over() {
    let mut bench = Bench::new();
    bench.stores = false;
    let document = Document::File {
        fonso: "ada".into(),
        path: "/plans/harbor.md".to_owned(),
    };
    bench.does(|doing, now| {
        let page = OpenPage::Notes(OpenNotes::On(document));
        doing.opens(page, now).expect("it can be opened");
    });
    let mut tries = 0;
    while bench.said().contains(&"read the notes".to_owned()) {
        tries += 1;
        bench.storage_says(&Err(Error::Full));
        bench.waits(2 * SECOND);
    }
    assert_eq!(tries, 3);
    let page = bench.doing.takes_notes().expect("it's open");
    assert_eq!(page.about.takes, Takes::Unreadable);
    bench.does(|doing, now| {
        doing.on_page(page.number, PageInput::Notes(OnNotes::Send), now);
        doing.on_page(page.number, PageInput::Notes(OnNotes::SheetClosed), now);
    });
    bench.waits(10 * SECOND);
    assert!(!bench.said().contains(&"keep the notes".to_owned()));
}
