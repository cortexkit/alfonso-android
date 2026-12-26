//! The two kinds of pages that aren't like a list or a board: the history of a Fonso, which is only read, and a room, of
//! which the caller alone knows from where it can be watched.

use phone_link::{
    Action, Event, FonsoNumber, Keeper, LinkId, ReadingId, Refusal, RoomNumber, Thing, WatchEnd,
    WatchId,
};

use crate::links::ONE;
use crate::support::{HOUR, MINUTE, SECOND};
use crate::world::{Conduct, GOOD, OnRead, World, on_screen};

const HISTORY: Thing = Thing::Details(FonsoNumber(1));
const ROOM: Thing = Thing::Room(RoomNumber(1));

/// How often the history was read since the last look.
fn read(world: &mut World) -> u32 {
    let readings = world.tally.readings.get(&HISTORY).copied();
    assert_eq!(world.tally.watches.get(&HISTORY), None, "it has no watch");
    world.forget_the_past();
    readings.unwrap_or(0)
}

#[test]
fn a_history_is_read_at_once_and_then_every_minute_and_never_after_its_page() {
    let mut world = World::at_rest();
    world.show(vec![on_screen(ONE, HISTORY)]);
    world.run(SECOND);
    assert_eq!(read(&mut world), 1);
    world.run(58 * SECOND);
    assert_eq!(read(&mut world), 0);
    world.run(9 * MINUTE);
    assert_eq!(read(&mut world), 9);
    world.run(55 * SECOND);
    assert_eq!(read(&mut world), 1);
    world.show(vec![]);
    world.run(HOUR);
    assert_eq!(read(&mut world), 0);
    assert_eq!(world.wake_at(), None);
}

#[test]
fn a_history_that_is_opened_again_within_a_minute_isnt_read_again() {
    let mut world = World::at_rest();
    world.show(vec![on_screen(ONE, HISTORY)]);
    world.run(SECOND);
    world.forget_the_past();
    for _ in 0..3 {
        world.show(vec![]);
        world.run(10 * SECOND);
        world.show(vec![on_screen(ONE, HISTORY)]);
        world.run(5 * SECOND);
    }
    assert_eq!(read(&mut world), 0);
    world.run(15 * SECOND);
    assert_eq!(read(&mut world), 1);
}

#[test]
fn a_history_isnt_read_in_the_back_and_an_hour_later_at_once() {
    let mut world = World::at_rest();
    world.show(vec![on_screen(ONE, HISTORY)]);
    world.run(SECOND);
    world.back();
    world.forget_the_past();
    world.run(HOUR);
    assert_eq!(read(&mut world), 0);
    world.front();
    world.run(2 * SECOND);
    assert_eq!(read(&mut world), 1);
}

#[test]
fn a_history_that_cant_be_read_is_tried_again_only_while_its_page_is_shown() {
    let mut world = World::at_rest();
    let refuses = Conduct {
        read: OnRead::Refuse(Refusal::NotNow),
        ..GOOD
    };
    world.behave_for(ONE, HISTORY, refuses);
    world.show(vec![on_screen(ONE, HISTORY)]);
    world.run(MINUTE);
    let tries = read(&mut world);
    assert!((5..=8).contains(&tries), "{tries}");
    world.show(vec![]);
    world.run(MINUTE);
    assert_eq!(read(&mut world), 0);
}

// A room

/// A keeper alone, with a session, a room on the screen, and nothing else to do.
struct Alone {
    keeper: Keeper,
    now: i64,
}

impl Alone {
    fn new() -> (Self, WatchId, LinkId) {
        let mut keeper = Keeper::new(1);
        keeper.handle(Event::SignedIn(true), 0);
        keeper.handle(Event::Paired(vec![ONE]), 0);
        let connected = keeper.handle(Event::Front, 0);
        let link = connected.into_iter().find_map(|action| match action {
            Action::Connect(_, link) => Some(link),
            _ => None,
        });
        let link = link.expect("it connects");
        for action in keeper.handle(Event::SessionUp(link), 0) {
            if let Action::Read { reading, .. } = action {
                keeper.handle(Event::Answered(reading), 0);
            }
        }
        let mut alone = Self { keeper, now: 0 };
        let actions = alone.tell(Event::Wanted(vec![on_screen(ONE, ROOM)]));
        let watch = the_watch(&actions).expect("it's opened at once");
        (alone, watch, link)
    }

