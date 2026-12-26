//! The page of one Fonso: what it says of the board, from which computer, and until when that was so.

use phone_views::{
    BoardAsked, BoardFacts, BoardNews, BoardSaid, BoardSeen, BoardState, BoardTrouble, Content,
    DockCommand, FonsoFacts, FonsoNews, Input, KeptBoard, LaneRow, Meta, NeedsRow, Parked, Part,
    Reach, StoreAction, Target, ViewId,
};

use crate::support::*;

/// A phone with the screen of one Fonso's page.
struct Pages {
    phone: Phone,
    fonso: &'static str,
    needs: Screen<NeedsRow, ()>,
    lanes: Screen<LaneRow, FonsoFacts>,
}

fn screen<R, F: Default>() -> Screen<R, F> {
    Screen {
        rows: Vec::new(),
        facts: F::default(),
        revision: 0,
        drawn: 0,
    }
}

impl Pages {
    fn new(phone: Phone) -> Self {
        Self {
            phone,
            fonso: "",
            needs: screen(),
            lanes: screen(),
        }
    }

    fn show(&mut self, fonso: &'static str) -> &mut Self {
        self.fonso = fonso;
        self.phone.handle(Input::Shown(Some(fonso.into())));
        self
    }

    /// It comes into the middle of the dock.
    fn passes(&mut self, fonso: &'static str) -> &mut Self {
        self.fonso = fonso;
        let passes = DockCommand::Passes(fonso.into());
        self.phone.handle(Input::Dock(passes));
        self
    }

    /// The screen takes what is new. Says whether there was anything.
    fn draws(&mut self) -> bool {
        let view = ViewId::Fonso(self.fonso.into());
        let is_news = self.phone.output.changed.contains(&view);
        let Some(batch) = self.phone.views.take(view.clone()) else {
            assert!(!is_news, "news that isn't there");
            return false;
        };
        self.phone.output.changed.retain(|changed| *changed != view);
        assert_eq!(batch.view, view);
        let Content::Fonso(news) = batch.content else {
            panic!("another page");
        };
        let FonsoNews {
            needs,
            lanes,
            facts,
        } = *news;
        // The screens belong to one core, so a revision never comes twice, whichever Fonso it was.
        self.needs.show(needs, (), batch.revision);
        self.lanes.show(lanes, facts, batch.revision);
        true
    }

    fn board(&mut self) -> BoardFacts {
        self.draws();
        self.lanes.facts.board.clone()
    }

    fn titles(&mut self) -> Vec<&str> {
        self.draws();
        let rows = self.lanes.rows.iter();
        rows.map(|row| row.lane.title.as_str()).collect()
    }

    fn news(&mut self, computer: &str, news: BoardNews) -> Option<BoardSaid> {
        self.phone.handle(Input::Board {
            computer: computer.into(),
            fonso: self.fonso.into(),
            news,
        });
        self.phone.output.board.clone()
    }

    /// The watch says which version is there.
    fn says(&mut self, computer: &str, version: &str) -> BoardSaid {
        let entry = value!({"agentId": self.fonso, "version": version});
        self.notice(computer, &entry)
    }

    fn notice(&mut self, computer: &str, entry: &Value) -> BoardSaid {
        let notice = BoardNews::Notice {
            opened_at: self.phone.now.real,
            lived_until: Some(self.phone.now.real),
            body: value!({"kind": "changes", "boards": [entry]})
                .to_string()
                .into_bytes(),
        };
        self.news(computer, notice).expect("a word for the keeper")
    }

    fn begin(&mut self, computer: &str) -> BoardAsked {
        let now = self.phone.now;
        (self.phone.views).begin_board(&computer.into(), &self.fonso.into(), now)
    }

    fn answer(&mut self, computer: &str, asked: BoardAsked, body: &Value) -> BoardSaid {
        let body = body.to_string().into_bytes();
        self.news(computer, BoardNews::Answer { asked, body })
            .expect("a word for the keeper")
    }

    /// The board is watched and read, and it's the current one.
    fn reads(&mut self, computer: &str, version: &str, lanes: &[Value]) -> &mut Self {
        assert_eq!(self.says(computer, version), BoardSaid::MustBeRead);
        let asked = self.begin(computer);
        let body = board(self.fonso, version, lanes);
        assert_eq!(self.answer(computer, asked, &body), BoardSaid::Right);
        self
    }

