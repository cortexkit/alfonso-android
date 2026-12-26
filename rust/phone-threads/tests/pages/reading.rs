use super::*;

fn row(id: &str, at: i64) -> Value {
    json!({"id": id, "fromAgentId": "agent_a", "toAgentId": "agent_b", "body": "**A** note", "sentAt": at, "urgency": "high"})
}

#[test]
fn alternate_is_tried_once_only_for_a_successful_empty_answer() {
    let empty = json!({"messages": []});
    let (mut thread, ticket, _) = opening("agent_b", Some("pm_01"), Some(Route::Ready(2)));
    let (ticket, session, query) = asks(answers(&mut thread, ticket, &empty));
    assert_eq!(
        (session, query.position),
        (2, Position::Around("pm_01".into()))
    );
    assert!(answers(&mut thread, ticket, &empty).is_empty());
    assert!(thread.uses_alternate());
    assert_eq!(thread.page().phase, Phase::Read);

    let (mut thread, ticket, _) = opening("agent_b", None, Some(Route::Offline));
    assert!(answers(&mut thread, ticket, &empty).is_empty());
    assert_eq!(thread.page().phase, Phase::Failed);
    let (ticket, session, _) = asks(hear(
        &mut thread,
        Event::Routes(Routes {
            primary: Route::Ready(1),
            alternate: Some(Route::Ready(3)),
        }),
    ));
    assert_eq!(session, 3);
    answers(&mut thread, ticket, &json!({"messages": [row("pm_01", 1)]}));
    assert_eq!(ids(&thread.page()), ["pm_01"]);

    let (mut thread, ticket, _) = opening("agent_b", None, Some(Route::Ready(2)));
    let actions = hear(
        &mut thread,
        Event::Answered(ticket, End::Refused("operator_carrier_required".into())),
    );
    assert!(actions.is_empty());
    assert!(!thread.uses_alternate());
    assert_eq!(thread.page().phase, Phase::Refused);
}

#[test]
fn repeated_cursors_are_ends_and_messages_of_another_pair_do_not_show() {
    let (mut thread, ticket, _) = opening("agent_b", Some("pm_02"), None);
    let mut unrelated = row("pm_41", 41);
    unrelated["toAgentId"] = json!("agent_c");
    answers(
        &mut thread,
        ticket,
        &json!({"messages": [row("pm_02", 2)], "next": "shared", "newer": "shared"}),
    );
    let (ticket, _, _) = asks(hear(&mut thread, Event::Input(OnThread::Older)));
    answers(
        &mut thread,
        ticket,
        &json!({"messages": [row("pm_01", 1), row("pm_02", 2), unrelated], "next": "shared"}),
    );
    assert!(!thread.page().more_older);
    let (ticket, _, query) = asks(hear(&mut thread, Event::Input(OnThread::Newer)));
    assert_eq!(query.position, Position::After("shared".into()));
    answers(
        &mut thread,
        ticket,
        &json!({"messages": [row("pm_03", 3)], "newer": "more"}),
    );
    let (ticket, _, _) = asks(hear(&mut thread, Event::Input(OnThread::Newer)));
    answers(
        &mut thread,
        ticket,
        &json!({"messages": [row("pm_04", 4)], "newer": "shared"}),
    );
    let page = thread.page();
    assert!(!page.more_newer);
    assert_eq!(ids(&page), ["pm_01", "pm_02", "pm_03", "pm_04"]);
    assert_eq!(page.groups[0].messages[0].words.plain(), "A note");
}

#[test]
fn refresh_waits_for_the_bridge_and_keeps_the_older_cursor() {
    let (mut thread, ticket, _) = opening("agent_b", None, None);
    hear(&mut thread, Event::Visible(true));
    answers(
        &mut thread,
        ticket,
        &json!({"messages": [row("pm_10", 10)], "next": "older"}),
    );
    assert_eq!(thread.wake_at(), Some(10_000));
    assert!(thread.handle(Event::Wakes, 9_999).is_empty());
    let (ticket, _, query) = asks(thread.handle(Event::Wakes, 10_000));
    assert_eq!(query.position, Position::Newest);
    let (ticket, _, query) = asks(answers(
        &mut thread,
        ticket,
        &json!({"messages": [row("pm_12", 12)], "next": "bridge"}),
    ));
    assert_eq!(query.position, Position::Before("bridge".into()));
    assert_eq!(ids(&thread.page()), ["pm_10"]);
    assert!(
        answers(
            &mut thread,
            ticket,
            &json!({"messages": [row("pm_11", 11), row("pm_10", 10)], "next": "other"})
        )
        .is_empty()
    );
    assert_eq!(ids(&thread.page()), ["pm_10", "pm_11", "pm_12"]);
    let (ticket, _, query) = asks(hear(&mut thread, Event::Input(OnThread::Older)));
    assert_eq!(query.position, Position::Before("older".into()));
    hear(&mut thread, Event::Answered(ticket, End::Failed));
    assert!(thread.page().older_failed);
    assert!(hear(&mut thread, Event::Input(OnThread::Older)).is_empty());
    let (_, _, retry) = asks(hear(&mut thread, Event::Input(OnThread::RetryOlder)));
    assert_eq!(retry, query);
}

