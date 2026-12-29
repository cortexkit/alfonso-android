//! Files that other versions of the app have made.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

use cortexkit_fed_client::control::RegistryStore as _;
use cortexkit_fed_client::enrollment::{
    EnrollmentStore as _, PairJoinResult, PairJoinState, PushSealProvider as _,
};
use cortexkit_fed_client::remote_pairing::{PairingRecord, RemotePairingStore as _};
use cortexkit_fed_client::{ClientStore as _, CredentialStore as _, SendLogState};
use cortexkit_trust::KeyListState;
use fed_core::frame::EffectRef;
use phone_store::{
    AnswerPhotos, Counter, Error, FileChange, FileOwner, KeptCallEnd, KeptFile, KeptMessage,
    KeptNotes, KeptOfFeature, KeptRun, KeptShare, KeptSpeech, Known, LibraryStore, NewCommand,
    NewRun, OutboxChange, OwedThing, QuestionField, Reason, RunSends, SavedComputer, SeenNotice,
    Sent, SentFile, SpeechChange, Standing, TapKey, ToSay, VaultCard, Written, computer_key, sort,
};
use phone_views::{BellOrder, PairedComputer, StoreAction};
use phone_voice::RecordingId;
use rusqlite::Connection;

use crate::library::signing_keys::Signer;
use crate::library::{self as lib, ACCOUNT, BEGINNING, HOUR, key, peer};
use crate::support::*;

/// A `sent.db` of each version, with at least one line of every kind.
fn old_file(version: u32) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/files/sent-{version}.db"))
}

fn fill(sent: &Sent) {
    unlock(sent);
    let studio = "studio".into();
    let (settings, _) = sort(vec![
        StoreAction::Dock {
            order: vec!["ada".into(), "bo".into()],
            chosen: Some("bo".into()),
        },
        StoreAction::BellOrder(BellOrder::NewestFirst),
    ]);
    sent.write_settings(&settings).unwrap();
    sent.keep_chat_level("ada", "activity").unwrap();
    sent.keep_chat_level("bo", "a-new-level").unwrap();
    sent.keep_seen_failure("ada", 700).unwrap();
    sent.keep_seen_failure("ada", 600).unwrap();
    assert_eq!(sent.seen_failures().unwrap(), [("ada".into(), 700)]);
    sent.save_draft(&field("ada"), &studio, &draft("Hello Ada"))
        .unwrap();
    sent.save_answer(
        &"q-1".into(),
        &studio,
        b"a half answer",
        2_000,
        AnswerPhotos {
            answer: &[sent_file("f-4")],
            back: &[sent_file("f-5")],
        },
        &[],
    )
    .unwrap();
    sent.save_notes(&notes()).unwrap();
    sent.use_code(&[7; 32], 3_000).unwrap();
    sent.next_number(Counter::Changes).unwrap();
    let run = NewRun {
        computer: &computer_key(key(1)),
        record: "a run",
        others: &[],
    };
    let command = NewCommand {
        id: "a press",
        kind: "commands.run",
        computer: Some(run.computer),
        at: 4_000,
    };
    sent.start_run(&command, &run).unwrap();
    for id in ["started", "ended"] {
        sent.start_command(&NewCommand {
            id,
            kind: "rename_room",
            computer: Some(&studio),
            at: 4_000,
        })
        .unwrap();
    }
    sent.end_command("ended", b"done", 5_000);
    sent.owe(owed_thing());
    sent.write_outbox(&[OutboxChange::Keep {
        id: "m-1",
        record: b"a record",
    }])
    .unwrap();
    sent.keep_vault_answer(&vault_card(), &"home".into(), b"a signed yes")
        .unwrap();
    sent.keep_signed_records(&studio, "r-1", b"a signed record")
        .unwrap();
    for file in [sent_file("f-1"), sent_file("f-2")] {
        sent.add_file(&field("bo"), &studio, &file, 7_000).unwrap();
    }
    sent.write_outbox(&[OutboxChange::Begin {
        id: "m-2",
        record: b"with a file",
        field: Some(&field("bo")),
        edition: 0,
        text: "",
        files: &["f-1"],
        from: None,
        written: Some(Written {
            to: &field("bo"),
            at: 7_000,
        }),
    }])
    .unwrap();
    sent.stage("s-1", &sent_file("f-3"), 8_000).unwrap();
    let uploads = ["f-1", "f-4"].map(|file| FileChange::Upload {
        file,
        upload: b"an upload",
    });
    sent.write_files(&uploads).unwrap();
    sent.keep_for_a_feature(&of_a_feature()).unwrap();
    sent.seal_for_a_feature(&of_a_feature()).unwrap();
    sent.keep_hire("a hire", &studio, b"its words", None)
        .unwrap();
    sent.keep_call_end(&call_end()).unwrap();
}