    fn stored_boards(&self) -> Vec<&KeptBoard> {
        let boards = self.phone.stored.iter().filter_map(|action| match action {
            StoreAction::Board(kept) => Some(kept),
            _ => None,
        });
        boards.collect()
    }

    fn forgotten(&self) -> Vec<&str> {
        let gone = self.phone.stored.iter().filter_map(|action| match action {
            StoreAction::ForgetBoard(fonso) => Some(fonso.as_str()),
            _ => None,
        });
        gone.collect()
    }
}

fn board(fonso: &str, version: &str, lanes: &[Value]) -> Value {
    value!({"agentId": fonso, "version": version, "laneBlocks": lanes})
}

fn lane(id: &str, items: &[Value]) -> Value {
    value!({"id": id, "title": format!("Lane {id}"), "updated_at_ms": START, "items": items})
}

fn item(id: &str, more: Value) -> Value {
    with(
        value!({"id": id, "text": format!("about {id}"), "state": "active"}),
        more,
    )
}

fn waits_for(id: &str, reference: &str) -> Value {
    let on = if reference.starts_with("ask:") {
        "user"
    } else {
        "ag_x"
    };
    item(
        id,
        value!({"state": "blocked", "wait": {"on": on, "ref": reference, "ref_state": "pending"}}),
    )
}

fn plain(id: &str) -> Value {
    lane(id, &[item("1", value!({}))])
}

fn kept(computer: &str, fonso: &str, version: &str, used: i64) -> KeptBoard {
    let body = board(fonso, version, &[plain(version)]);
    KeptBoard {
        computer: computer.into(),
        fonso: fonso.into(),
        version: Some(version.into()),
        body: body.to_string().into_bytes(),
        seen: BoardSeen {
            at: START - HOUR,
            row: None,
            used,
        },
    }
}

/// `ada` is on this one of the two computers by now.
fn moves(pages: &mut Pages, epoch: i64, to: &str) {
    for computer in ["studio", "laptop"] {
        let place = if computer == to {
            here("ada", epoch)
        } else {
            on("ada", epoch, to)
        };
        pages.phone.reads(computer, Part::Places, &places(&[place]));
    }
}

fn two_computers() -> Pages {
    let mut phone = Phone::with(&["studio", "laptop"]);
    settle(&mut phone, "studio", 1, &["ada"]);
    settle(&mut phone, "laptop", 1, &["ada"]);
    let mut pages = Pages::new(phone);
    moves(&mut pages, 2, "studio");
    pages.show("ada");
    pages
}

#[test]
fn the_page_is_complete_at_once_with_its_age_until_the_watch_has_confirmed_it() {
    let mut pages = Pages::new(studio(&["ada"]));
    let board = kept("studio", "ada", "v1", 1);
    pages.phone.handle(Input::RestoredBoard(board));
    pages.show("ada");
    assert_eq!(pages.titles(), ["Lane v1"]);
    assert_eq!(pages.board().as_of, Some(START - HOUR));
    let row = pages.lanes.facts.row.clone().expect("the row of the page");
    assert_eq!(row, pages.phone.fonso("ada"));

    assert_eq!(pages.says("studio", "v1"), BoardSaid::Right);
    assert_eq!(pages.board().as_of, None);
    assert_eq!(pages.lanes.drawn, 0, "only the facts are others");
    // The same word once more changes nothing at all.
    assert_eq!(pages.says("studio", "v1"), BoardSaid::Right);
    assert!(!pages.draws());
}

#[test]
fn nobody_has_read_it_is_not_the_same_as_no_board_or_an_empty_one() {
    let mut pages = Pages::new(studio(&["ada"]));
    pages.show("ada");
    assert_eq!(pages.board(), BoardFacts::default());
    assert_eq!(pages.board().state, BoardState::NotReadYet);

    let missing = value!({"agentId": "ada", "error": {"code": "not_found", "message": "none"}});
    assert_eq!(pages.notice("studio", &missing), BoardSaid::Right);
    let facts = pages.board();
    assert_eq!((facts.state, facts.as_of), (BoardState::NoBoard, None));

    pages.reads("studio", "v1", &[]);
    let facts = pages.board();
    assert_eq!((facts.state, facts.as_of), (BoardState::Board, None));
    assert_eq!(pages.titles(), [""; 0]);
}

