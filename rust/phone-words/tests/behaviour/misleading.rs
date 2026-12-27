//! The core runs `link-words` once when it reads a link's text, and puts the result on a web target.

use phone_words::{
    Alone, Block, Growing, Misled, Style, Tags, Target, Written, among_words, apply, links,
};

fn web_targets(text: &str) -> Vec<Target> {
    Growing::stored(text, Tags::Ours, &Alone)
        .written()
        .targets()
        .into_iter()
        .cloned()
        .collect()
}

/// Both ways a screen or its link map learns a target must give the same one, `misled` included.
fn targets(text: &str) -> Vec<Target> {
    let from_blocks = web_targets(text);
    let from_links: Vec<Target> = links(text).into_iter().map(|its| its.target).collect();
    assert_eq!(
        from_blocks, from_links,
        "Style::Link vs links() in {text:?}"
    );
    from_blocks
}

fn misled_of(target: &Target) -> &Misled {
    let Target::Web { misled, .. } = target else {
        panic!("a web target, not {target:?}")
    };
    misled.as_ref().expect("words name another site")
}

fn address_of(target: &Target) -> &str {
    let Target::Web { address, .. } = target else {
        panic!("a web target, not {target:?}")
    };
    address
}

#[test]
fn words_naming_another_site_carry_what_to_ask() {
    let found = targets(
        "The harbour has a page: [ferry.harbour.com](https://tickets.elsewhere.example/login?next=%2Fferry).",
    );
    let [target] = found.as_slice() else {
        panic!("one link")
    };
    assert_eq!(
        address_of(target),
        "https://tickets.elsewhere.example/login?next=%2Fferry"
    );
    let misled = misled_of(target);
    assert_eq!(&*misled.says, "ferry.harbour.com");
    assert_eq!(&*misled.leads, "tickets.elsewhere.example");
    assert_eq!(
        &*misled.address,
        "https://tickets.elsewhere.example/login?next=%2Fferry"
    );
}

#[test]
fn words_naming_their_own_site_carry_no_question() {
    let found = targets("[github.com](https://github.com/login)");
    let [target] = found.as_slice() else {
        panic!("one link")
    };
    assert_eq!(address_of(target), "https://github.com/login");
    assert_eq!(target, &Target::of("https://github.com/login"));
}

#[test]
fn bold_and_code_and_parts_together_give_the_words_without_marks() {
    for text in [
        "[**github.com**](https://evil.example/login)",
        "[`github.com`](https://evil.example/login)",
        "[**git**hub.com](https://evil.example/login)",
        "[`git`hub.com](https://evil.example/login)",
    ] {
        let found = targets(text);
        let [target] = found.as_slice() else {
            panic!("one link in {text:?}")
        };
        assert_eq!(address_of(target), "https://evil.example/login", "{text}");
        assert_eq!(&*misled_of(target).says, "github.com", "{text}");
    }
}

#[test]
fn a_picture_as_a_link_counts_with_its_alternative_text() {
    for (text, to) in [
        (
            "[![github.com](https://images.example/badge.png)](https://evil.example/login)",
            "https://evil.example/login",
        ),
        (
            "![github.com](https://evil.example/pic.png)",
            "https://evil.example/pic.png",
        ),
    ] {
        let found = targets(text);
        let [target] = found.as_slice() else {
            panic!("one link in {text:?}")
        };
        assert_eq!(address_of(target), to, "{text}");
        assert_eq!(&*misled_of(target).says, "github.com", "{text}");
    }
}

#[test]
fn a_few_words_of_a_board_and_a_card_and_a_growing_text_all_get_it() {
    let board = among_words("Times: [github.com](https://evil.example) today");
    let [style] = board.styles.as_slice() else {
        panic!("one style: {board:?}")
    };
    let Style::Link { target, .. } = &style.style else {
        panic!("a link: {board:?}")
    };
    assert_eq!(&*misled_of(target).says, "github.com");

    let card = Growing::stored(
        "<LinkCard href=\"https://evil.example/login\" title=\"github.com\" />",
        Tags::Ours,
        &Alone,
    )
    .written()
    .clone();
    assert_eq!(card.blocks.len(), 1);
    let Block::LinkCard {
        address, misled, ..
    } = &card.blocks[0].block
    else {
        panic!("one link card")
    };
    assert_eq!(address, "https://evil.example/login");
    assert_eq!(misled.as_ref().map(|its| &*its.says), Some("github.com"));

    let mut growing = Growing::new(Tags::Ours);
    let mut screen = Written::default();
    let whole = "A longer beginning of this reply so that earlier words settle before the link. See [**github.com**](https://evil.example/login) and read on after it for a while more.";
    for piece in whole.as_bytes().chunks(7) {
        apply(&mut screen, &growing.push(piece, &Alone)).unwrap();
    }
    let stored = growing.is_stored(whole, &Alone);
    apply(&mut screen, &stored).unwrap();
    let grown: Vec<Target> = screen.targets().into_iter().cloned().collect();
    assert_eq!(
        grown,
        targets("[**github.com**](https://evil.example/login)")
    );
}
