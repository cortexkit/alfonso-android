//! The two computers with their thirty Fonsos, as files of a world. Everything but the chats and the pictures, which are answered apart.

use std::collections::BTreeMap;

use phone_core::Millis;
use serde_json::{Map, Value, json};
use sha2::{Digest as _, Sha256};

use super::HARNESS;

const MINUTE: Millis = 60_000;
const HOUR: Millis = 60 * MINUTE;

/// By their place in the index: what it calls them, and their names.
pub(super) const COMPUTERS: [(&str, &str); 2] = [("workshop", "Workshop"), ("studio", "Studio")];

/// The first one has the long chat. Every second one lives at the second computer. None of them works, because in a rest nothing may change.
pub(super) const NAMES: [&str; 30] = [
    "Amber", "Birk", "Coral", "Dune", "Ebb", "Fen", "Gull", "Haze", "Isle", "Jetty", "Kelp",
    "Lark", "Moss", "Nook", "Opal", "Pebble", "Quill", "Reed", "Slate", "Tarn", "Umber", "Vale",
    "Wren", "Yarrow", "Zephyr", "Brine", "Cove", "Drift", "Fjord", "Heron",
];

const PROJECTS: [&str; 6] = [
    "Harbour walk",
    "Tide tables",
    "Lighthouse",
    "Bird hide",
    "Night tram",
    "Rope store",
];

const SENTENCES: [&str; 5] = [
    "Two of the three signs have their Arabic line. The third is too narrow for it.",
    "The upper path is measured, the lower one waits for a dry morning.",
    "The arrow at the meadow gate points left, and that is still wrong.",
    "All stops have a time now, also the café.",
    "The photo wall needs one more picture from the lookout.",
];

const LANES: [(&str, [&str; 5]); 4] = [
    (
        "Signs",
        [
            "Measure the posts",
            "Write the three lines",
            "Check the contrast",
            "Settle the arrow",
            "Send the file to the printer",
        ],
    ),
    (
        "Route",
        [
            "Walk the upper path",
            "Count the steps",
            "Compare the times",
            "Draw the map",
            "Write the note",
        ],
    ),
    (
        "The morning",
        [
            "Look at the board",
            "Read the gauge",
            "Put up the table",
            "Sort the name cards",
            "Send the message",
        ],
    ),
    (
        "Photos",
        [
            "Find the old ones",
            "Name the places",
            "Choose twelve",
            "Print them",
            "Hang them up",
        ],
    ),
];

/// The pictures that a person can pick, each with the newest version that it's drawn in.
const PICTURES: [(&str, u32); 7] = [
    ("creature.wild", 5),
    ("creature.wild-plus", 3),
    ("creature.sprouts", 3),
    ("creature.pixel-critters", 3),
    ("creature.knitted-toys", 3),
    ("creature.small-robots", 3),
    ("creature.drawn-heads", 3),
];