#[test]
fn one_changed_item_changes_one_lane() {
    let mut pages = Pages::new(studio(&["ada"]));
    pages.show("ada");
    let mut lanes: Vec<Value> = (0..20).map(|lane| plain(&lane.to_string())).collect();
    pages.reads("studio", "v1", &lanes).draws();
    lanes[7]["items"][0]["state"] = "done".into();
    pages.reads("studio", "v2", &lanes);
    let before = pages.phone.views.compared();
    assert!(pages.draws());
    assert_eq!(pages.lanes.drawn, 1);
    assert_eq!(pages.lanes.rows[7].lane.finished, 1);
    assert_eq!(pages.phone.views.compared(), before);
}

#[test]
fn time_alone_changes_the_lanes_when_that_is_announced_and_never_in_between() {
    let mut pages = Pages::new(studio(&["ada"]));
    pages.show("ada");
    let due = item("1", value!({"eta_ms": START + HOUR}));
    let wait = value!({"on": "ag_x", "ref": "item:ag_x/it", "ref_state": "pending"});
    let far = item(
        "1",
        value!({
            "state": "blocked", "wait": wait, "eta_source": "wait", "eta_ms": START + DAY + 2 * HOUR,
        }),
    );
    let lanes = [plain("a"), lane("due", &[due]), lane("later", &[far])];
    pages.reads("studio", "v1", &lanes);
    assert_eq!(pages.titles(), ["Lane a", "Lane due", "Lane later"]);
    assert_eq!(
        pages.lanes.rows[2].later,
        Some(START + DAY + 2 * HOUR),
        "it has time"
    );
    // The board is written in between, and that is all.
    pages.phone.waits(HOUR);
    assert!(!pages.draws(), "exactly at its time an item isn't late yet");
    pages.phone.sleeps();
    assert_eq!(pages.phone.now.real, START + HOUR + 1);
    assert_eq!(pages.titles(), ["Lane due", "Lane a", "Lane later"]);
    pages.phone.sleeps();
    assert_eq!(pages.phone.now.real, START + 2 * HOUR);
    pages.draws();
    assert!(pages.lanes.rows.iter().all(|row| row.later.is_none()));
    // Somebody sets the clock back.
    pages.phone.now.real = START;
    pages.phone.handle(Input::Tick);
    assert_eq!(pages.titles(), ["Lane a", "Lane due", "Lane later"]);
}

#[test]
fn another_name_changes_exactly_the_lanes_that_name_the_fonso() {
    let mut pages = Pages::new(studio(&["ada", "bo", "cy"]));
    pages.show("ada");
    let lanes = [
        plain("a"),
        lane("bo", &[waits_for("1", "item:bo/it_1")]),
        lane("cy", &[waits_for("1", "item:cy/it_1")]),
    ];
    pages.reads("studio", "v1", &lanes).draws();
    let renamed = with(name("bo"), value!({"displayName": "Bosun"}));
    let rows = [name("ada"), renamed, name("cy")];
    pages.phone.reads("studio", Part::Names, &names(2, &rows));
    assert!(pages.draws());
    assert_eq!(pages.lanes.drawn, 1);
    let Meta::Waits { target, .. } = &pages.lanes.rows[1].lane.items[0].meta else {
        panic!("it waits");
    };
    let Target::Fonso(which) = target else {
        panic!("for a Fonso");
    };
    assert_eq!(which.name.as_deref(), Some("Bosun"));
}

#[test]
fn a_question_that_is_put_off_or_taken_back_changes_exactly_the_lanes_that_wait_for_it() {
    let mut pages = Pages::new(studio(&["ada"]));
    pages.show("ada");
    let lanes = [
        lane("waits", &[waits_for("1", "ask:q1")]),
        lane("other", &[waits_for("1", "ask:q2")]),
        plain("a"),
    ];
    let asks = |mark: Value| {
        let first = with(ask("q1", "ada", 1), value!({"kept_for_later": mark}));
        value!([first, ask("q2", "ada", 2)])
    };
    let phone = &mut pages.phone;
    phone.reads("studio", Part::Questions, &asks(Value::Null));
    pages.reads("studio", "v1", &lanes);
    assert_eq!(pages.titles(), ["Lane waits", "Lane other", "Lane a"]);

    let since = START - DAY;
    let before = pages.lanes.rows.clone();
    let phone = &mut pages.phone;
    phone.reads("studio", Part::Questions, &asks(value!({"at_ms": since})));
    // It's no longer the person's turn, so the lane isn't lifted.
    assert_eq!(pages.titles(), ["Lane other", "Lane waits", "Lane a"]);
    assert!(!before.contains(&pages.lanes.rows[1]));
    assert!(before.contains(&pages.lanes.rows[0]) && before.contains(&pages.lanes.rows[2]));
    let lane = &pages.lanes.rows[1].lane;
    assert!(!lane.waits_for_you && !lane.starts_open);
    let Meta::Waits { target, .. } = &lane.items[0].meta else {
        panic!("it waits");
    };
    let put_off = Target::YourAnswer {
        question: Some("q1".into()),
        parked: Some(Parked { since: Some(since) }),
    };
    assert_eq!(*target, put_off);
    assert!(pages.needs.rows.iter().any(|need| need.kept));

    pages
        .phone
        .reads("studio", Part::Questions, &asks(Value::Null));
    assert_eq!(pages.titles(), ["Lane waits", "Lane other", "Lane a"]);
    assert_eq!(pages.lanes.rows, before);
}

