//! A hire on its way.

use phone_store::{Error, KeptHire, sort};
use phone_views::StoreAction;

use crate::support::*;

fn kept(folder: &Folder) -> Vec<(String, String, Option<Vec<u8>>)> {
    let sent = folder.open().sent;
    unlock(&sent);
    let its = |it: KeptHire| {
        let content = it.content.map(|content| content.to_vec());
        (it.key, it.computer.to_string(), content)
    };
    sent.hires().unwrap().into_iter().map(its).collect()
}

fn line(key: &str, computer: &str, content: &[u8]) -> (String, String, Option<Vec<u8>>) {
    (key.into(), computer.into(), Some(content.to_vec()))
}

/// One that is hired with other words takes the place of the last one in the same moment, or a start in between would send both.
#[test]
fn a_hire_is_found_again_byte_for_byte_and_one_can_take_the_place_of_another() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let studio = "studio".into();
    let locked = sent.keep_hire("a", &studio, b"first", None);
    assert_eq!(locked, Err(Error::Locked));
    unlock(&sent);
    let bytes: Vec<u8> = (0..=255).rev().collect();
    sent.keep_hire("a", &studio, b"first", None).unwrap();
    sent.keep_hire("b", &studio, &bytes, None).unwrap();
    sent.keep_hire("a", &studio, b"with its Fonso", None)
        .unwrap();
    sent.keep_hire("c", &"attic".into(), b"other words", Some("a"))
        .unwrap();
    drop(sent);
    let expected = [
        line("b", "studio", &bytes),
        line("c", "attic", b"other words"),
    ];
    assert_eq!(kept(&folder), expected);

    let sent = folder.open().sent;
    // Without the key, too.
    sent.delete_hire("b").unwrap();
    sent.delete_hire("b").unwrap();
    drop(sent);
    assert_eq!(kept(&folder), expected[1..]);
}

#[test]
fn nobody_reads_the_words_of_a_hire_in_the_file_or_in_a_record() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    unlock(&sent);
    let words = b"knows everything about the garden";
    sent.keep_hire("a", &"studio".into(), words, None).unwrap();
    let printed = format!("{:?}", sent.hires());
    assert!(!printed.contains("garden"), "{printed}");
    sent.shorten().unwrap();
    drop(sent);
    let file = std::fs::read(folder.file("sent.db")).unwrap();
    assert!(!file.windows(words.len()).any(|its| its == words));

    // A line that somebody has put under another key doesn't open.
    let connection = folder.sqlite("sent.db");
    let query = "UPDATE hires SET key = 'b'";
    assert_eq!(connection.execute(query, []).unwrap(), 1);
    drop(connection);
    assert_eq!(kept(&folder), [("b".into(), "studio".into(), None)]);
}

#[test]
fn the_hires_of_a_computer_go_with_it() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    unlock(&sent);
    for computer in ["studio", "attic"] {
        sent.keep_hire(computer, &computer.into(), b"words", None)
            .unwrap();
    }
    let forget = sort(vec![StoreAction::Forget("studio".into())]).0;
    sent.write_settings(&forget).unwrap();
    drop(sent);
    assert_eq!(kept(&folder), [line("attic", "attic", b"words")]);
}
