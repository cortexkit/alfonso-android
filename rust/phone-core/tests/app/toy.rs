//! The toy driver keeps the promises of a driver, too. Otherwise the tests with it would say nothing about the real one.

use std::time::Duration;

use phone_core::{
    ComputerKey, Driver, Heard, LinkId, Millis, Order, ReadingId, Report, Reports, Told, WatchId,
};

use crate::computer::Service;
use crate::numbers::Numbers;
use crate::promises::{Stage, promises};
use crate::world::{Conduct, World, paired};

struct Toy {
    world: World,
    driver: Option<Box<dyn Driver>>,
    heard: Heard,
    numbers: Numbers,
}

impl Toy {
    fn told(&self) -> Vec<Told> {
        std::iter::from_fn(|| self.heard.next(Duration::ZERO)).collect()
    }
}

impl Stage for Toy {
    fn new(computers: usize) -> Self {
        let mut world = World::new(computers, 1);
        let (reports, heard) = Reports::heard();
        Self {
            driver: Some(world.driver_alone(reports)),
            world,
            heard,
            numbers: Numbers::new(),
        }
    }

    fn key(&self, at: usize) -> ComputerKey {
        paired(at).key
    }

    fn link(&mut self) -> LinkId {
        self.numbers.link()
    }

    fn watch(&mut self) -> WatchId {
        self.numbers.watch()
    }

    fn reading(&mut self) -> ReadingId {
        self.numbers.reading()
    }

    fn order(&mut self, order: Order) {
        self.driver.as_mut().expect("it's there").take(order);
        self.world.carry_orders();
    }

    fn run(&mut self, time: Millis) -> Vec<Report> {
        self.world.run(time);
        let reports = self.told().into_iter().map(|told| match told {
            Told::Report(report) => report,
            Told::DriverGone => panic!("the driver is gone"),
        });
        reports.collect()
    }

    fn drop_driver(&mut self) -> Vec<Told> {
        self.told();
        self.driver = None;
        self.world.run(10_000);
        self.told()
    }

    fn breaks(&mut self, at: usize) {
        self.world.break_session(at, 0);
    }

    fn restarts(&mut self, at: usize) {
        self.world.restarts_as_a_whole(at, 50);
    }

    fn comes_back(&mut self, at: usize) {
        self.world.come_back(at);
    }

    fn names_change(&mut self, at: usize) {
        self.world.change_truth(|truth| {
            truth.hire(at);
        });
    }

    fn questions_hang(&mut self) {
        for at in 0..self.world.computers.len() {
            (self.world).behave(at, Service::Questions, Conduct::Hangs);
        }
    }
}

promises!(Toy);

/// The same driver for a phone on which the app was opened for the first time.
mod joins {
    use super::*;
    use crate::entrance::MAILED;
    use crate::joining_promises::{JoiningStage, joining_promises};

    struct Empty(Toy);

    impl JoiningStage for Empty {
        fn new(needs_approval: bool) -> Self {
            let mut world = World::new(1, 1);
            world.membership = phone_core::Membership::default();
            world.entrance.needs_approval = needs_approval;
            let (reports, heard) = Reports::heard();
            Self(Toy {
                driver: Some(world.driver_alone(reports)),
                world,
                heard,
                numbers: Numbers::new(),
            })
        }

        fn order(&mut self, order: Order) {
            Stage::order(&mut self.0, order);
        }

        fn run(&mut self, time: Millis) -> Vec<Report> {
            Stage::run(&mut self.0, time)
        }

        fn drop_driver(&mut self) -> Vec<Told> {
            Stage::drop_driver(&mut self.0)
        }

        fn service_is_away(&mut self, away: bool) {
            self.0.world.entrance.is_away = away;
        }

        fn mailed(&self) -> String {
            MAILED.to_owned()
        }

        fn approves(&mut self) {
            self.0.world.approves();
        }

        fn code(&mut self) -> String {
            self.0.world.shows_code(0)
        }

        fn types(&mut self, words: &[String; 4]) {
            self.0.world.types(words);
        }

        fn unpairs(&mut self) {
            let library = self.0.world.net.library().expect("there is a driver");
            let computer = phone_store::public_key(&paired(0).key).expect("a key");
            let nothing = phone_store::ForSent::default();
            library
                .unpair(computer, &nothing)
                .expect("it can be written");
        }
    }

    joining_promises!(Empty);
}
