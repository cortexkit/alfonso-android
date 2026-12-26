//! This driver keeps the promises that every driver owes to the work loop.

use std::time::Duration;

use phone_core::{ComputerKey, LinkId, Millis, Order, ReadingId, Report, Told, WatchId};
use phone_net::fakes::{FakeComputer, Offer, Reply};

use crate::promises::{OPERATIONS, Stage, promises};
use crate::scene::*;

struct Real {
    scene: Scene,
    computers: Vec<(FakeComputer, ComputerKey)>,
}

impl Stage for Real {
    fn new(computers: usize) -> Self {
        let scene = Scene::still();
        let [names, questions, watch] = OPERATIONS;
        let computers = (0..computers).map(|_| {
            let computer = scene.computer();
            computer.offers(&[
                Offer::Reads("entorhinal", names),
                Offer::Reads("prefrontal", questions),
                Offer::Watches("entorhinal", watch),
            ]);
            let key = scene.phone.pairs(&computer);
            (computer, key)
        });
        Self {
            computers: computers.collect(),
            scene,
        }
    }

    fn key(&self, at: usize) -> ComputerKey {
        self.computers[at].1.clone()
    }

    fn link(&mut self) -> LinkId {
        self.scene.numbers.link()
    }

    fn watch(&mut self) -> WatchId {
        self.scene.numbers.watch()
    }

    fn reading(&mut self) -> ReadingId {
        self.scene.numbers.reading()
    }

    fn order(&mut self, order: Order) {
        self.scene.order(order);
    }

    fn run(&mut self, time: Millis) -> Vec<Report> {
        self.scene.pass(Duration::from_millis(time.unsigned_abs()));
        self.scene.all_as_it_came()
    }

    fn drop_driver(&mut self) -> Vec<Told> {
        self.scene.all_as_it_came();
        self.scene.drop_driver();
        self.scene.pass(Duration::from_secs(10));
        let next = || self.scene.heard.next(Duration::ZERO);
        std::iter::from_fn(next).collect()
    }

    fn breaks(&mut self, at: usize) {
        self.computers[at].0.breaks();
    }

    fn restarts(&mut self, at: usize) {
        self.computers[at].0.restarts();
    }

    /// It never went away: the library waits two seconds after the announcement and tries again.
    fn comes_back(&mut self, _: usize) {}

    fn names_change(&mut self, at: usize) {
        self.computers[at]
            .0
            .notify(OPERATIONS[2], b"{\"changed\":true}");
    }

    fn questions_hang(&mut self) {
        for (computer, _) in &self.computers {
            computer.answers(OPERATIONS[1], |_| Reply::Later);
        }
    }
}

promises!(Real);
