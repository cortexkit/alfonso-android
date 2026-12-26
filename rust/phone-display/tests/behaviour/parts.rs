//! Every part of the catalog, and what a screen gets for it.

use phone_display::*;
use phone_words::{Block, Named, Style, Target, plain};
use serde_json::json;

use crate::iphone::PIN;
use crate::phone::{Phone, chat, makers};
use crate::stranger::{page, page_call, parts, row};
use crate::support::{command, picture, template, view, words};

fn words_in(text: &str, look: Look) -> Piece {
    Piece::Words {
        text: text.into(),
        look,
    }
}

#[test]
fn all_signs_are_known() {
    for (name, sign) in ToolSign::ALL {
        let source = format!(r#"<ToolHeader icon="{name}" title="Something" />"#);
        let made = row(&source, command(json!({})));
        assert_eq!(makers(&made).sign, *sign);
    }
    assert_eq!(ToolSign::ALL.len(), 17);
}

#[test]
fn a_box_below_a_row_has_its_height_from_its_form() {
    let head = r#"<ToolHeader icon="tool" title="Something" />"#;
    let cases = [
        ("<Divider />", Below::Lines { count: 1 }),
        (
            r#"<ToolText text={input.text} maxLines={1} />"#,
            Below::Lines { count: 1 },
        ),
        (
            r#"<ToolText text={input.text} maxLines={3} />"#,
            Below::Lines { count: 2 },
        ),
        (
            r#"<ToolText text={input.long} />"#,
            Below::Lines { count: 3 },
        ),
        (
            r#"<Stat label="Files" value={7} />"#,
            Below::Lines { count: 2 },
        ),
        (r#"<Progress value={40} />"#, Below::Lines { count: 1 }),
        (
            r#"<Card direction="row" appearance="clear">
<Badge text="New" />
<InlineCode code="ls" />
</Card>"#,
            Below::Lines { count: 1 },
        ),
        (
            r#"<Slot width="fill" lines={3} box="code" needs={view.record}>
<Badge text="x" />
</Slot>"#,
            Below::Code { lines: 3 },
        ),
        (
            r#"<Slot width="fill" lines={2}>
<ToolText text={input.long} />
</Slot>"#,
            Below::Lines { count: 2 },
        ),
    ];
    for (below, height) in cases {
        let input = json!({ "text": "one\ntwo", "long": "a long line ".repeat(20) });
        let made = row(&format!("{head}\n\n{below}"), command(input));
        assert_eq!(made.form.below, height, "{below}");
        assert!(makers(&made).below.is_some(), "{below}");
    }
}

#[test]
fn parts_side_by_side_have_their_shares() {
    let source = r#"<Card direction="row" gap="s" align="center">
<Slot width="narrow">
<Badge text="A" tone="success" />
</Slot>
<ToolText text="own" width="natural" />
<ToolText text="rest" />
</Card>"#;
    let Page::Card(card) = page(source, page_call(json!({}))) else {
        panic!("no card");
    };
    let shares: Vec<_> = (card.parts.iter())
        .map(|part| (part.inside, part.width))
        .collect();
    let expected = [
        (None, Width::Whole),
        (Some(0), Width::Digits { count: 8 }),
        (Some(1), Width::Whole),
        (Some(0), Width::Own),
        (Some(0), Width::Share),
    ];
    assert_eq!(shares, expected);
    let Shows::Group(group) = &card.parts[0].shows else {
        panic!("{:?}", card.parts[0]);
    };
    assert_eq!(
        (group.beside, group.gap, group.align),
        (true, Gap::Small, Place::Center)
    );
    assert_eq!(words(&card.parts), "A own rest");
}

#[test]
fn written_words_come_in_pieces() {
    let source = "It's **very** `new`: <Badge text=\"Hot\" tone=\"danger\" /> <Styled tone=\"success\">good</Styled>";
    let shows = parts(source, json!({}));
    let look = Look::default();
    let pieces = vec![
        words_in("It's ", look),
        words_in("very", Look { bold: true, ..look }),
        words_in(" ", look),
        words_in("new", Look { code: true, ..look }),
        words_in(": ", look),
        Piece::Badge {
            text: "Hot".into(),
            tone: Tone::Bad,
        },
        words_in(" ", look),
        words_in(
            "good",
            Look {
                tone: Tone::Good,
                ..look
            },
        ),
    ];
    let heading = None;
    assert_eq!(shows, [Shows::Words(Words { heading, pieces })]);
}

#[test]
fn texts_come_as_they_were_written_with_what_they_are() {
    let input = json!({ "text": "# One\n\n**two**\n", "path": "docs/a.md" });
    let kinds = [
        (
            r#"<CodeBlock codeString={input.text} language="md" />"#,
            SourceKind::Code {
                language: Some("md".into()),
            },
            false,
        ),
        (
            "<FileContent path={input.path} text={input.text} />",
            SourceKind::File {
                path: "docs/a.md".into(),
            },
            false,
        ),
        (
            "<Fold text={input.text} markdown={true} />",
            SourceKind::Markdown,
            true,
        ),
        ("<Fold text={input.text} />", SourceKind::Plain, true),
    ];
    for (part, kind, folds) in kinds {
        let shows = parts(part, input.clone());
        let [Shows::Source(source)] = &shows[..] else {
            panic!("{part}: {shows:?}")
        };
        assert_eq!(
            (&source.kind, source.folds, source.left_out),
            (&kind, folds, 0),
            "{part}"
        );
        assert_eq!(source.text, "# One\n\n**two**");
        if kind == SourceKind::Markdown {
            let written = source.written.as_ref().expect("finished Markdown");
            assert!(matches!(
                written.blocks[0].block,
                Block::Heading { level: 1, .. }
            ));
            assert_eq!(
                plain(written.blocks.iter().map(|one| &one.block)),
                "One\n\ntwo"
            );
        } else {
            assert!(source.written.is_none());
        }
    }
    let shows = parts("<ToolText text={input.text} markdown={true} />", input);
    let [Shows::Text(text)] = &shows[..] else {
        panic!("{shows:?}");
    };
    assert_eq!(
        (&text.source.kind, text.most_lines),
        (&SourceKind::Inline, None)
    );
    assert!(
        text.source.written.is_none(),
        "a heading and another block are not inline"
    );

    let shows = parts(
        "<ToolText text={input.text} markdown={true} />",
        json!({"text": "**Wet** `now`"}),
    );
    let [Shows::Text(text)] = &shows[..] else {
        panic!("{shows:?}")
    };
    let written = text
        .source
        .written
        .as_ref()
        .expect("inline marks in a single paragraph");
    let [one] = &written.blocks[..] else {
        panic!("{written:?}")
    };
    let Block::Paragraph(words) = &one.block else {
        panic!("{one:?}")
    };
    assert_eq!(words.text, "Wet now");
    assert_eq!(
        words
            .styles
            .iter()
            .map(|span| &span.style)
            .collect::<Vec<_>>(),
        [&Style::Strong, &Style::Code]
    );
}

#[test]
fn tool_markdown_keeps_all_the_code_within_the_page_limit() {
    let text = format!("```\n{}```", "one line\n".repeat(2_001));
    let shows = parts(
        "<Fold text={input.text} markdown={true} />",
        json!({"text": text}),
    );
    let [Shows::Source(source)] = &shows[..] else {
        panic!("{shows:?}")
    };
    assert!(source.folds);
    assert_eq!(source.left_out, 3);
    assert_eq!(source.text.lines().count(), 2_000);
    let written = source.written.as_ref().unwrap();
    assert_eq!(written.of, None);
    let [one] = &written.blocks[..] else {
        panic!("{written:?}")
    };
    let Block::Code { text, of, .. } = &one.block else {
        panic!("{one:?}")
    };
    assert_eq!(*of, None);
    assert_eq!(text.text.lines().count(), 1_999);
    assert_eq!(text.text, source.text.strip_prefix("```\n").unwrap());
}

#[test]
fn tool_markdown_has_the_chat_context_but_only_question_tags() {
    let text = "@Wren @unknown [weather](/work/weather.md:9) [unsafe](file:///private.txt) <Badge text=\"Rain\" />";
    let mut call = page_call(json!({"text": text}));
    call.words = Some(WordContext {
        names: [("wren".into(), Some("agent_1".into()))]
            .into_iter()
            .collect::<std::collections::HashMap<_, _>>()
            .into(),
        ..WordContext::default()
    });
    let Page::Card(card) = page("<Fold text={input.text} markdown={true} />", call) else {
        panic!("no card")
    };
    let Shows::Source(source) = &card.parts[0].shows else {
        panic!("no source")
    };
    assert_eq!(source.text, text);
    let written = source.written.as_ref().unwrap();
    let Block::Paragraph(words) = &written.blocks[0].block else {
        panic!("{written:?}")
    };
    assert_eq!(
        words.text,
        "@Wren @unknown weather unsafe <Badge text=\"Rain\" />"
    );
    let styles: Vec<_> = words.styles.iter().map(|span| &span.style).collect();
    assert_eq!(
        styles,
        [
            &Style::Mention(Named::Fonso("agent_1".into())),
            &Style::Link {
                target: Target::File {
                    path: "/work/weather.md".into(),
                    line: Some(9)
                },
                bare: false
            },
        ]
    );
    assert_eq!(fonsos_in(&card.parts), ["agent_1".into()].into());
}

#[test]
fn tool_markdown_reuses_unchanged_words_but_not_an_old_name() {
    let template = template(
        "tool_page",
        "<Fold text={input.text} markdown={true} />\n\n<TextContent text={view.output} />",
    );
    let views = [(PIN.to_owned(), view(1, None, Some(&template.0)))].into();
    let mut phone = Phone::with(views, [template].into());
    phone.opens(&[PIN]);
    phone.comes_to_rest();
    let mut call = page_call(json!({"text": "**See** @Wren"}));
    let mut send = |call: &PageCall| {
        phone.event(Event::Page(chat(), Some(call.clone().into())));
        phone.comes_to_rest();
        let Some(Page::Card(card)) = &phone.screen().page else {
            panic!("no card")
        };
        let Shows::Source(source) = &card.parts[0].shows else {
            panic!("no source")
        };
        source.written.clone().unwrap()
    };
    call.output = Some("first".into());
    let first = send(&call);
    call.output = Some("second".into());
    let second = send(&call);
    assert!(std::sync::Arc::ptr_eq(&first, &second));
    call.words = Some(WordContext {
        names: std::sync::Arc::new([("wren".into(), Some("agent_1".into()))].into()),
        ..WordContext::default()
    });
    let third = send(&call);
    let Block::Paragraph(words) = &third.blocks[0].block else {
        panic!("{third:?}")
    };
    assert!(
        words
            .styles
            .iter()
            .any(|span| span.style == Style::Mention(Named::Fonso("agent_1".into())))
    );
}

#[test]
fn tables_and_lists() {
    let rows = json!([{ "name": "a", "size": 2048 }, { "name": "b" }]);
    let source = r#"<Table data={input.rows} columns={[{key: "name", label: "Name"}, {key: "size", label: "Size"}]} />"#;
    let shows = parts(source, json!({ "rows": rows }));
    let [Shows::Table(table)] = &shows[..] else {
        panic!("{shows:?}");
    };
    let columns: Vec<_> = (table.columns.iter())
        .map(|column| (&*column.label, column.numbers))
        .collect();
    assert_eq!(columns, [("Name", false), ("Size", true)]);
    let cell = |text| vec![words_in(text, Look::default())];
    assert_eq!(
        table.rows,
        [[cell("a"), cell("2,048")], [cell("b"), vec![]]]
    );

    let shows = parts("| A | B |\n|---|---|\n| 1 | 2 |\n", json!({}));
    let [Shows::Table(table)] = &shows[..] else {
        panic!("{shows:?}");
    };
    assert_eq!(
        (table.columns.len(), &table.rows),
        (2, &vec![vec![cell("1"), cell("2")]])
    );

    let source = r#"<List>
<ListItem title="One" subtitle="first" trailing="1" tone="warning" />
</List>"#;
    let shows = parts(source, json!({}));
    let [Shows::Items { items, .. }] = &shows[..] else {
        panic!("{shows:?}");
    };
    let item = Item {
        title: "One".into(),
        detail: "first".into(),
        end: "1".into(),
        tone: Some(Tone::Careful),
    };
    assert_eq!(items, &[item]);
}

#[test]
fn facts_and_states() {
    let source = r#"<Facts>
<Fact label="Title" value={input.title} />
<Fact label="Size" value={2048} unit="bytes" detail="id-7" />
<Fact label="Open" value={true} />
<Fact label="Gone" value={input.nothing} />
</Facts>

<State kind="accepted" text="Over there" delivery={true} />"#;
    let mut call = page_call(json!({ "title": "The page" }));
    call.title = Some("The page".into());
    let Page::Card(card) = page(source, call) else {
        panic!("no card");
    };
    let fact = |label: &str, text: &str, detail: &str| Fact {
        label: label.into(),
        text: text.into(),
        detail: detail.into(),
    };
    // A fact that is the title once more, and one that isn't there, are left out.
    let facts = vec![fact("Size", "2 KiB", "id-7"), fact("Open", "Yes", "")];
    assert_eq!(card.parts[0].shows, Shows::Facts { facts });
    let state = State {
        kind: StateKind::Accepted,
        text: "Over there".into(),
        delivery: true,
    };
    assert_eq!(card.parts[1].shows, Shows::State(state));
}

#[test]
fn lines_and_what_is_marked_in_them() {
    let input = json!({
        "groups": [{
            "title": "a.rs", "open": "https://example.com",
            "lines": [
                { "n": 3, "text": "é word", "spans": [{ "start": 3, "end": 7 }, { "start": 1, "end": 2 }] },
                { "text": "far", "how": "meaning", "spans": [{ "start": 0, "end": 3 }] },
            ],
        }],
        "hunks": [{
            "oldStart": 4, "newStart": 9,
            "lines": [
                { "kind": "context", "text": "same" },
                { "kind": "delete", "text": "é old", "marks": [{ "start": 2, "end": 5 }] },
                { "kind": "add", "text": "new" },
                { "kind": "surprise", "text": "?" },
            ],
        }],
    });
    let shows = parts("<Matches groups={input.groups} total={9} />", input.clone());
    let [Shows::Matches(matches)] = &shows[..] else {
        panic!("{shows:?}");
    };
    let group = &matches.groups[0];
    assert_eq!((matches.total, &group.opens), (Some(9), &None));
    assert_eq!(
        (group.lines[0].number, &group.lines[0].marks),
        (Some(3), &vec![(2, 6)])
    );
    assert!(group.lines[1].marks.is_empty());

    let shows = parts("<Diff hunks={input.hunks} />", input);
    let [Shows::Changes(changes)] = &shows[..] else {
        panic!("{shows:?}");
    };
    let file = &changes.files[0];
    let lines: Vec<_> = (file.places[0].lines.iter())
        .map(|line| (line.kind, line.old, line.new))
        .collect();
    let expected = [
        (LineKind::Same, Some(4), Some(9)),
        (LineKind::Gone, Some(5), None),
        (LineKind::New, None, Some(10)),
        (LineKind::Plain, None, None),
    ];
    assert_eq!(lines, expected);
    assert_eq!(file.places[0].lines[1].marks, [(2, 5)]);
    assert_eq!((file.added, file.removed), (1, 1));

    let source = r#"<FileLines path="a.rs" start={10} text={"one\ntwo\n"} total={40} />

<SparseLines lines={[{n: 3, text: "a"}, {n: 9, text: "b"}]} />"#;
    let shows = parts(source, json!({}));
    let numbers: Vec<Vec<_>> = (shows.iter())
        .map(|shows| match shows {
            Shows::Lines(lines) => lines.lines.iter().map(|line| line.number).collect(),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(numbers, [[Some(10), Some(11)], [Some(3), Some(9)]]);
}

#[test]
fn a_page_can_say_who_wrote_to_whom_and_show_a_picture() {
    let source = r#"<Parties from="agent_1" to={["agent_2"]} note="Delivered" />

<Picture media={First(view.media).id} />

<Output streams={[{name: "out", start: "a", end: "z", omittedLines: 24}]} exitCode={1} />

<Rows rows={[{label: "Tests", state: {kind: "failed", text: "Red"}, open: "wi_1"}, {label: "Later", state: {kind: "from tomorrow", text: "Soon"}}]} />

<Callout tone="warning" title="Careful" description="It's hot" />"#;
    let mut call = page_call(json!({}));
    call.media = vec![picture("p1")];
    let Page::Card(card) = page(source, call) else {
        panic!("no card");
    };
    let shows: Vec<&Shows> = card.parts.iter().map(|part| &part.shows).collect();
    let [
        Shows::Parties { from, to, .. },
        Shows::Picture { name: id },
        Shows::Output(output),
        Shows::Rows { rows, .. },
        Shows::Callout { tone, title, text },
    ] = &shows[..]
    else {
        panic!("{shows:?}");
    };
    assert_eq!(
        (&**from, &to[..], &**id),
        ("agent_1", &["agent_2".to_owned()][..], "p1")
    );
    assert_eq!(
        (output.exit, output.streams[0].missing_lines),
        (Some(1), Some(24))
    );
    assert_eq!(rows[0].opens, Some(Opens::Work("wi_1".into())));
    assert_eq!(rows[0].state.as_ref().unwrap().kind, StateKind::Failed);
    // The catalog says so: only the words of a state whose kind isn't known.
    assert_eq!(rows[1].state.as_ref().unwrap().kind, StateKind::Info);
    assert_eq!(
        (*tone, &**title, &**text),
        (Tone::Careful, "Careful", "It's hot")
    );
}