#[test]
fn what_waits_on_the_page_is_what_waits_at_this_fonso() {
    let mut pages = Pages::new(studio(&["ada", "bo"]));
    let asks = value!([ask("q1", "bo", 1), ask("q2", "ada", 2)]);
    pages.phone.reads("studio", Part::Questions, &asks);
    let cards = cards(&[card("el_1", "ada"), card("el_2", "bo")]);
    pages.phone.reads("studio", Part::Approvals, &cards);
    pages.show("ada").draws();
    let in_the_bell = [pages.phone.need("el_1"), pages.phone.need("q2")];
    assert_eq!(pages.needs.rows, in_the_bell);

    let key = in_the_bell[1].key.clone();
    let seen = pages.needs.revision;
    let views = &pages.phone.views;
    assert!(views.is_current_need_of(&"ada".into(), &key, seen));
    assert!(!views.is_current_need_of(&"bo".into(), &key, seen));
    let changed = with(ask("q2", "ada", 2), value!({"question": "Something else?"}));
    pages
        .phone
        .reads("studio", Part::Questions, &value!([changed]));
    pages.draws();
    assert!(!(pages.phone.views).is_current_need_of(&"ada".into(), &key, seen));
}

#[test]
fn only_the_page_that_is_shown_has_news_and_it_begins_with_everything() {
    let mut pages = Pages::new(studio(&["ada", "bo"]));
    pages.show("ada").reads("studio", "v1", &[plain("a")]);
    pages.draws();
    pages.show("bo");
    let of_ada = ViewId::Fonso("ada".into());
    assert_eq!(pages.phone.views.take(of_ada), None);
    // Nothing of the Fonso before is left.
    assert_eq!(pages.titles(), [""; 0]);
    assert_eq!(pages.board().state, BoardState::NotReadYet);
    let revision = pages.lanes.revision;
    pages.show("ada");
    assert_eq!(pages.titles(), ["Lane a"]);
    assert_eq!(pages.lanes.drawn, 1, "all of its rows");
    assert!(pages.lanes.revision > revision);
    pages.phone.handle(Input::Shown(None));
    assert!(!pages.draws());
}

#[test]
fn after_a_move_the_old_copy_stays_with_its_age_until_the_new_computer_has_answered() {
    let mut pages = two_computers();
    pages.reads("studio", "v1", &[plain("old")]).draws();
    pages.phone.waits(HOUR);
    // The caller says until when the watch surely stood, just before the answer that brings the move.
    let lived_until = pages.phone.now.real;
    pages.news("studio", BoardNews::Stands { lived_until });
    pages.phone.waits(HOUR);
    moves(&mut pages, 3, "laptop");
    assert_eq!(pages.titles(), ["Lane old"]);
    assert_eq!(pages.board().as_of, Some(START + HOUR));

    // The old computer has nothing to say any more, not even that everything is right.
    assert_eq!(pages.says("studio", "v1"), BoardSaid::Right);
    assert_eq!(pages.board().as_of, Some(START + HOUR));
    let asked = pages.begin("studio");
    let late = board("ada", "v2", &[plain("late")]);
    assert_eq!(pages.answer("studio", asked, &late), BoardSaid::Right);
    assert_eq!(pages.titles(), ["Lane old"]);

    // The new one may not know the Fonso yet. That doesn't mean that it has no board.
    let missing = value!({"agentId": "ada", "error": {"code": "not_found"}});
    assert_eq!(pages.notice("laptop", &missing), BoardSaid::Right);
    let facts = pages.board();
    let expected = (BoardState::Board, Some(START + HOUR));
    assert_eq!((facts.state, facts.as_of), expected);

    // A version of the old computer says nothing about the new one, even when it's the same word.
    assert_eq!(pages.says("laptop", "v1"), BoardSaid::MustBeRead);
    let asked = pages.begin("laptop");
    assert_eq!(asked.if_version(), None);
    let new = board("ada", "v1", &[plain("new")]);
    assert_eq!(pages.answer("laptop", asked, &new), BoardSaid::Right);
    assert_eq!(pages.titles(), ["Lane new"]);
    assert_eq!(pages.board().as_of, None);
}