fn digest(kind: &str, of: &str) -> String {
    let bytes = Sha256::digest(format!("{kind}/{of}"));
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub(super) fn fonso(at: usize) -> String {
    format!("agent_{}", &digest("fonso", NAMES[at])[..16])
}

pub(super) fn session(at: usize) -> String {
    format!("ses_{}", &digest("session", NAMES[at])[..20])
}

/// The computer at which this Fonso lives.
pub(super) fn home_of(at: usize) -> usize {
    at % COMPUTERS.len()
}

fn picture(at: usize) -> Value {
    let (kind, version) = PICTURES[at % PICTURES.len()];
    let fingerprint = &digest("picture", NAMES[at])[..32];
    json!({"fingerprint": fingerprint, "type": kind, "version": version})
}

/// What the pictures of all Fonsos at one computer are drawn from, half a megabyte. It's only made when the phone asks for it, which it
/// does once.
pub(super) fn pictures(computer: usize) -> Value {
    let all = (0..NAMES.len()).filter(|at| home_of(*at) == computer);
    let all = all.map(|at| {
        let mut avatar = picture(at);
        // Any bytes are a picture.
        let genome: String = (0..512)
            .map(|part| digest("genome", &format!("{at}/{part}")))
            .collect();
        avatar["genome"] = genome.into();
        avatar["agentId"] = fonso(at).into();
        avatar
    });
    let all: Vec<Value> = all.collect();
    json!({"result": {"avatars": all, "generation": 6, "incarnation": "0123456789abcdef"}})
}

/// How many steps of each lane are done.
fn lanes(at: usize) -> Vec<(usize, usize)> {
    let count = 2 + at % 2;
    let lanes = (0..count).map(|nth| ((at + nth) % LANES.len(), (at + 2 * nth) % 5));
    lanes.collect()
}

fn sentence(at: usize) -> String {
    let (nth, words) = (at / SENTENCES.len() + 1, SENTENCES[at % SENTENCES.len()]);
    format!("{words} That was round {nth}.")
}

/// When this Fonso has last done something. All of it is hours ago, so that no page has to count minutes. The one with the long chat comes first, and
/// so it's the one that the phone shows before anybody has chosen another.
pub(super) fn rests_since(at: usize, began: Millis) -> Millis {
    began - 3 * HOUR - at as Millis * 7 * HOUR
}

fn fleet_row(at: usize, began: Millis) -> Value {
    let since = rests_since(at, began);
    let lanes: Vec<Value> = lanes(at)
        .into_iter()
        .map(|(lane, done)| {
            json!({
                "laneId": lane_id(at, lane), "title": LANES[lane].0, "done": done, "active": 0, "blocked": 0, "onUser": 0, "pending": 5 - done,
            })
        })
        .collect();
    let project = at % PROJECTS.len();
    json!({
        "agentId": fonso(at), "activity": "idle", "activityAtMs": since, "latestActivityMs": since,
        "board": {
            "lanes": lanes, "statusState": "idle", "statusText": sentence(at), "truncated": false,
            "updatedAtMs": since,
        },
        "pendingAskCount": 0, "unreadNoticeCount": 0, "waitingModulesKnown": false,
        "project": {"id": format!("pj-{project}"), "roots": [format!("/projects/{project}")]},
        "residence": {"harness": HARNESS, "session": session(at), "state": "active"},
        "work": {"campaigns": 0, "consults": 0, "masons": 0, "sidekicks": 0},
    })
}

fn lane_id(at: usize, lane: usize) -> String {
    format!("ln_{}", &digest("lane", &format!("{at}/{lane}"))[..16])
}

fn version(at: usize) -> String {
    format!("bv2-{}", &digest("board", NAMES[at])[..32])
}

fn board(at: usize, began: Millis) -> Value {
    let since = rests_since(at, began);
    let lanes: Vec<Value> = lanes(at)
        .into_iter()
        .map(|(lane, done)| {
            let (title, steps) = LANES[lane];
            let items: Vec<Value> = (steps.iter().enumerate())
                .map(|(nth, text)| {
                    let state = if nth < done { "done" } else { "pending" };
                    let id = format!("it_{}", &digest("step", &format!("{at}/{lane}/{nth}"))[..16]);
                    json!({"id": id, "state": state, "text": text, "changed_at_ms": since, "content_changed_at_ms": since})
                })
                .collect();
            json!({"id": lane_id(at, lane), "items": items, "title": title, "status": "In progress", "updated_at_ms": since})
        })
        .collect();
    json!({"result": {
        "agentId": fonso(at),
        "blocks": [{
            "blockId": "status.main", "digest": {"title": sentence(at)}, "kind": "status", "lane": "status", "props": {"text": sentence(at)},
            "rev": 2, "updatedAtMs": since,
        }],
        "health": {"kind": "health", "props": {
            "rung2Counters": {"turnFinalQuestionsWithoutAsk": 0}, "rung3Counters": {"nudges": 0, "staleChipShown": false}, "statusTruncations": 0,
        }},
        "laneBlocks": lanes, "servedBlocks": 1, "servedSeq": 4, "totalBlocks": 1, "version": version(at), "vocabulary": "board-wire-v1",
    }})
}

/// Collects what one computer answers, each body in a file of its own.
struct Answers<'a> {
    computer: &'a str,
    files: &'a mut BTreeMap<String, Vec<u8>>,
    answers: Map<String, Value>,
    opens: Map<String, Value>,
}

impl Answers<'_> {
    fn file(&mut self, name: &str, body: &Value) -> String {
        let path = format!("{}/{}.json", self.computer, name.replace(' ', "."));
        self.files
            .insert(path.clone(), body.to_string().into_bytes());
        path
    }

    fn answers(&mut self, call: &str, body: &Value) {
        let file = self.file(call, body);
        self.answers.insert(call.into(), file.into());
    }

    fn opens(&mut self, call: &str, body: &Value) {
        let file = self.file(call, body);
        self.opens.insert(call.into(), json!([file]));
    }
}