fn call_end() -> KeptCallEnd {
    KeptCallEnd {
        call: "a call".into(),
        computer: "studio".into(),
        content: "a content".into(),
        since: 9_500,
    }
}

fn tap_key() -> TapKey {
    TapKey {
        public: vec![4; 65],
        chain: vec![vec![1; 700], vec![2; 600]],
        statement: b"a statement".to_vec(),
        signature: b"a signature".to_vec(),
        own_signature: b"its own signature".to_vec(),
    }
}

fn of_a_feature() -> KeptOfFeature {
    KeptOfFeature {
        feature: "shells".into(),
        key: "whose".into(),
        computer: Some("studio".into()),
        value: b"a choice".into(),
    }
}

/// What the person has said.
fn fill_speech(sent: &Sent) {
    sent.write_speech(&[
        SpeechChange::Recording {
            id: "r-1",
            record: Some(b"a recording"),
        },
        SpeechChange::Words {
            computer: "studio",
            fonso: "ada",
            record: Some(b"a list"),
        },
    ])
    .unwrap();
    let say = ToSay {
        recording: &RecordingId::new("r-1"),
        words: "Hello Lin",
        computer: &"studio".into(),
        at: 9_000,
    };
    sent.say_into_draft(&field("lin"), say).unwrap();
}

fn speech() -> KeptSpeech {
    KeptSpeech {
        recordings: vec![(RecordingId::new("r-1"), b"a recording".into())],
        lists: vec![("studio".into(), "ada".into(), b"a list".into())],
        in_fields: vec![RecordingId::new("r-1")],
        in_messages: Vec::new(),
    }
}

fn notes() -> KeptNotes {
    KeptNotes {
        document: "a plan".into(),
        computer: "studio".into(),
        fonso: Some("ada".into()),
        record: b"two notes".into(),
    }
}

fn vault_card() -> VaultCard {
    VaultCard {
        computer: "studio".into(),
        id: "card-1".into(),
        round: 2,
    }
}

fn sent_file(id: &str) -> SentFile {
    SentFile {
        id: id.into(),
        stored_as: format!("{id}.jpg"),
        name: "Garden.jpg".into(),
        mime: "image/jpeg".into(),
        size: 300_000,
        sha256: "0f".repeat(32),
        long_side: Some(2560),
    }
}

fn owed_thing() -> OwedThing {
    OwedThing {
        computer: "studio".into(),
        key: "notice:7".into(),
        content: "read".into(),
        since: 6_000,
    }
}

fn library(sent: &Arc<Sent>) -> LibraryStore {
    LibraryStore::new(sent.clone(), Arc::new(|| BEGINNING))
}

const RESULT: fn() -> PairJoinResult = || PairJoinResult {
    enrollment_id: "e".into(),
    account: "ada".into(),
    state: PairJoinState::Active,
    reason: None,
};

