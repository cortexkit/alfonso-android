use super::*;

use phone_all::{
    ConnectionsAt, Input, OnSignIns, Open, OpenConnection, Page, SignInsAt, SignInsPage,
};

const SYNCED: &str = "apikey:openai:manage-synced";
const DUPLICATE: &str = "apikey:openai:manage-fixture";
const LIST: &str = "connectors.list";
const OVERVIEW: &str = "connections.overview";

fn vault() -> Value {
    let recorded: Value = serde_json::from_str(include_str!(
        "../../../../phone-signins/fixtures/manage-phone-v1/cases.json"
    ))
    .unwrap();
    let mut body = recorded["connectors_list"]["reply"]["body"].clone();
    let rows = body["result"]["rows"].as_array().unwrap();
    let row = |id| rows.iter().find(|row| row["id"] == id).unwrap().clone();
    body["result"]["rows"] = json!([row(SYNCED), row(DUPLICATE), row(DUPLICATE)]);
    body
}

fn overview() -> Value {
    let recorded: Value = serde_json::from_str(include_str!(
        "../../../../phone-connections/fixtures/connections-app-v1.25/phone-overview.json"
    ))
    .unwrap();
    let mut body = recorded["reply"]["body"].clone();
    let row = |id, credential| {
        let mut row = body["connections"][0].clone();
        row["connection_id"] = json!(id);
        row["credential"] = json!(credential);
        row
    };
    body["connections"] = json!([
        row("shared", SYNCED),
        row("ambiguous", DUPLICATE),
        row("no-vault-row", "unlisted"),
    ]);
    body
}

fn open(scene: &mut Scene, open: Open) -> PageNumber {
    let (feature, what) = open.addressed();
    let page = scene.command(Kind::Feature(OnFeature::Open { feature, what }), None);
    scene.on_top(Some(page));
    page
}

fn input(scene: &mut Scene, number: PageNumber, input: OnSignIns) {
    let input = Input::SignIns(input).parcel();
    scene.command(Kind::Feature(OnFeature::Input(number, input)), None);
}

fn sign_ins(scene: &Scene) -> &SignInsPage {
    let Page::SignIns(page) = &scene.registered_pages[phone_all::SignIns::NAME] else {
        panic!("the sign-in page");
    };
    page
}

fn question(orders: &[ChatOrder], session: Session, operation: &str) -> ChatOrder {
    orders
        .iter()
        .find(|order| {
            matches!(order, ChatOrder::Call { session: to, call, .. }
        if to.0 == session && call.operation == operation)
        })
        .unwrap_or_else(|| panic!("{operation} on {session}: {orders:?}"))
        .clone()
}

#[test]
fn a_sign_ins_linked_services_follow_the_vaults_through_the_core() {
    let mut scene = Scene::new();
    scene.registered = || {
        phone_all::all()
            .into_iter()
            .filter(|feature| {
                matches!(
                    feature.name,
                    phone_all::SignIns::NAME | phone_all::Connections::NAME
                )
            })
            .collect()
    };
    scene.starts();
    let (studio, attic) = (scene.session(0), scene.session(1));
    for session in [studio, attic] {
        scene.says(Report::Offers(
            SessionId(session),
            Announced {
                offers: Offers::new([("claustrum", LIST), ("plexus", OVERVIEW)], true),
                ..Announced::default()
            },
        ));
    }
    scene.asked();
    let page = open(
        &mut scene,
        Open::SignIns(SignInsAt::Credential {
            computer: key_of(0).into(),
            id: SYNCED.into(),
        }),
    );
    let lists = scene.asked();
    assert_eq!(
        lists.len(),
        2,
        "the list of sign-ins doesn't read connections"
    );
    assert!(sign_ins(&scene).linked_services.is_none());
    let (first_list, second_list) = (
        question(&lists, studio, LIST),
        question(&lists, attic, LIST),
    );
    let vault = vault().to_string().into_bytes();
    scene.says(answered(&first_list, Ok(vault.clone())));
    let overviews = scene.asked();
    let first = question(&overviews, studio, OVERVIEW);
    let second = question(&overviews, attic, OVERVIEW);
    let body = overview().to_string().into_bytes();

    // The second overview comes before its own vault list; it can't use the first vault's list.
    scene.says(answered(&second, Ok(body.clone())));
    let links = sign_ins(&scene).linked_services.as_ref().unwrap();
    assert!(links.rows.is_empty());
    assert_ne!(links.status, Default::default());
    scene.says(answered(&second_list, Ok(vault)));
    let links = sign_ins(&scene).linked_services.as_ref().unwrap();
    assert_eq!(links.rows.len(), 1);
    assert_eq!(links.rows[0].key.computer, ComputerKey::from(key_of(1)));
    // The first overview comes after its vault list.
    scene.says(answered(&first, Ok(body)));
    let links = sign_ins(&scene).linked_services.as_ref().unwrap();
    assert_eq!(links.status, Default::default());
    assert_eq!(
        links
            .rows
            .iter()
            .map(|row| (row.key.computer.clone(), row.key.id.as_ref()))
            .collect::<Vec<_>>(),
        [(key_of(0).into(), "shared"), (key_of(1).into(), "shared")]
    );
    let attic_link = links.rows[1].clone();
    let original = sign_ins(&scene).at.clone();
    let duplicate = sign_ins(&scene)
        .list
        .groups
        .iter()
        .flat_map(|group| &group.rows)
        .find(|row| row.place.id.as_ref() == DUPLICATE)
        .unwrap()
        .place
        .clone();
    input(&mut scene, page, OnSignIns::Goes(SignInsAt::One(duplicate)));
    assert!(
        sign_ins(&scene)
            .linked_services
            .as_ref()
            .unwrap()
            .rows
            .is_empty()
    );
    input(&mut scene, page, OnSignIns::Goes(original));

    input(
        &mut scene,
        page,
        OnSignIns::OpenService {
            key: attic_link.key.clone(),
            seen: attic_link.seen,
        },
    );
    assert_eq!(
        scene.went,
        [GoTo::Connection {
            computer: key_of(1).into(),
            id: "shared".into(),
            seen: attic_link.seen.0,
        }]
    );
    let detail = Open::Connections(ConnectionsAt::One(OpenConnection {
        key: attic_link.key,
        seen: Some(attic_link.seen),
    }));
    let detail = open(&mut scene, detail);
    let destination = question(&scene.asked(), attic, OVERVIEW);
    let mut gone = overview();
    gone["connections"] = json!([]);
    scene.says(answered(&destination, Ok(gone.to_string().into_bytes())));
    let Page::Connections(connection) = &scene.registered_pages[phone_all::Connections::NAME]
    else {
        panic!("the connection page");
    };
    let connection = connection.one.as_ref().unwrap();
    assert!(!connection.reading && connection.facts.is_none());
    assert_eq!(format!("{:?}", connection.standing), "Gone");

    scene.close(detail);
    scene.on_top(Some(page));
    scene.command(Kind::Unpair(OnLeaving::Ask), Some(1));
    scene.command(Kind::Unpair(OnLeaving::Yes), Some(1));
    scene.says(Report::Membership(member_of([0])));
    let links = sign_ins(&scene).linked_services.as_ref().unwrap();
    assert_eq!(links.rows.len(), 1);
    assert_eq!(links.rows[0].key.computer, ComputerKey::from(key_of(0)));
}
