//! The camera: when a picture may go out, and how long it was on.

use phone_call::{Action, CameraPage, CameraTrouble, Event, Lens, Millis};
use serde_json::json;

use crate::support::{
    CALL, FONSO, MODEL, Phone, SECOND, answer_sdp, body, granted, params, started,
};

/// A call whose camera runs.
fn films() -> Phone {
    let mut phone = Phone::runs();
    phone.does(Event::Camera(CALL, true));
    phone.does(Event::CameraOn(phone.camera.unwrap()));
    assert_eq!(phone.is_open(), (true, true));
    phone
}

/// Hangs up and says which time is reported.
fn time(phone: &mut Phone) -> Millis {
    phone.does(Event::HangUp(CALL));
    let request = params(&phone.request("realtime.call_ended"));
    request["video_ms"].as_i64().expect("it's known")
}

#[test]
fn a_picture_goes_out_only_while_the_camera_runs() {
    let mut phone = Phone::runs();
    assert_eq!(phone.page().camera, CameraPage::Off(None));
    let actions = phone.does(Event::Camera(CALL, true));
    let [
        Action::StartCamera {
            lens: Lens::Back,
            camera,
            ..
        },
    ] = actions[..]
    else {
        panic!("{actions:?}");
    };
    // It never looks "on" before it is.
    assert_eq!(phone.page().camera, CameraPage::Starting(Lens::Back));
    assert_eq!(phone.is_open(), (true, false));
    phone.after(3 * SECOND);
    phone.does(Event::CameraOn(camera));
    assert_eq!(phone.page().camera, CameraPage::On(Lens::Back));
    assert_eq!(phone.is_open(), (true, true));
    // The microphone has nothing to do with it.
    phone.does(Event::Mute(CALL, true));
    assert_eq!(phone.is_open(), (false, true));
    phone.after(7 * SECOND);
    phone.does(Event::Camera(CALL, false));
    assert_eq!(phone.is_open(), (false, false));
    phone.after(5 * SECOND);
    assert_eq!(time(&mut phone), 7 * SECOND);
}

#[test]
fn a_provider_without_a_line_for_pictures_gets_none() {
    let with = |media: &str| {
        let sdp = answer_sdp().0;
        let head = sdp.split("m=video").next().unwrap();
        format!("{head}{media}")
    };
    for (sdp, is_offered) in [
        (with("m=video 9 X 96\r\na=recvonly\r\n"), true),
        (with("m=video 9 X 96\r\na=sendrecv\r\n"), true),
        (with("m=video 9 X 96\r\n"), true),
        (
            with("m=video 9 X 96\r\na=recvonly\r\nm=application 9 X y\r\na=inactive\r\n"),
            true,
        ),
        (with(""), false),
        (with("m=video 0 X 96\r\na=recvonly\r\n"), false),
        (with("m=video 9 X 96\r\na=inactive\r\n"), false),
        (with("m=video 9 X 96\r\na=sendonly\r\n"), false),
        ("v=0\r\na=inactive\r\nm=video 9 X 96\r\n".to_owned(), false),
        (
            "v=0\r\na=inactive\r\nm=video 9 X 96\r\na=recvonly\r\n".to_owned(),
            true,
        ),
    ] {
        let mut phone = Phone::asks();
        phone.answers(
            "realtime.token",
            body(&json!({
                "protocol": "openai_live", "model": MODEL, "answer_sdp": sdp, "vendor_session_id": "s",
            })),
        );
        phone.does(Event::Seen(true));
        phone.does(Event::Provider(CALL, started()));
        phone.does(Event::Active(CALL));
        let camera = phone.page().camera;
        assert_eq!(camera == CameraPage::Off(None), is_offered, "{sdp}");
        let actions = phone.does(Event::Camera(CALL, true));
        assert_eq!(!actions.is_empty(), is_offered, "{sdp}");
    }
}