/// The client library's part. Its numbers go on behind the one that [`fill`] has taken.
fn fill_library(sent: &Arc<Sent>) {
    let store = library(sent);
    let to = peer(1, "epoch");
    let [_, answered] = [(); 2].map(|()| lib::intent(&store, &to));
    lib::answer(&store, &answered, b"done");
    let to_a_voice = EffectRef {
        seq: store.next_sequence().unwrap(),
        ..answered
    };
    (store.record_intent(
        &peer(2, "epoch"),
        &to_a_voice,
        "colliculus",
        "realtime.tool_call",
    ))
    .unwrap();
    lib::answer(&store, &to_a_voice, b"a secret");
    store
        .poison_epoch(&to.fingerprint, "old", "a reason")
        .unwrap();
    let rows = vec![lib::row(key(1), "Studio"), lib::new_row(key(2), "Attic", 5)];
    store.apply_unverified(ACCOUNT, &lib::list(rows)).unwrap();
    store
        .apply_unverified(ACCOUNT, &lib::removal(key(3), 1))
        .unwrap();
    lib::pair(&store, key(1), [1; 16]);
    sent.keep_alerts_of(&computer_key(key(1)), false).unwrap();
    store.learn_address(key(1), "192.0.2.1:9444").unwrap();
    lib::reach_receipt(
        &store,
        key(2),
        UNIX_EPOCH + Duration::new(1_798_000_000, 123_456_789),
    );
    lib::prove(&store, key(1), 1);
    store.offer_proof_key(key(2), &lib::challenge(2)).unwrap();
    let signer = Signer::new();
    let lists = store.signing_key_store(signer.root());
    KeyListState::open(signer.root(), lists, &[signer.list(3).as_bytes()]).unwrap();
    for _ in 0..2 {
        let alerts = store.stage().unwrap().to_hex();
        store.activate(&alerts).unwrap();
    }
    store.stage().unwrap();
    store
        .publish_sign_in(lib::token("ada", "seal"), lib::pin("p"))
        .unwrap();
    store
        .keep_account_address("ada", Some("ada@example.test"))
        .unwrap();
    store
        .keep_sign_in_begun(b"a begun sign-in", BEGINNING + HOUR)
        .unwrap();
    store.write_pending(b"a pending one").unwrap();
    store.write_transition(b"an interrupted one").unwrap();
    store.write_pair_join_result(&RESULT()).unwrap();
    store
        .mark_challenged_enrollment_submission("aa", "challenge")
        .unwrap();
    store.device_keys_or_new().unwrap();
    store.keep_approval_key(&lib::registration()).unwrap();
    store.keep_tap_key(&tap_key()).unwrap();
    store.see_notice("notice-1", 2, "approval").unwrap();
}

/// Run it by hand when the file gets a new version, and never again for that version:
/// `cargo test -p phone-store -- --ignored make_the_file_of_this_version`
#[test]
#[ignore = "writes a file into the repository"]
fn make_the_file_of_this_version() {
    let version = 2;
    assert!(
        !old_file(version).exists(),
        "files of old versions stay as they are"
    );
    let folder = Folder::new();
    fs::write(folder.file("sent.db"), "no database").unwrap();
    let sent = Arc::new(folder.open().sent);
    fill(&sent);
    fill_speech(&sent);
    fill_library(&sent);
    sent.shorten().unwrap();
    drop(sent);
    // Only signing out leaves this line, and it begins a new file.
    let connection = folder.sqlite("sent.db");
    let note = "INSERT INTO signed_out (id, note) VALUES (1, 'a note')";
    connection.execute(note, []).unwrap();
    connection
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
        .unwrap();
    drop(connection);
    fs::create_dir_all(old_file(version).parent().unwrap()).unwrap();
    fs::copy(folder.file("sent.db"), old_file(version)).unwrap();
}

/// A table that is empty in the old file would show nothing about how a new version reads it.
#[test]
fn the_file_of_this_version_has_a_line_of_every_kind() {
    for version in [1, 2] {
        check_tables(version);
    }
}