/// Its computer has let go of it, and nobody has told the phone yet that it's on another one.
#[test]
fn a_board_that_was_there_is_gone_only_after_ten_seconds() {
    let missing = value!({"agentId": "ada", "error": {"code": "not_found"}});
    let mut pages = two_computers();
    pages.reads("studio", "v1", &[plain("a")]);
    pages.phone.waits(30 * SECOND);
    assert_eq!(pages.notice("studio", &missing), BoardSaid::Right);
    let facts = pages.board();
    assert_eq!(facts.state, BoardState::Board);
    assert_eq!(facts.as_of, Some(START + 30 * SECOND));
    pages.phone.waits(9 * SECOND);
    moves(&mut pages, 3, "laptop");
    pages.phone.waits(HOUR);
    assert_eq!(pages.titles(), ["Lane a"]);

    // Here it stays where it is.
    moves(&mut pages, 4, "studio");
    assert_eq!(pages.says("studio", "v1"), BoardSaid::Right);
    pages.draws();
    pages.notice("studio", &missing);
    pages.phone.sleeps();
    let facts = pages.board();
    assert_eq!((facts.state, facts.as_of), (BoardState::NoBoard, None));
    assert_eq!(pages.titles(), [""; 0]);
    assert_eq!(pages.forgotten(), ["ada"]);
}

/// The watch on the first computer still stands, and won't repeat what it has said meanwhile.
#[test]
fn a_fonso_that_comes_back_has_to_be_read_once_more() {
    let mut pages = two_computers();
    pages.reads("studio", "v1", &[plain("one")]);
    assert!(!pages.phone.views.board_must_be_read(&"ada".into()));
    moves(&mut pages, 3, "laptop");
    assert_eq!(pages.says("studio", "v2"), BoardSaid::Right);
    moves(&mut pages, 4, "studio");
    assert!(pages.board().as_of.is_some(), "it isn't known to be so");
    assert!(pages.phone.views.board_must_be_read(&"ada".into()));
    let asked = pages.begin("studio");
    assert_eq!(asked.if_version(), Some("v1"));
    let answer = board("ada", "v2", &[plain("two")]);
    pages.answer("studio", asked, &answer);
    assert_eq!(pages.titles(), ["Lane two"]);
    assert_eq!(pages.board().as_of, None);
    assert!(!pages.phone.views.board_must_be_read(&"ada".into()));
}

#[test]
fn a_fonso_on_a_computer_that_isnt_paired_keeps_its_copy_with_its_age() {
    let mut pages = Pages::new(studio(&["ada"]));
    pages.show("ada").reads("studio", "v1", &[plain("a")]);
    let away = with(
        place("ada", "held_elsewhere", 5),
        value!({"holder_box": "nobody's", "holder_name": "workshop"}),
    );
    pages.phone.reads("studio", Part::Places, &places(&[away]));
    assert_eq!(pages.phone.views.computer_of(&"ada".into()), None);
    assert_eq!(pages.titles(), ["Lane a"]);
    assert_eq!(pages.board().as_of, Some(START));
}

#[test]
fn a_late_answer_never_brings_an_older_board_back() {
    let mut pages = Pages::new(studio(&["ada"]));
    pages.show("ada").reads("studio", "v1", &[plain("one")]);
    let first = pages.begin("studio");
    let second = pages.begin("studio");
    pages.answer("studio", second, &board("ada", "v3", &[plain("three")]));
    pages.answer("studio", first, &board("ada", "v2", &[plain("two")]));
    assert_eq!(pages.titles(), ["Lane three"]);

    // The board has changed back, and the answer is from in between.
    let between = pages.begin("studio");
    assert_eq!(pages.says("studio", "v3"), BoardSaid::Right);
    pages.answer("studio", between, &board("ada", "v4", &[plain("four")]));
    assert_eq!(pages.titles(), ["Lane three"]);
    assert_eq!(pages.board().as_of, None);
}

