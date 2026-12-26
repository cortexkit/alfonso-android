//! What the features hear of the model of the next message, which only the open chat says.

use std::sync::{Arc, Mutex};

use phone_core::phone_feature::{
    Boxed, Event, Facts, Feature, NextModel, Now, Order, Random as Chance,
};
use phone_core::{Kind, Millis, View};
use serde_json::json;

use crate::support::SECOND;
use crate::world::World;

/// Each Fonso of which some chat has said a model, as often as the facts had another piece.
type Heard = Arc<Mutex<Vec<Option<(String, Arc<NextModel>)>>>>;

struct Listens(Heard);

impl Feature for Listens {
    const NAME: &'static str = "listens";
    const CHANGES: &'static [(&'static str, &'static str)] = &[];
    const KEEPS: usize = 0;
    type Open = ();
    type Input = ();
    type Page = ();

    fn new(_: Chance) -> Self {
        Self(Heard::default())
    }

    fn hears(&mut self, _: Event<(), ()>, facts: &Arc<Facts>, _: Now) -> Vec<Order<(), ()>> {
        let with_one = facts.fonsos.iter().filter_map(|fonso| {
            let model = fonso.next_model.clone()?;
            Some((fonso.id.to_string(), model))
        });
        let with_one: Vec<_> = with_one.collect();
        assert!(with_one.len() <= 1, "only one chat is open");
        let now = with_one.into_iter().next();
        let mut heard = self.0.lock().expect("nobody panics with it");
        let is_same = match (heard.last(), &now) {
            (Some(Some((of, known))), Some((fonso, model))) => {
                of == fonso && Arc::ptr_eq(known, model)
            }
            (Some(None) | None, None) => true,
            _ => false,
        };
        if !is_same {
            heard.push(now);
        }
        Vec::new()
    }

    fn wake_at(&self) -> Option<Millis> {
        None
    }
}

#[test]
fn the_open_chat_says_the_model_and_only_when_its_another_one() {
    let mut world = World::new(1, 1);
    world.change_truth(|truth| {
        truth.hire(0);
        truth.hire(0);
    });
    let heard = Heard::default();
    let its = heard.clone();
    world.features = Arc::new(move || vec![Boxed::new(Listens(its.clone()))]);
    let ids: Vec<String> = world.truth.fonsos.keys().cloned().collect();
    for (id, model) in ids.iter().zip(["sol", "terra"]) {
        world.talks(id);
        world.in_the_chat(id, |chat| {
            chat.person("w1");
            chat.words("w2");
            chat.rest();
            let its = json!({"provider": "openai", "model": model, "defaultVariant": "high"});
            chat.says.insert("model".to_owned(), its);
            chat.says.insert("serviceTier".to_owned(), json!("fast"));
        });
    }
    world.open();
    world.run(10 * SECOND);
    let all = || heard.lock().expect("nobody panics with it").clone();
    assert_eq!(all(), []);

    world.opens_the_chat(&ids[0]);
    world.run(2 * SECOND);
    let sol = NextModel {
        provider: "openai".into(),
        model: "sol".into(),
        variant: None,
        default_variant: Some("high".into()),
        service_tier: Some("fast".into()),
        stands_in: None,
    };
    let first = [Some((ids[0].clone(), Arc::new(sol)))];
    assert_eq!(all(), first);
    // Many words later it's still the same piece.
    for word in ["w3 ", "w4 ", "w5 "] {
        world.in_the_chat(&ids[0], |chat| chat.words(word));
        world.run(SECOND);
    }
    assert_eq!(all(), first);
    world.in_the_chat(&ids[0], |chat| {
        let round = json!({"requested": "openai/sol", "answered": "openai/terra", "sinceMs": 1, "until": "probe"});
        chat.says.insert("fallback".to_owned(), round);
    });
    world.run(SECOND);
    assert_eq!(all().len(), 2);
    let (of, model) = all()[1].clone().expect("a model");
    let stands_in = model.stands_in.as_ref().expect("another one answers");
    assert_eq!((&of, &*stands_in.answered), (&ids[0], "openai/terra"));

    world.opens_the_chat(&ids[1]);
    world.run(2 * SECOND);
    let last = all().pop().flatten().expect("the other chat says one, too");
    assert_eq!((&last.0, &*last.1.model), (&ids[1], "terra"));
    // The transcript of a work has a model, too, and nobody chooses the next one there.
    let work = world.gives_work(&ids[0]);
    world.in_the_work(&work, |chat| {
        let its = json!({"provider": "openai", "model": "luna"});
        chat.says.insert("model".to_owned(), its);
    });
    world.opens_the_work(&work);
    world.run(2 * SECOND);
    assert_eq!(all().last(), Some(&None));
    world.command(Kind::Show(View::Home));
    world.run(SECOND);
    assert_eq!(all().last(), Some(&None));
}