    fn tell(&mut self, event: Event) -> Vec<Action> {
        self.keeper.handle(event, self.now)
    }

    fn after(&mut self, span: i64) -> Vec<Action> {
        self.now += span;
        self.tell(Event::Tick)
    }
}

fn the_watch(actions: &[Action]) -> Option<WatchId> {
    actions.iter().find_map(|action| match action {
        Action::OpenWatch { watch, thing, .. } if *thing == ROOM => Some(*watch),
        _ => None,
    })
}

fn the_reading(actions: &[Action]) -> Option<ReadingId> {
    actions.iter().find_map(|action| match action {
        Action::Read { reading, thing, .. } if *thing == ROOM => Some(*reading),
        _ => None,
    })
}

#[test]
fn a_room_is_watched_as_soon_as_the_caller_knows_from_where() {
    let (mut alone, watch, link) = Alone::new();
    assert_eq!(alone.tell(Event::NothingToWatch(watch)), []);
    // It isn't tried again and again, and not read instead either.
    assert_eq!(the_watch(&alone.after(HOUR)), None);
    let first = the_watch(&alone.tell(Event::WatchAnew(ONE, ROOM))).expect("a watch");
    // It goes on from another place.
    let actions = alone.tell(Event::WatchAnew(ONE, ROOM));
    assert_eq!(actions[0], Action::CloseWatch(first));
    let second = the_watch(&actions).expect("a watch");
    assert_ne!(first, second);
    // In a new session everything is asked anew.
    alone.tell(Event::NothingToWatch(second));
    alone.tell(Event::SessionDown(link));
    assert!(the_watch(&alone.tell(Event::SessionUp(link))).is_some());
}

/// Otherwise a room that begins anew again and again would break the wait after a watch that doesn't last.
#[test]
fn a_watch_that_rests_isnt_opened_earlier_because_it_goes_on_from_another_place() {
    let (mut alone, watch, _) = Alone::new();
    alone.tell(Event::WatchEnded(watch, WatchEnd::NotNow));
    assert_eq!(the_watch(&alone.tell(Event::WatchAnew(ONE, ROOM))), None);
    assert!(the_watch(&alone.after(2 * SECOND)).is_some());
}

#[test]
fn what_the_caller_asks_of_a_room_begins_at_once_and_only_after_a_failure_it_waits() {
    let (mut alone, _, _) = Alone::new();
    for _ in 0..5 {
        alone.now += 10;
        let actions = alone.tell(Event::MustRead(ONE, ROOM));
        let reading = the_reading(&actions).expect("at once");
        alone.now += 10;
        alone.tell(Event::Answered(reading));
    }
    let reading = the_reading(&alone.tell(Event::MustRead(ONE, ROOM))).expect("at once");
    alone.tell(Event::Failed(reading));
    assert_eq!(the_reading(&alone.tell(Event::MustRead(ONE, ROOM))), None);
    assert_eq!(the_reading(&alone.after(800)), None);
    assert!(the_reading(&alone.after(300)).is_some());
}

/// While the room can't be watched it's read, as everything else is.
#[test]
fn a_room_that_cant_be_watched_is_read_every_half_minute() {
    let (mut alone, watch, _) = Alone::new();
    let actions = alone.tell(Event::WatchEnded(watch, WatchEnd::TooLarge));
    let mut reading = the_reading(&actions).expect("at once");
    for _ in 0..3 {
        alone.tell(Event::Answered(reading));
        assert_eq!(the_reading(&alone.after(29 * SECOND)), None);
        reading = the_reading(&alone.after(SECOND)).expect("half a minute is over");
    }
}
