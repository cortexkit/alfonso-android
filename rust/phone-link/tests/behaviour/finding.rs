//! Where the Fonsos are, found out in the back for something that waits. Nothing else happens there.

use phone_link::{Action, ComputerId, Event, Keeper, LinkId, Millis, ReadingId, Refusal, Thing};

use crate::support::{HOUR, MINUTE, SECOND};

const ONE: ComputerId = ComputerId(1);
const TWO: ComputerId = ComputerId(2);
const LISTS: [Thing; 2] = [Thing::Fleet, Thing::Places];

struct Phone {
    keeper: Keeper,
    now: Millis,
}

impl Phone {
    /// An app that Android has started without a person.
    fn new() -> Self {
        let mut keeper = Keeper::new(1);
        keeper.handle(Event::SignedIn(true), 0);
        keeper.handle(Event::Paired(vec![ONE, TWO]), 0);
        Self { keeper, now: 0 }
    }

    fn tell(&mut self, event: Event) -> Vec<Action> {
        self.now += 100;
        self.keeper.handle(event, self.now)
    }

    fn back(&mut self, keep: &[ComputerId], find: &[ComputerId]) -> Vec<Action> {
        self.tell(Event::Back {
            keep: keep.to_vec(),
            find: find.to_vec(),
        })
    }

    fn time_goes_on(&mut self, span: Millis) -> Vec<Action> {
        let end = self.now + span;
        let mut all = Vec::new();
        while let Some(at) = self.keeper.wake_at().filter(|at| *at <= end) {
            self.now = self.now.max(at);
            all.extend(self.keeper.handle(Event::Tick, self.now));
        }
        self.now = end;
        all
    }
}

fn link_of(actions: &[Action], to: ComputerId) -> LinkId {
    let link = actions.iter().find_map(|action| match action {
        Action::Connect(computer, link) if *computer == to => Some(*link),
        _ => None,
    });
    link.expect("it connects")
}

fn readings(actions: &[Action]) -> Vec<(Thing, ReadingId)> {
    let readings = actions.iter().filter_map(|action| match action {
        Action::Read { thing, reading, .. } => Some((*thing, *reading)),
        _ => None,
    });
    readings.collect()
}

fn things(readings: &[(Thing, ReadingId)]) -> Vec<Thing> {
    readings.iter().map(|(thing, _)| *thing).collect()
}

#[test]
fn only_the_two_lists_are_read_and_only_where_they_are_needed() {
    let mut phone = Phone::new();
    let made = phone.back(&[ONE, TWO], &[ONE]);
    let (one, two) = (link_of(&made, ONE), link_of(&made, TWO));
    assert_eq!(phone.tell(Event::SessionUp(two)), [], "it only sends");
    let begun = phone.tell(Event::SessionUp(one));
    let read = readings(&begun);
    assert_eq!((begun.len(), things(&read)), (2, LISTS.to_vec()));
    assert_eq!(phone.tell(Event::Answered(read[0].1)).len(), 1, "it stands");
    let over = phone.tell(Event::Answered(read[1].1));
    let found = Action::WereFound {
        computer: ONE,
        is_known: true,
    };
    assert_eq!(over, [found]);
    // That was all for this session, also when somebody says that a list is old.
    assert_eq!(phone.tell(Event::MustRead(ONE, Thing::Places)), []);
    assert_eq!(phone.back(&[ONE, TWO], &[ONE]), []);
    assert_eq!(phone.time_goes_on(HOUR), []);
    // The next session can be with a computer that knows better.
    phone.tell(Event::SessionDown(one));
    let begun = phone.tell(Event::SessionUp(one));
    assert_eq!(things(&readings(&begun)), LISTS);
}

#[test]
fn a_computer_that_does_not_say_it_is_not_asked_a_second_time() {
    let ends: [fn(ReadingId) -> Event; 4] = [
        Event::Failed,
        Event::TooSlow,
        Event::NothingToRead,
        |reading| Event::Refused(reading, Refusal::NotNow),
    ];
    for end in ends {
        let mut phone = Phone::new();
        let link = link_of(&phone.back(&[ONE], &[ONE]), ONE);
        let read = readings(&phone.tell(Event::SessionUp(link)));
        // One answer is only half of it.
        let over = Action::WereFound {
            computer: ONE,
            is_known: false,
        };
        assert!(!phone.tell(Event::Answered(read[0].1)).contains(&over));
        assert!(phone.tell(end(read[1].1)).contains(&over));
        assert_eq!(phone.time_goes_on(HOUR), []);
    }
}

/// A computer that is asked for it later has a session already, and one that nobody needs any more gives its readings up.
#[test]
fn it_can_be_needed_later_and_no_longer() {
    let mut phone = Phone::new();
    let link = link_of(&phone.back(&[ONE], &[]), ONE);
    assert_eq!(phone.tell(Event::SessionUp(link)), []);
    let read = readings(&phone.back(&[ONE], &[ONE]));
    assert_eq!(things(&read), LISTS);
    let given_up = phone.back(&[ONE], &[]);
    for (_, reading) in read {
        assert!(given_up.contains(&Action::ForgetReading(reading)));
    }
}

/// The half minute behind the front is as always, and only then it's a matter of the job.
#[test]
fn it_begins_where_the_half_minute_ends() {
    let mut phone = Phone::new();
    let link = link_of(&phone.tell(Event::Front), ONE);
    phone.tell(Event::SessionUp(link));
    let early = phone.back(&[ONE], &[ONE]);
    assert_eq!(early, [Action::Save]);
    let late = phone.time_goes_on(31 * SECOND);
    let read = readings(&late);
    assert_eq!(things(&read), LISTS);
    let is_of_a_watch = |action: &&Action| matches!(action, Action::OpenWatch { .. });
    assert_eq!(late.iter().filter(is_of_a_watch).count(), 0);
    // In front, everything is watched and read as after any return.
    let front = phone.tell(Event::Front);
    assert!(front.iter().filter(is_of_a_watch).count() > 3);
    for (_, reading) in read {
        phone.tell(Event::Answered(reading));
    }
    phone.back(&[ONE], &[ONE]);
    assert_eq!(things(&readings(&phone.time_goes_on(MINUTE))), LISTS);
}
