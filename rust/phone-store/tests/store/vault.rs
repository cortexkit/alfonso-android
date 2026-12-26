//! A yes on its way to a vault.

use std::fs;

use phone_store::{Error, OwedThing, VaultCard, sort};
use phone_views::StoreAction;

use crate::support::*;

fn card(id: &str, round: u64) -> VaultCard {
    VaultCard {
        computer: "studio".into(),
        id: id.into(),
        round,
    }
}

/// The cards that are kept, with what is kept of each. Nothing for one that can't be opened.
fn kept(folder: &Folder) -> Vec<(VaultCard, Option<Vec<u8>>)> {
    let sent = folder.open().sent;
    unlock(&sent);
    let kept = sent.vault_answers().unwrap().into_iter();
    kept.map(|it| (it.card, it.content.map(|content| content.to_vec())))
        .collect()
}

#[test]
fn a_yes_is_found_again_after_a_start_byte_for_byte_until_it_is_deleted() {
    let folder = Folder::new();
    // Each byte there is, and in an order that nobody would give it anew.
    let bytes: Vec<u8> = (0..=255).rev().collect();
    let sent = folder.open().sent;
    unlock(&sent);
    let (first, second) = (card("card 1", 0), card("card 1", u64::MAX));
    let home = "home".into();
    assert_eq!(sent.keep_vault_answer(&first, &home, &bytes), Ok(true));
    assert_eq!(sent.keep_vault_answer(&second, &home, b"later"), Ok(true));
    drop(sent);
    let expected = [
        (first.clone(), Some(bytes)),
        (second.clone(), Some(b"later".to_vec())),
    ];
    assert_eq!(kept(&folder), expected);

    let sent = folder.open().sent;
    // Without the key, too.
    sent.delete_vault_answer(&first).unwrap();
    sent.delete_vault_answer(&first).unwrap();
    drop(sent);
    assert_eq!(kept(&folder), expected[1..]);
}

#[test]
fn what_was_signed_once_is_never_replaced() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    unlock(&sent);
    let (card, home) = (card("card-1", 0), "home".into());
    assert_eq!(sent.keep_vault_answer(&card, &home, b"first"), Ok(true));
    assert_eq!(sent.keep_vault_answer(&card, &home, b"second"), Ok(false));
    drop(sent);
    assert_eq!(kept(&folder), [(card, Some(b"first".to_vec()))]);
}

#[test]
fn it_is_sealed_and_waits_for_the_key() {
    const ENVELOPE: &[u8] = b"an envelope with a signature";
    let folder = Folder::new();
    let sent = folder.open().sent;
    let (card, home) = (card("card-1", 0), "home".into());
    let locked = sent.keep_vault_answer(&card, &home, ENVELOPE);
    assert_eq!(locked, Err(Error::Locked));
    assert_eq!(sent.vault_answers(), Err(Error::Locked));
    unlock(&sent);
    sent.keep_vault_answer(&card, &home, ENVELOPE).unwrap();
    let printed = format!("{:?}", sent.vault_answers());
    assert!(!printed.contains(&format!("{ENVELOPE:?}")), "{printed}");
    for _ in 0..2 {
        for name in folder.names("") {
            let bytes = fs::read(folder.file(&name)).unwrap();
            let found = bytes.windows(ENVELOPE.len()).any(|part| part == ENVELOPE);
            assert!(!found, "it's in {name}");
        }
        sent.shorten().unwrap();
    }
}

/// The others are still found, and of this one it's still known that it was there.
#[test]
fn a_line_whose_seal_is_broken_does_not_hide_the_others() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    unlock(&sent);
    let home = "home".into();
    let cards = [card("1", 0), card("2", 0), card("3", 0)];
    for card in &cards {
        sent.keep_vault_answer(card, &home, card.id.as_bytes())
            .unwrap();
    }
    drop(sent);
    // A line that was moved to another card isn't opened there.
    let sql =
        "UPDATE vault_answers SET content = (SELECT content FROM vault_answers WHERE card = '1')
               WHERE card = '2'";
    folder.sqlite("sent.db").execute(sql, []).unwrap();
    let [first, second, third] = cards;
    let expected = [
        (first, Some(b"1".to_vec())),
        (second, None),
        (third, Some(b"3".to_vec())),
    ];
    assert_eq!(kept(&folder), expected);
}

