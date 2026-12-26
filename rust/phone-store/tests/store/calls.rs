//! Calls that are over, or will be with the app, and whose computers haven't been told so yet.

use phone_store::{KeptCallEnd, sort};
use phone_views::StoreAction;

use crate::support::Folder;

fn end(call: &str, computer: &str, since: i64) -> KeptCallEnd {
    KeptCallEnd {
        call: call.into(),
        computer: computer.into(),
        content: "{}".into(),
        since,
    }
}

#[test]
fn an_end_stays_until_it_is_forgotten_and_the_oldest_comes_first() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let (first, second) = (end("c-1", "studio", 5), end("c-2", "attic", 3));
    sent.keep_call_end(&first).unwrap();
    sent.keep_call_end(&second).unwrap();
    let changed = KeptCallEnd {
        content: "{\"video\":7}".into(),
        ..first
    };
    sent.keep_call_end(&changed).unwrap();
    drop(sent);
    let sent = folder.open().sent;
    assert_eq!(sent.call_ends(), Ok(vec![second, changed.clone()]));
    sent.forget_call_end("c-2").unwrap();
    sent.forget_call_end("nobody").unwrap();
    assert_eq!(sent.call_ends(), Ok(vec![changed]));
}

/// The computer ends the call by itself after a while. Paired once more, it's another computer for the phone.
#[test]
fn the_ends_go_with_their_computer() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let stays = end("c-2", "attic", 3);
    sent.keep_call_end(&end("c-1", "studio", 5)).unwrap();
    sent.keep_call_end(&stays).unwrap();
    let (settings, _) = sort(vec![StoreAction::Forget("studio".into())]);
    sent.write_settings(&settings).unwrap();
    assert_eq!(sent.call_ends(), Ok(vec![stays]));
}
