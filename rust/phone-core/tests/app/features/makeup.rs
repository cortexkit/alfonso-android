use phone_all::{Input, Makeup, OnMakeup, Open, OpenMakeup, Page};
use phone_makeup::{Tab, Tap};

use super::*;

#[test]
fn makeup_shows_the_count_of_plugins_turned_off_elsewhere_through_the_core() {
    let mut scene = Scene::with_a_fonso();
    scene.registered = || {
        phone_all::all()
            .into_iter()
            .filter(|feature| feature.name == Makeup::NAME)
            .collect()
    };
    let mut truth = Truth::default();
    let fonso = truth.hire(0);
    let computers = (0..2).map(|at| Computer::new(at, &truth)).collect();
    scene.begins(Some((truth, computers)));
    let session = SessionId(scene.session(0));
    scene.says(Report::Offers(
        session,
        Announced {
            offers: Offers::new(
                [
                    ("prefrontal", "agent.configuration"),
                    ("plexus", "plugin_access.list"),
                ],
                true,
            ),
            ..Announced::default()
        },
    ));
    scene.asked();
    let (feature, what) = Open::Makeup(OpenMakeup {
        fonso: fonso.into(),
        tab: Some(Tab::Plugins),
        draft: None,
    })
    .addressed();
    let page = scene.command(Kind::Feature(OnFeature::Open { feature, what }), None);
    scene.on_top(Some(page));
    let mut read_plugins = false;
    for _ in 0..10 {
        for order in scene.asked() {
            let ChatOrder::Call { call, .. } = &order else {
                continue;
            };
            let body = match call.operation {
                "agent.configuration" => {
                    json!({"persona": {"id": "garden"}, "revision": 1, "capabilities": [], "flows": []})
                }
                "plugin_access.list" => {
                    read_plugins = true;
                    json!({"plugins": [
                        {"package": "@example/mail", "title": "Mail", "state": "granted", "permission_id": "p1", "shared": true},
                        {"package": "@example/maps", "title": "Maps", "state": "granted", "permission_id": "p2", "shared": true},
                    ]})
                }
                _ => continue,
            };
            scene.says(answered(&order, Ok(body.to_string().into_bytes())));
        }
    }
    assert!(read_plugins);
    for (count, name) in [(1, "mail"), (2, "maps")] {
        let change = Tap::Plugin {
            package: format!("@example/{name}").into(),
            on: false,
        };
        let input = Input::Makeup(OnMakeup::Changes(change)).parcel();
        scene.command(Kind::Feature(OnFeature::Input(page, input)), None);
        let Page::Makeup(shown) = &scene.registered_pages[Makeup::NAME] else {
            panic!("the makeup page")
        };
        let bar = shown.bar.as_ref().unwrap();
        assert_eq!(bar.ends_elsewhere, count);
    }
}
