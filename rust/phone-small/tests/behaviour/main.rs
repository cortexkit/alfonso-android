//! The rules alone, without the core and the trait.

use phone_small::{Action, End, Event, Order, Rooms};

const LIST: &[u8] = br#"{"rooms":[{"id":"r2","title":"Kitchen"},{"id":"r1","title":"Garden"}]}"#;

fn titles(rooms: &Rooms) -> Vec<String> {
    let page = rooms.page().expect("it's open");
    let rooms = page.rooms.expect("the list is there");
    rooms.iter().map(|room| room.title.clone()).collect()
}

#[test]
fn a_list_is_watched_read_and_put_in_order() {
    let mut rooms = Rooms::default();
    assert_eq!(rooms.handle(Event::Session(Some(7)), 0), []);
    let actions = rooms.handle(Event::Open, 0);
    let [Action::Watch(watch, 7), Action::Ask(first, 7)] = actions[..] else {
        panic!("{actions:?}");
    };
    rooms.handle(Event::Answer(first, Some(LIST.to_vec())), 0);
    assert_eq!(titles(&rooms), ["Kitchen", "Garden"]);
    let actions = rooms.handle(Event::Sort(Order::ByTitle), 0);
    assert_eq!(actions, [Action::Remember(Order::ByTitle)]);
    assert_eq!(titles(&rooms), ["Garden", "Kitchen"]);

    let actions = rooms.handle(Event::Changed(watch), 0);
    let [Action::Ask(second, 7)] = actions[..] else {
        panic!("{actions:?}");
    };
    // Something that can't be read is asked for once more, after a pause.
    assert_eq!(rooms.handle(Event::Answer(second, None), 100), []);
    assert_eq!(rooms.wake_at(), Some(2_100));
    let actions = rooms.handle(Event::Tick, 2_100);
    let [Action::Ask(third, 7)] = actions[..] else {
        panic!("{actions:?}");
    };
    let actions = rooms.handle(Event::Close, 2_200);
    assert_eq!(actions, [Action::Forget(third), Action::Unwatch(watch)]);
}

#[test]
fn a_room_is_ended_once_for_each_tap() {
    let mut rooms = Rooms::default();
    rooms.handle(Event::Open, 0);
    let end = Event::End("r1".into());
    let actions = rooms.handle(end.clone(), 0);
    let [Action::End(id, _)] = actions[..] else {
        panic!("{actions:?}");
    };
    assert_eq!(rooms.handle(end, 0), [], "it's on its way");
    rooms.handle(Event::Ended(id, End::NotDone), 0);
    let page = rooms.page().expect("it's open");
    assert!(page.not_done && page.ending.is_none());
}
