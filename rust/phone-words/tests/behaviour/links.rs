//! Mentions, issues and ids among the words.

use std::cell::RefCell;

use phone_words::{Around, Growing, Named, Style, Tags, Target, apply};

use crate::recorded::fixture;
use crate::screen::{Fonsos, drawn, renumbered};

#[test]
fn who_is_a_fonso_and_what_is_an_issue() {
    let ours = |source: &str| drawn(Growing::stored(source, Tags::Ours, &Fonsos).written());
    assert_eq!(
        ours("Ask @Juniper, @CARLOS or **@bo**, not `@bo` or ada@bo. PR #12 and cortexkit/aft#3."),
        "P Ask [@fonso-1:@Juniper], @CARLOS or [b:[@fonso-2:@bo]], not [c:@bo] or ada@bo. \
         [a=https://github.com/cortexkit/occipital/issues/12:PR #12] and \
         [a=https://github.com/cortexkit/aft/issues/3:cortexkit/aft#3]."
    );
    assert_eq!(
        ours("| who | what |\n|---|---|\n| @bo | `ask_1234abcd4e7a3b05` |"),
        "TABLE{who|what // [@fonso-2:@bo]|[c:[a=Question(\"ask_1234abcd4e7a3b05\"):ask_1234abcd4e7a3b05]]}"
    );
    // Nobody is named inside of a badge, and a link stays what its author made of it.
    assert_eq!(
        ours("<Badge>@bo</Badge> [PR 3 of @bo](https://x.y)"),
        "P [badge Neutral @bo:#] [a=https://x.y:PR 3 of @bo]"
    );
}

/// Whoever the library finds is asked for, and everything that it finds as an issue is a link: each of its own cases, by its rules.
#[test]
fn every_rule_of_the_library() {
    struct Asked<'a> {
        repository: Option<(&'a str, &'a str, &'a str)>,
        names: RefCell<Vec<String>>,
    }
    impl Around for Asked<'_> {
        fn who(&self, name: &str) -> Option<Named> {
            self.names.borrow_mut().push(name.to_owned());
            Some(Named::Fonso(name.to_owned()))
        }
        fn repository(&self) -> Option<(&str, &str, &str)> {
            self.repository
        }
        fn links_ids(&self) -> bool {
            true
        }
    }
    let cases: serde_json::Value =
        serde_json::from_str(&fixture("text-references-v4.3/cases.json")).unwrap();
    let mut compared = 0;
    for case in cases.as_array().unwrap() {
        let source = case["text"].as_str().unwrap();
        let its = &case["project"]["repository"];
        let member = |name: &str| its[name].as_str();
        let around = Asked {
            repository: member("host")
                .zip(member("owner"))
                .zip(member("name"))
                .map(|((host, owner), name)| (host, owner, name)),
            names: RefCell::default(),
        };
        let written = Growing::stored(source, Tags::None, &around);
        let mut found = Vec::new();
        for its in &written.written().blocks {
            for text in its.block.texts() {
                for styled in &text.styles {
                    match &styled.style {
                        Style::Mention(Named::Fonso(name)) => found.push(name.clone()),
                        Style::Link {
                            target: Target::Web { address: to, .. },
                            bare: false,
                        } if to.contains("/issues/") => found.push(to.to_string()),
                        Style::Link {
                            target: Target::Artifact { id, .. } | Target::Question(id),
                            ..
                        } => found.push(id.to_string()),
                        _ => {}
                    }
                }
            }
        }
        let expected = case["references"].as_array().unwrap().iter();
        let expected: Vec<&str> = expected
            .filter(|its| its["kind"] != "work_item")
            .map(|its| its["target"].as_str().unwrap())
            .collect();
        // The rules of the library go by the source, and what Markdown makes of the same source can hide a word or link it.
        let is_read_alike = !source.contains(['<', '[', '{', '$']);
        if is_read_alike {
            compared += 1;
            assert_eq!(found, expected, "{}: {source:?}", case["name"]);
        }
    }
    assert!(compared > 20, "only {compared} cases");
}

/// Somebody who becomes known changes only what names them.
#[test]
fn a_name_that_becomes_known() {
    let source = "One @Juniper here.\n\nNobody here.\n\n- a\n- @Juniper too";
    for is_stored in [false, true] {
        let mut text = Growing::new(Tags::Ours);
        text.push(source.as_bytes(), &phone_words::Alone);
        text.push(b".", &phone_words::Alone);
        let whole = format!("{source}.");
        if is_stored {
            text.is_stored(&whole, &phone_words::Alone);
        }
        let mut screen = text.written().clone();
        let changes = text.again(&whole, &Fonsos);
        assert_eq!(changes.len(), 2, "{changes:?}");
        assert_eq!(
            changes
                .iter()
                .map(phone_words::Change::letters)
                .sum::<usize>(),
            0
        );
        apply(&mut screen, &changes).unwrap();
        let known = Growing::stored(&whole, Tags::Ours, &Fonsos);
        assert_eq!(renumbered(&screen), renumbered(known.written()));
        assert!(text.again(&whole, &Fonsos).is_empty());
    }
}