fn check_tables(version: u32) {
    let folder = Folder::new();
    fs::copy(old_file(version), folder.file("sent.db")).unwrap();
    let connection = folder.sqlite("sent.db");
    let mut statement = connection
        .prepare("SELECT name FROM sqlite_schema WHERE type = 'table'")
        .unwrap();
    let names = statement.query_map([], |row| row.get(0)).unwrap();
    let names: Vec<String> = names.map(Result::unwrap).collect();
    assert!(names.len() > 20);
    assert_eq!(
        names.iter().any(|name| name == "signing_key_lists"),
        version == 2
    );
    for name in names {
        let query = format!("SELECT EXISTS (SELECT 1 FROM \"{name}\")");
        let has_a_line: bool = connection.query_row(&query, [], |row| row.get(0)).unwrap();
        assert!(has_a_line, "{name} is empty");
    }
}

#[test]
fn a_file_of_each_version_opens_with_everything_in_it() {
    for version in [1, 2] {
        check_contents(version);
    }
}

fn check_contents(version: u32) {
    let folder = Folder::new();
    fs::copy(old_file(version), folder.file("sent.db")).unwrap();
    // Each file that is made has another one, and it has to stay the same for ever.
    let query = "SELECT name FROM identity";
    let name: String = (folder
        .sqlite("sent.db")
        .query_row(query, [], |row| row.get(0)))
    .unwrap();
    let store = folder.open();
    let aside = store.put_aside.as_ref().unwrap();
    assert_eq!(aside.reason, Reason::Damaged);
    assert_eq!(aside.path.file_name().unwrap(), "sent-aside-1.db");
    assert_eq!(store.signed_out.as_deref(), Some("a note"));
    assert!(store.membership.signed_in);
    let studio = PairedComputer {
        key: computer_key(key(1)),
        name: "Studio".to_owned(),
        box_id: Some("01".repeat(16).as_str().into()),
    };
    assert_eq!(store.membership.computers, [studio]);
    assert_eq!(store.saved.dock, ["ada".into(), "bo".into()]);
    assert_eq!(store.saved.chosen, Some("bo".into()));
    assert_eq!(store.saved.bell_order, BellOrder::NewestFirst);
    assert_eq!(store.saved.quiet, [computer_key(key(1))]);

    let sent = Arc::new(store.sent);
    unlock(&sent);
    check_library(&library(&sent), version);
    assert_eq!(sent.draft(&field("ada")), Ok(Some(draft("Hello Ada"))));
    let answer = sent.answer(&"q-1".into()).unwrap().unwrap();
    assert_eq!(
        (answer.content.as_slice(), answer.at),
        (&b"a half answer"[..], 2_000)
    );
    assert_eq!(sent.notes(), Ok(vec![notes()]));
    assert_eq!(sent.is_code_used(&[7; 32]), Ok(true));
    assert_eq!(sent.command("started"), Ok(Some(Known::Started)));
    assert_eq!(
        sent.command("ended"),
        Ok(Some(Known::Ended(b"done".into())))
    );
    let message = |id: &str, record: &[u8]| KeptMessage {
        id: id.into(),
        record: record.into(),
    };
    let mut messages = sent.outbox().unwrap();
    messages.sort_by(|one, other| one.id.cmp(&other.id));
    let expected = [message("m-1", b"a record"), message("m-2", b"with a file")];
    assert_eq!(messages, expected);
    let of_a_draft = KeptFile {
        owner: FileOwner::Draft(field("bo")),
        file: sent_file("f-2"),
        upload: None,
    };
    let of_a_message = KeptFile {
        owner: FileOwner::Message("m-2".into()),
        file: sent_file("f-1"),
        upload: Some(b"an upload".into()),
    };
    let of_a_share = KeptFile {
        owner: FileOwner::Staged("s-1".into()),
        file: sent_file("f-3"),
        upload: None,
    };
    let of_a_question = |id: &str, field, upload: Option<&[u8]>| KeptFile {
        owner: FileOwner::Question("q-1".into(), field),
        file: sent_file(id),
        upload: upload.map(Into::into),
    };
    let answer = of_a_question("f-4", QuestionField::Answer, Some(b"an upload"));
    let back = of_a_question("f-5", QuestionField::Back, None);
    let files = vec![answer, back, of_a_draft, of_a_message, of_a_share];
    assert_eq!(sent.files(), Ok(files));
    let share = KeptShare {
        number: "s-1".into(),
        at: 8_000,
        sent: None,
    };
    assert_eq!(sent.shares(), Ok(vec![share]));
    assert_eq!(sent.written_to(), Ok(vec![field("bo")]));
    assert_eq!(sent.owed(), Ok(vec![owed_thing()]));
    let answers = sent.vault_answers().unwrap();
    let [answer] = &answers[..] else {
        panic!("one yes: {answers:?}");
    };
    assert_eq!(
        (&answer.card, &answer.vault),
        (&vault_card(), &"home".into())
    );
    let content = answer.content.as_ref().map(|content| content.as_slice());
    assert_eq!(content, Some(&b"a signed yes"[..]));
    let records = sent.signed_records().unwrap();
    let content = records[0].content.as_ref();
    assert_eq!((records.len(), &*records[0].key), (1, "r-1"), "{records:?}");
    assert_eq!(content.unwrap().as_slice(), b"a signed record");
    let hires = sent.hires().unwrap();
    let [hire] = &hires[..] else {
        panic!("one hire: {hires:?}");
    };
    assert_eq!((&*hire.key, &hire.computer), ("a hire", &"studio".into()));
    let content = hire.content.as_ref().map(|content| content.as_slice());
    assert_eq!(content, Some(&b"its words"[..]));
    assert_eq!(sent.kept_for_features(), Ok(vec![of_a_feature()]));
    let sealed = sent.sealed_for_features().unwrap();
    let value = sealed[0].value.as_ref().map(|value| value.to_vec());
    assert_eq!((sealed.len(), value), (1, Some(of_a_feature().value)));
    assert_eq!(sent.call_ends(), Ok(vec![call_end()]));
    let run = KeptRun {
        id: "a press".into(),
        computer: computer_key(key(1)),
        record: "a run".into(),
    };
    assert_eq!(sent.kept_runs(), Ok(vec![run]));
    // Nothing in the send log is of a run.
    assert_eq!(sent.sends_of_run("a press"), Ok(Some(RunSends::default())));
    // Four numbers were given out, and the block they came from is used up.
    assert_eq!(sent.next_number(Counter::Changes), Ok(1025));
    assert_eq!(sent.next_number(Counter::Catalogs), Ok(1));
    assert_eq!(sent.speech(), Ok(speech()));
    let said = sent.draft(&field("lin")).unwrap().unwrap();
    assert_eq!((said.text.as_str(), said.edition), ("Hello Lin", 1));
    assert_eq!(sent.editions().unwrap()[0], (field("ada"), 0));
    assert_eq!(sent.identity().name, name);
}

