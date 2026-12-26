//! Plain words of the same thing.

use phone_words::{
    Alone, Aloud, Block, Growing, Place, Tags, Tone, Undrawn, aloud, marked, one_line, plain,
};

struct English;

impl Aloud for English {
    fn tone(&self, tone: Tone) -> &str {
        match tone {
            Tone::Success => "success",
            Tone::Warning => "warning",
            _ => "note",
        }
    }
    fn task(&self, is_done: bool) -> &str {
        if is_done { "done" } else { "not done" }
    }
    fn not_drawn(&self, _what: Undrawn) -> &str {
        "This version can't draw it."
    }
}

const REPLY: &str = "The tests <Badge tone=\"success\">passed</Badge> for *all*.\n\n- one **bold**\n  - deep\n- [x] two\n\n\
     | Name | Time |\n|---|---|\n| Mail | 2 min |\n\n<Callout tone=\"warning\" title=\"Look\">\nWords.\n</Callout>\n\n\
     <LinkCard href=\"https://x.y/z\" title=\"A page\" />\n\n```\na\n  b\n```\n";

fn written() -> Growing {
    Growing::stored(REPLY, Tags::Ours, &Alone)
}

#[test]
fn a_whole_text_for_the_clipboard() {
    let reply = written();
    assert_eq!(
        plain(reply.written().blocks.iter().map(|its| &its.block)),
        "The tests passed for all.\n\n• one bold\n  • deep\n☑ two\n\nName\tTime\nMail\t2 min\n\nLook\nWords.\n\n\
         A page\nhttps://x.y/z\n\na\n  b"
    );
}

#[test]
fn what_a_person_marks_across_blocks() {
    let reply = written();
    let place = |block, text, letter| Place {
        block,
        text,
        letter,
    };
    // From the badge to the middle of the second item.
    assert_eq!(
        marked(reply.written(), place(0, 0, 10), place(1, 1, 2)),
        "passed for all.\n\n• one bold\n  • de"
    );
    assert_eq!(
        marked(reply.written(), place(1, 0, 8), place(1, 0, 4)),
        "bold"
    );
    assert_eq!(
        marked(reply.written(), place(2, 1, 0), place(2, 3, 9)),
        "Time\nMail\t2 min"
    );
    assert_eq!(marked(reply.written(), place(0, 0, 3), place(0, 0, 3)), "");
}

#[test]
fn what_a_screen_reader_says() {
    let reply = written();
    let said = |nth: usize| aloud(&reply.written().blocks[nth].block, &English);
    assert_eq!(said(0), ["The tests passed, success for all."]);
    assert_eq!(said(1), ["one bold", "deep", "done two"]);
    assert_eq!(said(2), ["Name: Mail, Time: 2 min"]);
    assert_eq!(said(3), ["Look, warning", "Words."]);
    assert_eq!(said(4), ["A page", "x.y"]);
    let chart = "<Chart kind=\"bar\" data={Parse($$tc(7), \"csv\")} x=\"a\" y=\"b\" />";
    let chart = Growing::stored(chart, Tags::Ours, &Alone);
    let block: &Block = &chart.written().blocks[0].block;
    assert_eq!(aloud(block, &English), ["This version can't draw it."]);
}

#[test]
fn a_line_with_marks() {
    let source = "The **harbour** opens\n\n- at `six` &amp; <Badge>ten</Badge>\n- never";
    let at = |words: &str| {
        let start = source.find(words).unwrap();
        start..start + words.len()
    };
    let marks = [at("harbour"), at("rbour** op"), at("&amp;"), 0..0, 3..9_999];
    let line = one_line(source, Tags::Ours, &marks[..4]);
    assert_eq!(line.text, "The harbour opens at six & ten never");
    let marked: Vec<&str> = line
        .marks
        .iter()
        .map(|its| &line.text[its.clone()])
        .collect();
    assert_eq!(marked[0], "harbour op");
    assert!(one_line(source, Tags::Ours, &marks[4..]).marks.is_empty());
}
