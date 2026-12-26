//! What a list and a look cost. A count says the same on every computer; a time doesn't.

use crate::support::*;

const MANY: usize = 500;

fn many() -> Vec<Value> {
    let versions = [version("i", 1, 0)];
    let row = |index: usize| synced(api_key(&format!("key-{index}")), &versions);
    (0..MANY).map(row).collect()
}

#[test]
fn a_list_without_news_joins_nothing_again() {
    let rows = many();
    let mut all = with_lists(&[&rows, &rows]);
    let before = all.work();
    let _ = hears(&mut all, 0, &list(&rows));
    let _ = hears(&mut all, 1, &list(&rows));
    assert_eq!(all.work(), before);
    let mut other = rows;
    other[7] = in_state(other[7].clone(), "key_refused");
    let _ = hears(&mut all, 1, &list(&other));
    // Each row once, however many computers there are.
    assert_eq!(all.work().joined - before.joined, 2 * MANY as u64);
}

#[test]
fn a_letter_looks_at_each_row_once_and_makes_only_what_it_finds() {
    let rows = many();
    let all = with_lists(&[&rows, &rows]);
    let before = all.work();
    let found = all.search("key-499", NOW).groups;
    assert_eq!(found[0].rows.len(), 1);
    let after = all.work();
    assert_eq!(after.joined, before.joined);
    assert_eq!(
        (after.searched - before.searched, after.made - before.made),
        (MANY as u64, 1)
    );
}

#[test]
fn the_page_of_one_sign_in_makes_no_other() {
    let all = one_with(&many());
    let before = all.work();
    let _ = details(&all, &place(0, "key-7"));
    let after = all.work();
    assert_eq!((after.joined, after.made - before.made), (before.joined, 1));
}