fn check_library(store: &LibraryStore, version: u32) {
    let to = peer(1, "epoch");
    let open = store.unsettled(&to.fingerprint).unwrap();
    assert_eq!(open.iter().map(|row| row.seq).collect::<Vec<_>>(), [2]);
    let answered = store
        .recorded_sentinel(&to.fingerprint, "epoch")
        .unwrap()
        .unwrap();
    assert_eq!(answered.seq, 3);
    let state = store.effect(&answered).unwrap().unwrap().state;
    let SendLogState::Recorded { kind, body, binary } = state else {
        panic!("{state:?}");
    };
    assert_eq!(
        (kind.as_deref(), body.as_deref()),
        (Some("response"), Some(&b"done"[..]))
    );
    assert!(!binary);
    assert!(store.is_epoch_poisoned(&to.fingerprint, "old").unwrap());

    let row = store.registry_row(ACCOUNT, key(2)).unwrap();
    assert_eq!(row, Some(lib::new_row(key(2), "Attic", 5)));
    assert!(store.is_tombstoned(key(3)).unwrap());
    let studio = SavedComputer {
        key: key(1),
        pairing: 1,
        name: Some("Studio".into()),
        machine_id: Some([1; 16]),
        paired_at: BEGINNING,
        removed_by_computer: false,
        addresses: vec!["192.0.2.1:9444".into()],
    };
    assert_eq!(store.computers(), Ok(vec![studio]));
    let Some(PairingRecord::Matched(receipt)) = store.pairing_record(key(2)).unwrap() else {
        panic!("the receipt is gone");
    };
    let matched_at = UNIX_EPOCH + Duration::new(1_798_000_000, 123_456_789);
    assert_eq!(receipt.matched_at, matched_at);
    let keys = store.proof_keys().unwrap();
    let keys: Vec<_> = keys
        .iter()
        .map(|key| (key.computer, key.standing))
        .collect();
    assert_eq!(
        keys,
        [(key(1), Standing::Kept), (key(2), Standing::Offered)]
    );

    let alerts = store.active().unwrap().unwrap();
    let found = store.find_staged(&alerts.to_hex()).unwrap();
    assert_eq!(found, Some(alerts));

    assert_eq!(store.renewal_token().unwrap(), lib::token("ada", "seal"));
    assert_eq!(
        store.account_pin().unwrap(),
        Some(("ada".into(), lib::pin("p")))
    );
    let address = store.account_address().unwrap();
    assert_eq!(address.as_deref(), Some("ada@example.test"));
    let begun = store.sign_in_begun().unwrap().unwrap();
    assert_eq!(begun.as_slice(), b"a begun sign-in");
    assert_eq!(store.read_pending().unwrap().unwrap(), b"a pending one");
    assert_eq!(
        store.read_transition().unwrap().unwrap(),
        b"an interrupted one"
    );
    assert_eq!(store.read_pair_join_result().unwrap(), Some(RESULT()));
    assert_eq!(store.uncertain_enrollment_keys().unwrap(), ["aa"]);
    let keys = store.device_keys().unwrap().unwrap();
    assert_eq!(keys.public().as_bytes()[0], 0);
    assert_eq!(store.approval_key(), Ok(Some(lib::registration())));
    let root = Signer::new().root();
    let lists = KeyListState::open(root.clone(), store.signing_key_store(root), &[]).unwrap();
    assert_eq!(
        lists.current().unwrap().map(|list| list.seq()),
        (version >= 2).then_some(3)
    );
    assert_eq!(store.tap_key(), Ok(Some(Some(tap_key()))));
    let notice = SeenNotice {
        notice_id: "notice-1".to_owned(),
        version: 2,
        kind: "approval".to_owned(),
        at: BEGINNING,
    };
    assert_eq!(store.seen_notices(), Ok(vec![notice]));
    assert!(store.deposit_key().unwrap().is_some());
}

