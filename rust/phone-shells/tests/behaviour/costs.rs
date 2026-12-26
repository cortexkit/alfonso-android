//! What a loud command costs. Work is counted and never time.

use phone_shells::Number;

use crate::support::*;

#[test]
fn ten_commands_that_print_200_lines_each_send_no_row_to_the_list() {
    let tasks: Vec<String> = (0..10).map(|nth| format!("t{nth}")).collect();
    let rows: Vec<Value> = tasks.iter().map(|task| runs(task)).collect();
    let mut phone = Phone::with(&rows);
    let list = phone.list.clone();
    let (mut notices, mut lists, mut rows_sent) = (0, 0, 0);
    let mut count = |news: &phone_shells::News| {
        lists += usize::from(news.list.is_some());
        rows_sent += news.list.as_ref().map_or(0, |list| list.rows.len());
    };
    for line in 1..=200_i64 {
        for task in &tasks {
            // Two minutes in all, so each of them would have become quiet meanwhile.
            count(&phone.pages_wait(60));
            let printed = json!({"revision": line + 1, "last_output_at_ms": phone.now.real,
                "output_bytes": {"stdout": line * 80, "stderr": 0}});
            count(&phone.notice(Number(1), &upsert(&with(runs(task), printed))));
            notices += 1;
        }
    }
    println!("{notices} notices of 10 commands: {lists} lists and {rows_sent} rows went out");
    assert_eq!((notices, lists, rows_sent), (2_000, 0, 0));
    assert_eq!(phone.list, list);
    // Then all of them are quiet, one after the other.
    let news = phone.wait(61 * SECOND);
    assert_eq!(news.len(), 10);
}
