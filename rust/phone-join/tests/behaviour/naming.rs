//! What the phone is called, before the sign-in.

use phone_join::{Action, Event, GivenNames, Page, SignInWith};

use crate::support::{PHONE, Phone};

fn name(phone: &Phone) -> (String, bool) {
    match phone.page() {
        Page::SignIn {
            phone_name,
            name_is_empty,
            ..
        } => (phone_name, name_is_empty),
        other => panic!("it isn't the page for signing in: {other:?}"),
    }
}

fn types(phone: &mut Phone, name: &str) -> Vec<Action> {
    phone.does(Event::Rename(name.to_owned()))
}

#[test]
fn the_name_that_is_typed_is_cleaned_shown_and_kept() {
    let mut phone = Phone::new();
    assert_eq!(name(&phone), (PHONE.to_owned(), false));
    let kept = types(&mut phone, "  Mila | work\u{202E} ");
    assert_eq!(kept, [Action::KeepName("Mila / work".to_owned())]);
    assert_eq!(name(&phone), ("Mila / work".to_owned(), false));
    // The same once more is nothing new.
    assert_eq!(types(&mut phone, "Mila / work"), []);
}

#[test]
fn an_empty_name_changes_nothing_and_says_so() {
    let mut phone = Phone::new();
    for empty in ["", "  ", "\u{202E}\u{7}"] {
        assert_eq!(types(&mut phone, empty), []);
        assert_eq!(name(&phone), (PHONE.to_owned(), true));
    }
    types(&mut phone, "Mila");
    assert_eq!(name(&phone), ("Mila".to_owned(), false));

    // Whoever closes the field doesn't give up the sign-in that is under way.
    phone.begins(SignInWith::Passkey);
    types(&mut phone, "");
    phone.does(Event::Close);
    assert_eq!(name(&phone), ("Mila".to_owned(), false));
    let page = phone.page();
    assert!(
        matches!(
            page,
            Page::SignIn {
                under_way: Some(_),
                ..
            }
        ),
        "{page:?}"
    );
}

#[test]
fn the_name_can_be_changed_only_before_the_sign_in() {
    let mut phone = Phone::new();
    phone.begins(SignInWith::Passkey);
    assert_eq!(types(&mut phone, "Mila").len(), 1);
    phone.has_mail();
    assert_eq!(types(&mut phone, "Another"), []);
    phone.does(Event::Close);
    assert_eq!(name(&phone).0, "Mila");
    assert_eq!(types(&mut Phone::joined(), "Another"), []);
}

#[test]
fn what_android_says_makes_a_name() {
    let given = GivenNames {
        by_person: Some(" ".to_owned()),
        maker: "Nokia".to_owned(),
        model: "Nokia G22".to_owned(),
    };
    assert_eq!(given.name(), "Nokia G22");
}