/// A step that was changed after it had been on phones would leave old files without the change, and nobody would notice.
#[test]
fn a_new_file_has_the_same_tables_as_one_that_grew_from_version_1() {
    let tables = |folder: &Folder| -> Vec<String> {
        let connection: Connection = folder.sqlite("sent.db");
        let mut statement = connection
            .prepare("SELECT sql FROM sqlite_schema WHERE sql IS NOT NULL ORDER BY name")
            .unwrap();
        let rows = statement.query_map([], |row| row.get(0)).unwrap();
        rows.map(Result::unwrap).collect()
    };
    let (old, new) = (Folder::new(), Folder::new());
    fs::copy(old_file(1), old.file("sent.db")).unwrap();
    drop((old.open(), new.open()));
    assert_eq!(tables(&old), tables(&new));
}

#[test]
fn the_file_of_a_newer_app_is_refused_and_left_alone() {
    let folder = Folder::new();
    let identity = folder.open().sent.identity();
    let version = |change: &str| folder.sqlite("sent.db").execute(change, []).unwrap();
    version("INSERT INTO cortexkit_schema_version VALUES ('sent', 3, 0)");
    assert_eq!(folder.try_open().err(), Some(Error::NewerApp));
    assert_eq!(folder.names("sent-aside"), [""; 0]);
    version("DELETE FROM cortexkit_schema_version WHERE version = 3");
    assert_eq!(folder.open().sent.identity(), identity);
}
