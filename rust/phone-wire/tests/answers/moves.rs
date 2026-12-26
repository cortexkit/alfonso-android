//! What the measured refusals say about a Fonso that moves.

use phone_wire::OnAMove;

#[test]
fn each_code_says_what_it_was_measured_to_mean() {
    for (code, means) in [
        ("agent_move_frozen", Some(OnAMove::Frozen)),
        ("session_moving", Some(OnAMove::Frozen)),
        ("agent_moving", Some(OnAMove::NoSettings)),
        ("agent_move_released", Some(OnAMove::Released)),
        ("agent_held_elsewhere", Some(OnAMove::Released)),
        ("session_held_elsewhere", Some(OnAMove::Released)),
        ("not_found", Some(OnAMove::NotHere)),
        ("ask_not_found", Some(OnAMove::NotHere)),
        ("review_not_found", Some(OnAMove::NotHere)),
        // Computers of before 24 December say these while a Fonso moves, and also for any other reason.
        ("internal_error", None),
        ("storage_error", None),
        ("ask_revised", None),
        ("", None),
    ] {
        assert_eq!(OnAMove::of(code), means, "{code}");
    }
}