#[test]
fn four_disjoint_refresh_pages_only_replace_the_window_at_the_end() {
    for at_end in [true, false] {
        let (mut thread, ticket, _) = opening("agent_b", None, None);
        answers(&mut thread, ticket, &json!({"messages": [row("pm_01", 1)]}));
        hear(&mut thread, Event::Input(OnThread::AtEnd(at_end)));
        let mut actions = hear(&mut thread, Event::Visible(true));
        for n in (10..14).rev() {
            let (ticket, _, query) = asks(actions);
            assert_eq!(
                query.position,
                if n == 13 {
                    Position::Newest
                } else {
                    Position::Before((n + 1).to_string())
                }
            );
            actions = answers(
                &mut thread,
                ticket,
                &json!({"messages": [row(&format!("pm_{n}"), n)], "next": n.to_string()}),
            );
        }
        assert!(actions.is_empty());
        assert_eq!(
            ids(&thread.page()),
            if at_end { ["pm_13"] } else { ["pm_01"] }
        );
        if at_end {
            let (_, _, query) = asks(hear(&mut thread, Event::Input(OnThread::Older)));
            assert_eq!(query.position, Position::Before("13".into()));
        }
    }
}

#[test]
fn losing_the_session_forgets_its_read_and_ignores_a_stale_answer() {
    let (mut thread, old, _) = opening("agent_b", None, None);
    let actions = hear(
        &mut thread,
        Event::Routes(Routes {
            primary: Route::Ready(8),
            alternate: None,
        }),
    );
    let [Action::Forget(forgot), Action::Ask(current, 8, _)]: [Action; 2] =
        actions.try_into().expect("replace the read")
    else {
        panic!("expected a forgotten read and a new one");
    };
    assert_eq!(old, forgot);
    assert_ne!(old, current);
    answers(&mut thread, old, &json!({"messages": [row("pm_stale", 2)]}));
    assert!(ids(&thread.page()).is_empty());
    answers(
        &mut thread,
        current,
        &json!({"messages": [row("pm_current", 1)]}),
    );
    assert_eq!(ids(&thread.page()), ["pm_current"]);
}

#[test]
fn returning_to_the_front_checks_the_latest_page_even_from_an_older_window() {
    let (mut thread, ticket, _) = opening("agent_b", Some("pm_02"), None);
    hear(&mut thread, Event::Visible(true));
    answers(
        &mut thread,
        ticket,
        &json!({"messages": [row("pm_02", 2)], "newer": "after"}),
    );
    assert_eq!(thread.wake_at(), None);
    hear(&mut thread, Event::Visible(false));
    let (ticket, _, query) = asks(hear(&mut thread, Event::Visible(true)));
    assert_eq!(query.position, Position::Newest);
    answers(
        &mut thread,
        ticket,
        &json!({"messages": [row("pm_04", 4), row("pm_03", 3), row("pm_02", 2)]}),
    );
    let page = thread.page();
    assert_eq!(ids(&page), ["pm_02", "pm_03", "pm_04"]);
    assert_eq!(page.anchor.as_deref(), Some("pm_02"));
    assert!(!page.more_newer);
    assert_eq!(thread.wake_at(), None);
}

#[test]
fn a_failed_look_at_the_newest_messages_says_nothing_and_comes_again() {
    let (mut thread, ticket, _) = opening("agent_b", None, None);
    answers(&mut thread, ticket, &json!({"messages": [row("pm_01", 1)]}));
    hear(&mut thread, Event::Input(OnThread::AtEnd(true)));
    let (ticket, _, _) = asks(hear(&mut thread, Event::Visible(true)));
    answers(&mut thread, ticket, &json!({"messages": [row("pm_01", 1)]}));
    let due = thread
        .wake_at()
        .expect("the end of the conversation is in sight");
    let (ticket, _, _) = asks(thread.handle(Event::Wakes, due));
    assert!(
        thread
            .handle(Event::Answered(ticket, End::Failed), due)
            .is_empty()
    );
    assert_eq!(thread.page().phase, Phase::Read);
    assert_eq!(ids(&thread.page()), ["pm_01"]);
    let again = thread.wake_at().expect("another look");
    assert!(again > due);
    let (ticket, _, _) = asks(thread.handle(Event::Wakes, again));
    answers(
        &mut thread,
        ticket,
        &json!({"messages": [row("pm_02", 2), row("pm_01", 1)]}),
    );
    assert_eq!(ids(&thread.page()), ["pm_01", "pm_02"]);
}