#[test]
fn an_answer_that_doesnt_fit_is_refused_by_name() {
    let mut pages = Pages::new(studio(&["ada"]));
    pages.show("ada").reads("studio", "v1", &[plain("a")]);
    pages.draws();
    for (body, reason) in [
        (board("bo", "v2", &[]), "the board of another Fonso"),
        (
            value!({"unchanged": true, "version": "v7"}),
            "unchanged, although that isn't the board that is held",
        ),
        (
            value!({"version": "v2"}),
            "the list `laneBlocks` is missing or not a list",
        ),
    ] {
        let asked = pages.begin("studio");
        let said = pages.answer("studio", asked, &body);
        assert_eq!(said, BoardSaid::Unreadable(reason.into()));
        assert_eq!(pages.titles(), ["Lane a"]);
    }
    let asked = pages.begin("studio");
    let unchanged = value!({"unchanged": true, "version": "v1"});
    assert_eq!(pages.answer("studio", asked, &unchanged), BoardSaid::Right);
}

#[test]
fn a_reading_that_fails_is_told_after_ten_seconds_and_taken_back_at_once() {
    let mut pages = Pages::new(studio(&["ada"]));
    pages.show("ada").reads("studio", "v1", &[plain("a")]);
    pages.draws();
    pages.says("studio", "v2");
    assert_eq!(pages.news("studio", BoardNews::Failed), None);
    pages.phone.waits(9_999);
    assert_eq!(pages.board().trouble, None);
    // Another one changes nothing about when the first one was.
    pages.news("studio", BoardNews::Failed);
    pages.phone.sleeps();
    assert_eq!(pages.board().trouble, Some(BoardTrouble::Fails));
    pages.news("studio", BoardNews::TooLarge);
    assert_eq!(pages.board().trouble, Some(BoardTrouble::CantBeRead));
    let asked = pages.begin("studio");
    pages.answer("studio", asked, &board("ada", "v2", &[plain("b")]));
    assert_eq!(pages.board().trouble, None);

    // The end of a session is no failure.
    pages.news("studio", BoardNews::Failed);
    let over = Input::BoardsOver {
        computer: "studio".into(),
        lived_until: None,
    };
    pages.phone.handle(over).waits(HOUR);
    assert_eq!(pages.board().trouble, None);
}

#[test]
fn a_computer_that_gives_no_boards_is_a_fact_at_once() {
    let refusal = value!({"agentId": "ada", "error": {"code": "session_scope_required"}});
    let mut pages = Pages::new(studio(&["ada"]));
    pages.show("ada");
    assert_eq!(pages.notice("studio", &refusal), BoardSaid::Right);
    let facts = pages.board();
    let expected = (BoardState::NotReadYet, Some(BoardTrouble::NotOffered));
    assert_eq!((facts.state, facts.trouble), expected);
    pages.reads("studio", "v1", &[]);
    assert_eq!(pages.board().trouble, None);
    pages.news("studio", BoardNews::NotOffered);
    assert_eq!(pages.board().trouble, Some(BoardTrouble::NotOffered));
}

/// After an hour in a pocket the watch looks as if it stood. The computer counts as connecting then.
#[test]
fn a_computer_that_doesnt_answer_makes_the_board_old() {
    let mut pages = Pages::new(studio(&["ada"]));
    pages.show("ada").reads("studio", "v1", &[plain("a")]);
    assert_eq!(pages.board().as_of, None);
    for reach in [
        Reach::Connecting { last_answer: None },
        Reach::Silent { last_answer: None },
        Reach::Updating,
        Reach::Refused { last_answer: None },
    ] {
        pages.phone.reach("studio", reach);
        assert_eq!(pages.board().as_of, Some(START), "{reach:?}");
    }
    pages.phone.reach("studio", Reach::Answering);
    assert_eq!(pages.board().as_of, None);
}