#[test]
fn it_ends_when_nobody_sees_it_and_only_a_tap_starts_it_again() {
    for (ends, comes_back) in [
        (Event::Seen(false), Event::Seen(true)),
        (Event::OnHold(CALL), Event::Active(CALL)),
    ] {
        let mut phone = films();
        phone.after(2 * SECOND);
        let actions = phone.does(ends.clone());
        // First nothing goes out any more, and then the camera is told.
        assert!(matches!(
            actions[..],
            [Action::Gate(_), Action::StopCamera(CALL)]
        ));
        assert!(!phone.is_open().1);
        assert_eq!(phone.does(Event::Camera(CALL, true)), [], "not now");
        phone.after(2 * SECOND);
        phone.does(comes_back);
        assert_eq!(phone.page().camera, CameraPage::Off(None));
        assert_eq!(phone.is_open(), (true, false));
        phone.does(Event::Camera(CALL, true));
        phone.does(Event::CameraOn(phone.camera.unwrap()));
        phone.after(SECOND);
        assert_eq!(time(&mut phone), 3 * SECOND, "{ends:?}");
    }
}

#[test]
fn turning_goes_on_in_the_same_time() {
    let mut phone = films();
    phone.after(2 * SECOND);
    let actions = phone.does(Event::TurnCamera(CALL));
    assert!(matches!(
        actions[..],
        [
            Action::Gate(_),
            Action::StartCamera {
                lens: Lens::Front,
                ..
            }
        ]
    ));
    assert_eq!(phone.page().camera, CameraPage::Starting(Lens::Front));
    assert_eq!(phone.is_open(), (true, false));
    phone.after(SECOND);
    phone.does(Event::CameraOn(phone.camera.unwrap()));
    assert_eq!(phone.page().camera, CameraPage::On(Lens::Front));
    phone.after(2 * SECOND);
    assert_eq!(time(&mut phone), 5 * SECOND);

    // When the other one never comes, it was on until the turn.
    let mut phone = films();
    phone.after(2 * SECOND);
    phone.does(Event::TurnCamera(CALL));
    phone.after(4 * SECOND);
    let camera = phone.camera.unwrap();
    phone.does(Event::CameraOff(camera, CameraTrouble::Failed));
    let failed = CameraPage::Off(Some(CameraTrouble::Failed));
    assert_eq!(phone.page().camera, failed);
    assert_eq!(time(&mut phone), 2 * SECOND);
}

#[test]
fn a_camera_that_does_not_start_never_looks_on_and_counts_nothing() {
    let mut phone = Phone::runs();
    phone.does(Event::Camera(CALL, true));
    let first = phone.camera.unwrap();
    phone.does(Event::CameraOff(first, CameraTrouble::Denied));
    assert_eq!(
        phone.page().camera,
        CameraPage::Off(Some(CameraTrouble::Denied))
    );
    // The next try has forgotten it, and news of the old one doesn't count for the new one.
    phone.does(Event::Camera(CALL, true));
    phone.does(Event::CameraOn(first));
    assert_eq!(phone.page().camera, CameraPage::Starting(Lens::Back));
    let actions = phone.after(10 * SECOND);
    assert_eq!(actions, [Action::StopCamera(CALL)]);
    assert_eq!(
        phone.page().camera,
        CameraPage::Off(Some(CameraTrouble::Failed))
    );
    assert_eq!(time(&mut phone), 0);
}

#[test]
fn nobody_can_switch_it_on_before_the_call_runs() {
    let mut phone = Phone::joins();
    phone.does(Event::Seen(true));
    assert_eq!(phone.does(Event::Camera(CALL, true)), []);
    assert_eq!(phone.does(Event::TurnCamera(CALL)), []);
    phone.does(Event::Provider(CALL, started()));
    assert_eq!(phone.does(Event::TurnCamera(CALL)), [], "it's off");
}

/// Nothing can have gone out after the permission was over, so that time isn't reported either.
#[test]
fn the_time_ends_with_the_permission() {
    let mut phone = films();
    phone.sleeps(300 * SECOND);
    phone.does(Event::Tick);
    let reported = params(&phone.request("realtime.call_ended"));
    assert_eq!(reported["video_ms"], 110 * SECOND);
    let line = &phone.lines[&CALL].content;
    assert!(line.contains(&(110 * SECOND).to_string()), "{line}");
    assert!(!line.contains(FONSO));
    phone.does(Event::Ended(
        phone.asked("realtime.call_ended").unwrap(),
        granted(CALL, FONSO),
    ));
    assert_eq!(phone.lines.len(), 1, "that is no answer to an end");
}