/// The files of the world, with its index. The story begins at `now`, and `began` is when this phone has played it for the first time: all
/// moments count from there, so that the next start of the app finds the same as it has kept.
pub(super) fn files(began: Millis, now: Millis) -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    let all: Vec<usize> = (0..NAMES.len()).collect();
    let boxes = COMPUTERS.map(|(id, _)| digest("box", id)[..32].to_owned());
    let names: Vec<Value> = all
        .iter()
        .map(|&at| {
            let project = at % PROJECTS.len();
            json!({
                "agentId": fonso(at), "avatar": picture(at), "displayName": NAMES[at], "labels": [], "role": "head", "tag": "",
                "project": {"id": format!("pj-{project}"), "name": PROJECTS[project]},
            })
        })
        .collect();
    let mut steps = Vec::new();
    for (place, (computer, _)) in COMPUTERS.iter().enumerate() {
        let its: Vec<usize> = all
            .iter()
            .copied()
            .filter(|at| home_of(*at) == place)
            .collect();
        let run = digest("run", computer)[..32].to_owned();
        let stamp = json!({"incarnation": run, "seq": 1});
        let cursor = json!({"incarnation": run, "scope": digest("scope", computer), "seq": 1});
        let resync = json!({"kind": "resync", "asOf": stamp, "cursor": cursor});
        let mut to = Answers {
            computer,
            files: &mut files,
            answers: Map::new(),
            opens: Map::new(),
        };
        to.answers("agent.fleet_identity", &json!({"result": {
            "agents": names, "generation": 6, "incarnation": "0123456789abcdef", "logPosition": 0, "token": "0123456789abcdef:6", "unchanged": false,
        }}));
        let places: Vec<Value> = all
            .iter()
            .map(|&at| {
                let there = home_of(at);
                json!({
                    "agent_id": fonso(at), "cut_id": null, "epoch": 1, "holder": boxes[there], "holder_box": boxes[there],
                    "holder_name": COMPUTERS[there].1, "known": true, "read_at_ms": 700, "stale": false,
                    "status": if there == place { "held_here" } else { "held_elsewhere" },
                })
            })
            .collect();
        to.answers("agent.where_many", &json!({"result": {"agents": places}}));
        let rows: Vec<Value> = its.iter().map(|&at| fleet_row(at, began)).collect();
        to.answers("fleet.status", &json!({"result": {
            "agents": rows, "token": format!("{run}:1"), "unchanged": false, "unreadNoticeCount": 0,
        }}));
        to.answers("ask.list_pending_for_user", &json!({"result": []}));
        to.answers(
            "consent.list_pending",
            &json!({"result": {"records": [], "revision": format!("pending-v1:1:{run}")}}),
        );
        to.answers("rooms.list_for_user", &json!({"result": {"rooms": []}}));
        to.answers(
            "artifact.list_for_user",
            &json!({"result": {"artifacts": [], "next_cursor": null}}),
        );
        to.answers(
            "callosum.own_proof_read",
            &json!({"session_proven": true, "state": "accepted"}),
        );
        // Answered apart, see `Long`. The index has them so that the computer offers them.
        for call in ["agent.avatar_read", "session.chat_read"] {
            to.answers(call, &json!({}));
        }
        to.opens("session.chat_watch", &json!({}));
        to.opens("agent.fleet_identity_watch", &json!({"changed": true}));
        to.opens("agent.where_watch", &json!({"changed": true}));
        to.opens(
            "fleet.status_watch",
            &json!({"kind": "resync", "cursor": format!("{run}:1"), "final": true, "agents": rows}),
        );
        to.opens("ask.watch_pending_for_user", &resync);
        to.opens("consent.watch_pending", &json!({"type": "reread"}));
        to.opens("rooms.watch_for_user", &resync);
        for &at in &its {
            let (fonso, session) = (fonso(at), session(at));
            to.answers(&format!("board.state {fonso}"), &board(at, began));
            to.opens(&format!("board.versions_watch {fonso}"), &json!({
                "kind": "changes", "cursor": cursor, "boards": [{"agentId": fonso, "version": version(at)}],
            }));
            to.answers(&format!("session.details {session}"), &json!({"result": {
                "incarnation": "0123456789abcdef", "sender": {"interrupt": false, "modes": ["steer", "idle_start"]},
            }}));
            to.answers(&format!("agent.session_for_harness {session}"), &json!({"result": {
                "agent_id": fonso, "ended_at_ms": null, "harness": HARNESS, "incarnation": "0123456789abcdef", "network": "unknown",
                "network_history": [], "project_root": "/projects", "ref": "1", "ref_kind": "pi-session", "runner": HARNESS, "session": session,
            }}));
        }
        let Answers { answers, opens, .. } = to;
        steps.push(json!({"at": 0, "computer": computer, "reachable": true, "answers": answers, "opens": opens}));
    }
    let computers: Vec<Value> = (COMPUTERS.iter().zip(&boxes))
        .map(|((id, name), its)| json!({"id": id, "key": digest("key", id), "name": name, "box": its}))
        .collect();
    let index = json!({
        "mark": crate::TEST_MARK, "format": 3, "starts_at": now, "still_at": 0,
        // As far away as a computer that is reached over the relay.
        "delay": 150,
        "clock": "own", "moments": [],
        "names": {
            "board.state": "agentId", "board.versions_watch": "agentIds", "session.details": "session",
            "agent.session_for_harness": "session",
        },
        "computers": computers, "steps": steps, "changes": [], "instead": {}, "posts": [],
    });
    files.insert("index.json".into(), index.to_string().into_bytes());
    files
}