#[test]
fn a_board_goes_to_the_disk_as_it_came_and_its_moment_when_the_app_leaves() {
    let mut pages = Pages::new(studio(&["ada"]));
    pages.show("ada").reads("studio", "v1", &[plain("a")]);
    pages.phone.waits(30 * SECOND);
    let expected = board("ada", "v1", &[plain("a")]).to_string().into_bytes();
    let stored = pages.stored_boards();
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].body, expected);
    assert_eq!(stored[0].version.as_deref(), Some("v1"));
    assert_eq!(stored[0].seen.at, START);

    // At most one write in half a minute, and what comes in between waits.
    pages.reads("studio", "v2", &[plain("b")]);
    pages.reads("studio", "v3", &[plain("c")]);
    let written: Vec<_> = pages.stored_boards();
    assert_eq!(written.len(), 2, "{written:?}");
    pages.phone.waits(30 * SECOND);
    assert_eq!(pages.stored_boards().len(), 3);

    pages.phone.waits(HOUR);
    let lived_until = pages.phone.now.real;
    pages.phone.stored.clear();
    pages.news("studio", BoardNews::Stands { lived_until });
    assert_eq!(pages.phone.stored, []);
    pages.phone.handle(Input::Leaving);
    let seen = pages.phone.stored.iter().find_map(|action| match action {
        StoreAction::BoardSeen { seen, .. } => Some(seen.at),
        _ => None,
    });
    assert_eq!(seen, Some(lived_until));
}

#[test]
fn a_large_board_is_shown_and_not_kept_and_the_older_one_goes() {
    let mut pages = Pages::new(studio(&["ada"]));
    pages.show("ada").reads("studio", "v1", &[plain("a")]);
    pages.phone.waits(30 * SECOND);
    assert_eq!(pages.stored_boards().len(), 1);
    let text = "x".repeat(64 * 1024);
    let large = lane("large", &[item("1", value!({"text": text}))]);
    pages.reads("studio", "v2", &[large]);
    assert_eq!(pages.titles(), ["Lane large"]);
    pages.phone.waits(HOUR);
    pages.phone.handle(Input::Leaving);
    assert_eq!(pages.stored_boards().len(), 1);
    assert_eq!(pages.forgotten(), ["ada"]);
    // Nothing is left to do.
    assert_eq!(pages.phone.output.wake_at, None);
}

#[test]
fn the_hundred_boards_that_were_used_last_are_kept() {
    let ids: Vec<&'static str> = (0..105)
        .map(|number| &*format!("fonso-{number:03}").leak())
        .collect();
    let mut pages = Pages::new(studio(&ids));
    for (used, fonso) in ids.iter().take(100).enumerate() {
        let kept = kept("studio", fonso, "v1", used as i64);
        pages.phone.handle(Input::RestoredBoard(kept));
    }
    // The oldest one is used again.
    pages.show(ids[0]).draws();
    for fonso in &ids[100..] {
        pages.show(fonso).reads("studio", "v1", &[plain("new")]);
        pages.news("studio", BoardNews::Over { lived_until: None });
    }
    assert_eq!(pages.forgotten(), ids[1..=5]);
    pages.show(ids[0]);
    assert_eq!(pages.titles(), ["Lane v1"]);
    pages.show(ids[1]);
    assert_eq!(pages.board().state, BoardState::NotReadYet);
}

/// Whoever goes from page to page quickly has the watches of many still open. None of them may lose its board.
#[test]
fn a_board_that_is_still_watched_is_kept_even_if_there_are_too_many() {
    let ids: Vec<&'static str> = (0..105)
        .map(|number| &*format!("fonso-{number:03}").leak())
        .collect();
    let mut pages = Pages::new(studio(&ids));
    for fonso in &ids {
        pages.show(fonso).reads("studio", "v1", &[plain("a")]);
    }
    pages.show(ids[0]);
    assert_eq!(pages.board().as_of, None);
    assert_eq!(pages.titles(), ["Lane a"]);
    let over = Input::BoardsOver {
        computer: "studio".into(),
        lived_until: None,
    };
    pages.phone.handle(over);
    pages.show(ids[1]);
    assert_eq!(pages.board().state, BoardState::NotReadYet);
}

#[test]
fn the_board_of_an_unpaired_computer_and_of_a_fonso_that_is_gone_go() {
    let mut pages = two_computers();
    let board = kept("laptop", "ada", "v1", 1);
    pages.phone.handle(Input::RestoredBoard(board));
    pages.phone.pairs(&["studio"]);
    let forget = StoreAction::Forget("laptop".into());
    assert!(pages.phone.stored.contains(&forget));
    assert_eq!(pages.board().state, BoardState::NotReadYet);

    pages.reads("studio", "v1", &[plain("a")]);
    pages.phone.waits(30 * SECOND);
    assert_eq!(pages.titles(), ["Lane a"]);
    pages.phone.stored.clear();
    let others = names(9, &[name("bo")]);
    pages.phone.reads("studio", Part::Names, &others);
    assert_eq!(pages.forgotten(), ["ada"]);
    assert_eq!(pages.titles(), [""; 0]);
    assert_eq!(pages.lanes.facts.row, None);
    // One that comes from the disk, although its Fonso is gone.
    pages.phone.stored.clear();
    let left_over = kept("studio", "cy", "v1", 1);
    pages.phone.handle(Input::RestoredBoard(left_over));
    assert_eq!(pages.forgotten(), ["cy"]);
}