#[test]
fn a_computer_that_is_not_paired_any_more_takes_its_lines_along() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    unlock(&sent);
    let on = |computer: &str, id| VaultCard {
        computer: computer.into(),
        ..card(id, 0)
    };
    for (card, vault) in [
        (on("studio", "its card, its vault"), "studio"),
        (on("studio", "its card"), "home"),
        (on("home", "its vault"), "studio"),
        (on("home", "neither"), "home"),
    ] {
        sent.keep_vault_answer(&card, &vault.into(), b"yes")
            .unwrap();
    }
    let (settings, _) = sort(vec![StoreAction::Forget("studio".into())]);
    sent.write_settings(&settings).unwrap();
    drop(sent);
    assert_eq!(
        kept(&folder),
        [(on("home", "neither"), Some(b"yes".to_vec()))]
    );
}

/// The card's own answer waits for the next write when the vault has granted. The deletion is that write, so the app can't end
/// with neither of the two on the storage.
#[test]
fn what_is_owed_now_is_written_with_the_deletion() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    unlock(&sent);
    let card = card("card-1", 0);
    sent.keep_vault_answer(&card, &"home".into(), b"yes")
        .unwrap();
    let owed = OwedThing {
        computer: "studio".into(),
        key: "card:0:card-1".into(),
        content: "allowed".into(),
        since: 1_000,
    };
    sent.owe(owed.clone());
    sent.delete_vault_answer(&card).unwrap();
    drop(sent);
    assert_eq!(folder.open().sent.owed(), Ok(vec![owed]));
    assert_eq!(kept(&folder), []);
}

#[test]
fn signed_records_are_kept_byte_for_byte_until_they_are_deleted() {
    let folder = Folder::new();
    let bytes: Vec<u8> = (0..=255).rev().collect();
    let sent = folder.open().sent;
    let (studio, home) = ("studio".into(), "home".into());
    let locked = sent.keep_signed_records(&studio, "a b", &bytes);
    assert_eq!(locked, Err(Error::Locked));
    assert_eq!(sent.signed_records(), Err(Error::Locked));
    unlock(&sent);
    sent.keep_signed_records(&studio, "a b", b"first").unwrap();
    sent.keep_signed_records(&home, "a b", b"another").unwrap();
    sent.keep_signed_records(&studio, "a b", &bytes).unwrap();
    let kept = |sent: &phone_store::Sent| -> Vec<(String, Option<Vec<u8>>)> {
        let lines = sent.signed_records().unwrap().into_iter();
        let content = |line: phone_store::SignedRecords| line.content.map(|it| it.to_vec());
        let mut kept: Vec<_> = lines
            .map(|line| (line.computer.to_string(), content(line)))
            .collect();
        kept.sort();
        kept
    };
    let of_home = ("home".to_owned(), Some(b"another".to_vec()));
    let of_studio = ("studio".to_owned(), Some(bytes.clone()));
    assert_eq!(kept(&sent), [of_home.clone(), of_studio.clone()]);
    drop(sent);

    // The seal belongs to its line.
    let query = "UPDATE signed_records SET content = (SELECT content FROM signed_records WHERE computer = 'home')
                 WHERE computer = 'studio'";
    folder.sqlite("sent.db").execute(query, []).unwrap();
    let sent = folder.open().sent;
    unlock(&sent);
    assert_eq!(kept(&sent), [of_home, ("studio".to_owned(), None)]);
    sent.delete_signed_records(&studio, "a b").unwrap();
    let (settings, _) = sort(vec![StoreAction::Forget(home)]);
    sent.write_settings(&settings).unwrap();
    assert_eq!(kept(&sent), []);
}
