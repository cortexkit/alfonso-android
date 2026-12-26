//! This driver keeps the promises about joining and pairing.

use std::time::Duration;

use phone_core::{Millis, Order, Report, Told};
use phone_net::fakes::{FakeComputer, MAILED};

use crate::joining_promises::{JoiningStage, joining_promises};
use crate::person::of_the_account;
use crate::scene::Scene;

struct Real {
    scene: Scene,
    computer: FakeComputer,
}

impl JoiningStage for Real {
    fn new(needs_approval: bool) -> Self {
        let scene = Scene::still_and_empty();
        scene.service.wants_approval(needs_approval);
        let computer = of_the_account(&scene);
        scene.phone.finds(&computer);
        Self { scene, computer }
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

    fn service_is_away(&mut self, away: bool) {
        self.scene.service.is_away(away);
    }

    fn mailed(&self) -> String {
        MAILED.to_owned()
    }

    fn approves(&mut self) {
        self.scene.service.approves();
    }

    fn code(&mut self) -> String {
        self.computer.shows_code()
    }

    fn types(&mut self, words: &[String; 4]) {
        assert!(self.computer.types(words));
    }

    fn unpairs(&mut self) {
        let nothing = phone_store::ForSent::default();
        let store = &self.scene.phone.store;
        store.unpair(self.computer.key(), &nothing).unwrap();
        self.computer.forgets(self.scene.phone.key());
    }
}

joining_promises!(Real);