/// Twenty go by in a second on a cheap phone, so it's counted what one costs: its own rows, its board read from its bytes the first
/// time, and nothing else.
#[test]
fn what_one_costs_that_goes_by_with_the_dock() {
    let ids: Vec<&'static str> = (0..40)
        .map(|number| &*format!("fonso-{number:02}").leak())
        .collect();
    let mut pages = Pages::new(studio(&ids));
    for (used, fonso) in ids.iter().enumerate() {
        let kept = kept("studio", fonso, "v1", used as i64);
        pages.phone.handle(Input::RestoredBoard(kept));
    }
    pages.show(ids[0]).draws();
    pages.phone.waits(HOUR).draws();
    pages.phone.stored.clear();
    let faces = pages.phone.views.portraits_revision();
    let count = |pages: &Pages| {
        (
            pages.phone.views.compared(),
            pages.phone.views.boards_read(),
        )
    };
    for (way, read_each) in [(1..40, 1), (1..40, 0)] {
        for place in way {
            let before = count(&pages);
            pages.passes(ids[place]);
            assert_eq!(
                pages.phone.output.changed,
                [ViewId::Fonso(ids[place].into())]
            );
            assert_eq!(pages.phone.output.read_anew, []);
            assert_eq!(pages.titles(), ["Lane v1"]);
            assert_eq!(pages.board().as_of, Some(START - HOUR));
            assert_eq!(
                pages.lanes.facts.row.as_ref().unwrap().fonso.as_str(),
                ids[place]
            );
            let after = count(&pages);
            assert_eq!((after.0 - before.0, after.1 - before.1), (0, read_each));
        }
    }
    assert_eq!(pages.phone.stored, [], "nothing is written");
    assert_eq!(
        pages.phone.views.portraits_revision(),
        faces,
        "no picture is asked for"
    );
    assert_eq!(
        pages.phone.views.chosen(),
        Some(&pages.phone.home.facts.chosen.clone().unwrap())
    );

    // Only the last one counts as looked at.
    pages.show(ids[39]);
    pages.phone.handle(Input::Leaving);
    let seen = pages.phone.stored.iter().filter_map(|action| match action {
        StoreAction::BoardSeen { fonso, .. } => Some(fonso.as_str()),
        _ => None,
    });
    assert_eq!(seen.collect::<Vec<_>>(), [ids[0], ids[39]]);
}

/// Two numbers of the computer are compared, and neither with the phone's clock.
#[test]
fn a_board_has_changed_when_its_row_has_another_number() {
    let row = |at: i64| with(runs("ada"), value!({"board": {"updatedAtMs": at}}));
    let mut pages = Pages::new(studio(&["ada", "bo", "cy"]));
    let ada = "ada".into();
    let dock: Vec<String> = pages.phone.dock().iter().map(|id| (*id).into()).collect();
    let beside = |place: usize| {
        let beside = pages.phone.views.beside(&dock[place].as_str().into());
        beside.iter().map(|its| its.to_string()).collect::<Vec<_>>()
    };
    assert_eq!(beside(0), [&*dock[1]]);
    assert_eq!(beside(1), [&*dock[0], &*dock[2]]);
    assert_eq!(beside(2), [&*dock[1]]);
    assert!(!pages.phone.views.board_has_changed(&ada), "nobody says so");
    pages.phone.reads("studio", Part::Fleet, &fleet(&[row(5)]));
    assert!(pages.phone.views.board_has_changed(&ada), "never read");
    pages.show("ada");
    let asked = pages.begin("studio");
    // The row changes while the answer is on its way. Nobody knows which of the two it is.
    pages.phone.reads("studio", Part::Fleet, &fleet(&[row(9)]));
    pages.answer("studio", asked, &board("ada", "v1", &[]));
    assert!(pages.phone.views.board_has_changed(&ada));
    assert_eq!(pages.says("studio", "v1"), BoardSaid::Right);
    assert!(!pages.phone.views.board_has_changed(&ada));
    // Also when the number is smaller: the computer's clock was set, or it's another computer.
    pages.phone.reads("studio", Part::Fleet, &fleet(&[row(2)]));
    assert!(pages.phone.views.board_has_changed(&ada));
}
