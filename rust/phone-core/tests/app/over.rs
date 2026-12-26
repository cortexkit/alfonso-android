//! What lies over an open chat, or under it: a step of the work, the search, and a document that was opened from a row. The chat
//! itself must not notice any of it.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use phone_chat::fakes::Chat;
use phone_chat::{CallState, Copied, Finding, Hit, Looking, Origin, Says, Step, StepLine, Whole};
use phone_core::phone_documents::Shows;
use phone_core::{
    CopyIs, End, Kind, Millis, OnChat, OnSearch, OnStep, OpenDocument, OpenPage, OpenStep,
    PageInput, PageNumber, PictureShows, Refused, RowsFrom, SearchNews, StepNews, TextNumber, View,
};
use serde_json::json;

use crate::chats::{ends_and_opens, ends_well, reads_the_whole_chat, something, talking};
use crate::library::png;
use crate::support::{HOUR, MINUTE, Random, SECOND, cases};
use crate::talking::text_of;
use crate::truth::key_of;
use crate::world::World;

/// The page of a step as the screen has it: only what has come in batches.
#[derive(Clone, Debug)]
pub struct StepPage {
    pub number: PageNumber,
    pub step: Step,
    /// The lines that have come of each text that the page still has.
    pub lines: BTreeMap<TextNumber, BTreeMap<u64, StepLine>>,
    pub pictures: Vec<PictureShows>,
    pub copied: Option<Copied>,
    pub file: CopyIs,
    /// How many bytes of text each batch had.
    pub batches: Vec<usize>,
}

impl StepPage {
    pub fn draw(page: &mut Option<Self>, news: StepNews) {
        let last = page.take().filter(|page| page.number == news.number);
        let mut its = last.unwrap_or_else(|| {
            assert!(news.is_whole, "another opening begins with a whole page");
            Self {
                number: news.number,
                step: news.step.clone(),
                lines: BTreeMap::new(),
                pictures: Vec::new(),
                copied: None,
                file: CopyIs::None,
                batches: Vec::new(),
            }
        });
        if news.is_whole {
            its.lines.clear();
        }
        let texts: BTreeMap<TextNumber, u64> = (news.step.texts().into_iter())
            .map(|text| (text.number, text.first))
            .collect();
        its.lines.retain(|text, _| texts.contains_key(text));
        let mut bytes = 0;
        for some in news.lines {
            let lines = &some.lines.lines;
            // The oldest lines can be let go while somebody asks for what stands before one of them. Then there's nothing before, and
            // all the rest is behind.
            let is_between = some.lines.more_before && some.lines.more_behind;
            assert!(!lines.is_empty() || !is_between, "a hole in {some:?}");
            let size: usize = lines.iter().map(|line| line.text.len()).sum();
            assert!(lines.len() <= 200 && size <= 64 * 1024, "one window");
            bytes += size;
            if texts.contains_key(&some.text) {
                let its = its.lines.entry(some.text).or_default();
                its.extend(some.lines.lines.into_iter().map(|line| (line.number, line)));
            }
        }
        for (text, lines) in &mut its.lines {
            // The oldest ones aren't held any more.
            *lines = lines.split_off(&texts[text]);
        }
        its.batches.push(bytes);
        its.step = news.step;
        its.pictures = news.pictures;
        its.copied = news.copied.or(its.copied);
        its.file = news.file;
        *page = Some(its);
    }

    fn output(&self) -> &phone_chat::Printing {
        self.step.output.as_ref().expect("an output")
    }

    /// The lines of the output that the screen has.
    fn printed(&self) -> Vec<(u64, &str)> {
        let lines = self.lines.get(&self.output().text.number);
        let lines = lines.into_iter().flatten();
        lines
            .map(|(number, line)| (*number, line.text.as_str()))
            .collect()
    }
}

/// The search as the screen has it.
#[derive(Clone, Debug)]
pub struct SearchPage {
    pub number: PageNumber,
    pub state: Finding,
    pub hits: Vec<Arc<Hit>>,
    pub has_more: bool,
    pub batches: usize,
}

impl SearchPage {
    pub fn draw(page: &mut Option<Self>, news: SearchNews) {
        let last = page.take().filter(|page| page.number == news.number);
        assert!(last.is_some() || news.is_whole, "another opening is whole");
        let (mut hits, batches) = last.map(|its| (its.hits, its.batches)).unwrap_or_default();
        if news.is_whole {
            hits.clear();
        }
        hits.extend(news.hits);
        *page = Some(Self {
            number: news.number,
            state: news.state,
            hits,
            has_more: news.has_more,
            batches: batches + 1,
        });
    }
}

impl World {
    pub fn chat_number(&self) -> PageNumber {
        self.screens.chat.as_ref().expect("a chat").number
    }

    /// The names of the calls that the page of the chat has.
    pub fn calls_on_the_page(&self) -> Vec<String> {
        let rows = self.screens.chat.iter().flat_map(|page| &page.rows);
        rows.filter_map(|row| match &row.says {
            Says::Call(call) => call.call.clone(),
            _ => None,
        })
        .collect()
    }

    pub fn opens_a_step(&mut self, call: &str) -> u64 {
        let step = OpenStep {
            chat: self.chat_number(),
            call: call.to_owned(),
        };
        // Whoever closes it is in the chat again, so that is still what the person has open.
        self.view = View::Step;
        self.screens.step = None;
        self.command(Kind::Open(OpenPage::Step(step)))
    }

    fn opens_the_search(&mut self) -> u64 {
        self.view = View::Search;
        self.screens.search = None;
        let chat = self.chat_number();
        self.command(Kind::Open(OpenPage::Search(chat)))
    }

    pub fn opens_over_the_chat(&mut self, document: OpenDocument) -> u64 {
        self.view = View::Document;
        self.command(Kind::Open(OpenPage::Document(document)))
    }

    /// The person closes what lies over this page.
    pub fn comes_back_to(&mut self, view: View) {
        self.view = view.clone();
        self.command(Kind::Show(view));
    }

    fn step_page(&self) -> &StepPage {
        self.screens.step.as_ref().expect("a step")
    }

    fn on_step(&mut self, input: OnStep) {
        let number = self.step_page().number;
        self.command(Kind::OnPage(number, PageInput::Step(input)));
    }

    fn search(&self) -> &SearchPage {
        self.screens.search.as_ref().expect("a search")
    }

    fn on_search(&mut self, input: OnSearch) {
        let number = self.search().number;
        if matches!(input, OnSearch::GoTo(_)) {
            self.view = View::Chat;
        }
        self.command(Kind::OnPage(number, PageInput::Search(input)));
    }

    fn asked_for(&self, operation: &str) -> usize {
        let asked = self.talks.asked.iter();
        asked.filter(|(_, its)| *its == operation).count()
    }

    /// Whatever the page of a step shows is what the computer has.
    fn check_the_step(&self, fonso: &str) {
        let Some(page) = &self.screens.step else {
            return;
        };
        let Some(output) = &page.step.output else {
            return;
        };
        let chat = self.chat_of(fonso);
        let call = page.step.call.rsplit_once("#c").expect("a call").1;
        let truth = match output.from {
            Origin::Stored => chat.output_of(call),
            Origin::Running | Origin::Screen => {
                let shell = chat.shells.iter().find(|shell| shell.call == call);
                // Nobody knows how many lines came before the first one that is held.
                shell.expect("a command").printed[output.earlier as usize..].to_owned()
            }
        };
        let truth: Vec<&str> = truth.split('\n').collect();
        for (number, line) in page.printed() {
            let there = truth
                .get((number - output.text.first) as usize)
                .unwrap_or_else(|| panic!("line {number}"));
            // The last line can still be on its way.
            assert!(
                there.starts_with(line),
                "line {number} is {line:?}, not {there:?}"
            );
            let is_last = number + 1 == output.text.first + output.text.lines;
            assert!(is_last || line == *there, "line {number} has stopped early");
        }
        if let Some(whole) = &output.text.whole {
            assert!(truth[0].starts_with(whole.as_str()));
        }
    }
}

/// The Fonso does three calls, the last of them is a command that prints and goes on.
fn working(case: u64) -> (World, String) {
    let (mut world, ids) = talking(2, 1, case);
    let ada = ids[0].clone();
    world.in_the_chat(&ada, |chat| {
        chat.person("w3");
        chat.words("w4 ");
        chat.call("a.rs");
        chat.store_step();
        chat.end_call();
        chat.call("b.rs");
        chat.store_step();
        chat.end_call();
        chat.run("make", "foreground");
        chat.prints("first line of the output, and then some more words\nand");
    });
    world.opens_the_chat(&ada);
    world.run(3 * SECOND);
    assert_eq!(world.calls_on_the_page().len(), 3, "{:?}", world.lines());
    (world, ada)
}

#[test]
fn the_chat_and_step_show_when_a_running_command_began() {
    let (mut world, _) = working(37);
    let (name, began) = world
        .screens
        .chat
        .as_ref()
        .unwrap()
        .rows
        .iter()
        .find_map(|row| match &row.says {
            Says::Call(call) if call.began != 0 => {
                Some((call.call.as_ref().unwrap().clone(), call.began))
            }
            _ => None,
        })
        .unwrap();
    world.opens_a_step(&name);
    world.run(3 * SECOND);
    assert_eq!(world.screens.step.as_ref().unwrap().step.row.began, began);
}

fn chat_batches(world: &World) -> usize {
    world.screens.chat.as_ref().expect("a chat").batches.len()
}

/// Something lies over the chat, words come meanwhile, and it's closed. The chat goes on from where it was.
#[test]
fn whatever_only_covers_a_chat_leaves_it_where_it_stands() {
    for nth in 0..4 {
        let (mut world, ada) = working(20);
        let photo = png(100, 30_000);
        world.library.has(0, "/work/a.png", photo);
        world.talks.asked.clear();
        let number = world.chat_number();
        let before = chat_batches(&world);
        match nth {
            0 => {
                let call = world.calls_on_the_page()[0].clone();
                world.opens_a_step(&call);
            }
            1 => {
                world.opens_the_search();
            }
            2 => {
                world.opens_over_the_chat(crate::library::file_at(0, "/work/a.png", None));
            }
            _ => {
                // A file that a call has returned: the step stays under it.
                let call = world.calls_on_the_page()[0].clone();
                world.opens_a_step(&call);
                world.run(SECOND);
                world.opens_over_the_chat(crate::library::file_at(0, "/work/a.png", None));
                world.run(SECOND);
                let shown = world.step_page().batches.len();
                world.comes_back_to(View::Step);
                world.run(SECOND);
                assert_eq!(world.step_page().batches.len(), shown, "it was there");
                world.on_step(OnStep::Next);
                world.run(SECOND);
                assert_eq!(world.step_page().step.place, Some((2, 3)));
            }
        }
        world.run(SECOND);
        for _ in 0..50 {
            world.in_the_chat(&ada, |chat| chat.words("w0 "));
            world.run(100);
        }
        world.comes_back_to(View::Chat);
        world.run(0);
        assert_eq!(world.chat_number(), number, "it's still the same opening");
        let page = world.screens.chat.as_ref().expect("a chat");
        let words = page.rows.iter().map(text_of).collect::<String>();
        assert!(words.matches("w0").count() >= 45, "{words}");
        let batches = &page.batches[before..];
        assert!(batches.iter().all(|batch| !batch.is_new), "nothing whole");
        assert!(batches.len() <= 5 * 4 + 6, "{} batches", batches.len());
        assert_eq!(world.asked_for("session.chat_watch"), 0, "its watch stands");
        world.run(MINUTE);
        assert!(world.talks.watched().contains(&"session.chat_watch"));
        // What was closed asks for nothing, and is gone.
        assert_eq!(world.talks.watched().len(), 1, "{nth}");
        let before = world.talks.asked.len();
        for view in [View::Step, View::Search] {
            world.comes_back_to(view);
            world.run(SECOND);
        }
        assert_eq!(world.talks.asked.len(), before);
    }
}

#[test]
fn another_page_leaves_the_chat_and_closes_what_lies_over_it() {
    let (mut world, ada) = working(21);
    let call = world.calls_on_the_page()[2].clone();
    world.opens_a_step(&call);
    world.run(SECOND);
    assert_eq!(
        world.talks.watched().len(),
        3,
        "the chat, the commands, an output"
    );
    world.show(View::Home);
    world.run(MINUTE);
    assert!(!world.talks.watched().contains(&"shells.watch"));
    assert!(!world.talks.watched().contains(&"shells.output"));
    let asked = world.talks.asked.len();
    // Taps on what the screen still shows of it.
    let batches = world.step_page().batches.len();
    world.on_step(OnStep::Next);
    world.on_step(OnStep::Copy(1));
    world.run(SECOND);
    assert_eq!(world.step_page().batches.len(), batches);
    let end = world.opens_a_step(&call);
    world.run(SECOND);
    assert_eq!(world.screens.ends[&end], End::Refused(Refused::Gone));
    assert!(world.screens.step.is_none());
    assert_eq!(world.talks.asked.len(), asked);
    // A new opening of the chat has another number, and the old one opens nothing.
    let old = world.chat_number();
    world.opens_the_chat(&ada);
    world.run(SECOND);
    let step = OpenStep { chat: old, call };
    let end = world.command(Kind::Open(OpenPage::Step(step)));
    world.run(SECOND);
    assert_eq!(world.screens.ends[&end], End::Refused(Refused::Gone));
}

#[test]
fn a_command_is_followed_to_its_end_and_the_arrows_lead_to_the_others() {
    let (mut world, ada) = working(22);
    let call = world.calls_on_the_page()[2].clone();
    let end = world.opens_a_step(&call);
    world.run(SECOND);
    assert_eq!(world.screens.ends[&end], End::Done);
    let page = world.step_page();
    assert_eq!(page.step.place, Some((3, 3)));
    assert_eq!(page.step.row.state, CallState::Runs);
    assert_eq!(page.output().from, Origin::Running);
    // Code Tools holds the newest bytes back.
    assert_eq!(page.output().text.lines, 1);
    // The line at which it stopped goes on, and the next ones come by themselves.
    world.in_the_chat(&ada, |chat| {
        chat.prints(" goes on\nand another line, and what is held back of it\n")
    });
    world.run(SECOND);
    let page = world.step_page();
    let lines: Vec<&str> = page.printed().into_iter().map(|(_, line)| line).collect();
    assert_eq!(
        lines[..2],
        [
            "first line of the output, and then some more words",
            "and goes on"
        ]
    );
    world.check_the_step(&ada);
    world.in_the_chat(&ada, |chat| {
        chat.store_step();
        chat.end_call();
    });
    world.run(5 * SECOND);
    let page = world.step_page();
    assert_eq!(
        (page.step.whole, page.output().from),
        (Whole::Here, Origin::Stored)
    );
    assert_eq!(page.printed().len(), 3, "without being asked for");
    world.check_the_step(&ada);
    world.on_step(OnStep::Before);
    world.run(SECOND);
    let page = world.step_page();
    assert_eq!((page.step.place, page.step.has_next), (Some((2, 3)), true));
    assert!(page.printed()[0].1.contains("has read"));
    world.check_the_step(&ada);
}

/// Whoever scrolls up in a running output isn't disturbed, and whoever comes back to its end finds it.
#[test]
fn lines_come_by_themselves_only_while_the_end_is_on_the_screen() {
    let (mut world, ada) = working(23);
    let call = world.calls_on_the_page()[2].clone();
    world.opens_a_step(&call);
    let print = |world: &mut World, from: usize, count: usize| {
        let lines: String = (from..from + count)
            .map(|n| format!("number {n}\n"))
            .collect();
        world.in_the_chat(&ada, |chat| chat.prints(&lines));
        world.run(SECOND);
        world.check_the_step(&ada);
    };
    print(&mut world, 0, 1_000);
    let held = |world: &World| world.step_page().printed().len();
    let newest = |world: &World| world.step_page().printed().last().expect("a line").0;
    let there = |world: &World| world.step_page().output().text.lines;
    assert_eq!(newest(&world), there(&world));
    assert!(held(&world) < 500, "only the newest have come");
    world.on_step(OnStep::Follows(false));
    let text = world.step_page().output().text.number;
    world.on_step(OnStep::Lines {
        text,
        from: RowsFrom::At(1),
    });
    world.run(SECOND);
    assert_eq!(world.step_page().printed()[0].0, 1);
    let before = held(&world);
    print(&mut world, 1_000, 500);
    assert_eq!(held(&world), before, "nothing has moved");
    assert!(
        there(&world) > 1_400,
        "but the page says how many there are"
    );
    world.on_step(OnStep::Follows(true));
    world.run(SECOND);
    assert_eq!(newest(&world), there(&world));
    print(&mut world, 1_500, 10);
    assert_eq!(newest(&world), there(&world));
    // The screen has lost the page. It comes whole, with the newest lines.
    world.core().next(Some(View::Step));
    world.run(SECOND);
    assert_eq!(newest(&world), there(&world));
    assert!(held(&world) <= 200);
    world.check_the_step(&ada);
}

#[test]
fn the_clipboard_gets_a_text_and_another_app_a_file() {
    let (mut world, ada) = working(24);
    let large: String = (0..40_000).map(|n| format!("number {n}\n")).collect();
    world.in_the_chat(&ada, |chat| {
        chat.prints(&large);
        chat.store_step();
        chat.end_call();
    });
    let call = world.calls_on_the_page()[2].clone();
    world.opens_a_step(&call);
    world.run(3 * SECOND);
    let step = world.step_page().step.clone();
    let texts = step.texts();
    let [command, output] = texts[..] else {
        panic!("{texts:?}")
    };
    world.on_step(OnStep::Copy(command.number));
    world.run(SECOND);
    let copied = world.step_page().copied.clone();
    assert!(matches!(copied, Some(Copied::Text { text, missing: 0 }) if text == "make"));
    world.on_step(OnStep::Copy(output.number));
    world.run(SECOND);
    let copied = world.step_page().copied.clone();
    assert_eq!(copied, Some(Copied::TooLarge(output.bytes)));
    // Tapped twice, one file is enough.
    world.on_step(OnStep::Share(output.number));
    world.on_step(OnStep::Share(output.number));
    world.run(SECOND);
    let CopyIs::There(path) = world.step_page().file.clone() else {
        panic!("{:?}", world.step_page().file)
    };
    assert_eq!(
        path.file_name().and_then(|name| name.to_str()),
        Some("output.txt")
    );
    let shell = &world.chat_of(&ada).shells[0];
    let written = std::fs::read_to_string(&path).expect("it's there");
    assert_eq!(written, shell.printed);
    // The next call has no file, and a text that is gone is neither copied nor shared.
    world.on_step(OnStep::Before);
    world.run(SECOND);
    assert_eq!(world.step_page().file, CopyIs::None);
    let batches = world.step_page().batches.len();
    world.on_step(OnStep::Share(output.number));
    world.on_step(OnStep::Copy(output.number));
    world.on_step(OnStep::Lines {
        text: output.number,
        from: RowsFrom::At(5),
    });
    world.run(SECOND);
    assert_eq!(world.step_page().batches.len(), batches);
    world.run(25 * HOUR);
    assert!(!path.exists(), "it's deleted after a day");
}

/// A chat of a hundred messages, and every tenth one names a harbour.
fn with_a_harbour(case: u64) -> (World, String) {
    let (mut world, ids) = talking(2, 1, case);
    let ada = ids[0].clone();
    world.in_the_chat(&ada, |chat| {
        let mut nth = 0;
        chat.fill(100, || {
            nth += 1;
            match nth % 10 {
                0 => format!("the harbour of w{}", 1_000 + nth),
                _ => format!("w{}", 1_000 + nth),
            }
        });
    });
    world.opens_the_chat(&ada);
    world.run(3 * SECOND);
    (world, ada)
}

#[test]
fn a_hit_opens_the_chat_there_and_the_search_waits_under_it() {
    let (mut world, _) = with_a_harbour(25);
    let end = world.opens_the_search();
    world.run(SECOND);
    assert_eq!(world.screens.ends[&end], End::Done);
    assert_eq!(world.search().state, Finding::Nothing);
    world.on_search(OnSearch::Types("harbour".into()));
    world.run(SECOND);
    assert_eq!(world.search().state, Finding::Found);
    assert!(world.search().has_more);
    // The search has to say who runs the chat, and nobody has told the phone before.
    assert_eq!(world.asked_for("agent.session_for_harness"), 1);
    world.on_search(OnSearch::More);
    world.run(SECOND);
    let hits = world.search().hits.clone();
    assert_eq!(hits.len(), 6, "the next ones come below");
    let asked = world.talks.asked.len();
    let batches = world.search().batches;
    let hit = hits.last().expect("a hit").clone();
    let number = world.chat_number();
    world.on_search(OnSearch::GoTo(hit.message.clone()));
    world.run(3 * SECOND);
    let page = world.screens.chat.as_ref().expect("a chat");
    assert_eq!((page.number, page.facts.looking), (number, Looking::No));
    let words = hit.words.split_whitespace().last().expect("a word");
    assert!(world.lines().iter().any(|line| line.contains(words)));
    // A step lies over the chat, and the search is still under both.
    world.comes_back_to(View::Search);
    world.run(MINUTE);
    assert_eq!(world.search().hits, hits);
    assert_eq!(world.search().batches, batches, "as it was");
    // Only the chat has asked, for what stands around the hit.
    let asked = world.talks.asked[asked..].iter();
    let others = asked.filter(|(_, its)| !its.starts_with("session."));
    assert_eq!(others.count(), 0);
    world.on_search(OnSearch::More);
    world.run(SECOND);
    assert_eq!(world.search().hits.len(), 9);
}

/// What ends a search: another page, the chat's end after a hit, and that it's closed. From then on it does nothing.
#[test]
fn a_search_ends_when_it_is_closed_and_when_the_person_goes_on_from_a_hit() {
    for nth in 0..3 {
        let (mut world, _) = with_a_harbour(26);
        world.opens_the_search();
        world.run(SECOND);
        world.on_search(OnSearch::Types("harbour".into()));
        world.run(SECOND);
        let hit = world.search().hits[1].message.clone();
        match nth {
            0 => world.comes_back_to(View::Chat),
            1 => {
                world.on_search(OnSearch::GoTo(hit));
                world.run(SECOND);
                world.does_in_the_chat(OnChat::ToEnd);
            }
            _ => {
                world.on_search(OnSearch::GoTo(hit));
                world.run(SECOND);
                world.comes_back_to(View::Search);
                world.run(SECOND);
                world.comes_back_to(View::Chat);
            }
        }
        world.run(SECOND);
        let (batches, asked) = (world.search().batches, world.asked_for("context.search"));
        let number = world.search().number;
        world.command(Kind::Show(View::Search));
        for input in [OnSearch::Types("w1001".into()), OnSearch::More] {
            world.command(Kind::OnPage(number, PageInput::Search(input)));
        }
        world.run(MINUTE);
        assert_eq!(world.search().batches, batches, "{nth}");
        assert_eq!(world.asked_for("context.search"), asked, "{nth}");
    }
}

/// The Fonso goes to the other computer while the search lies under a hit. Its hits stay, and the next ones come from there.
#[test]
fn a_search_under_a_hit_goes_along_with_its_chat() {
    let (mut world, ada) = with_a_harbour(27);
    world.opens_the_search();
    world.run(SECOND);
    world.on_search(OnSearch::Types("harbour".into()));
    world.run(SECOND);
    let hits = world.search().hits.clone();
    world.on_search(OnSearch::GoTo(hits[0].message.clone()));
    world.run(SECOND);
    world.change_truth(|truth| {
        let fonso = truth.fonsos.get_mut(&ada).expect("it stays");
        (fonso.at, fonso.epoch) = (1, fonso.epoch + 1);
    });
    world.run(10 * SECOND);
    let asked = world.asked_for("context.search");
    world.comes_back_to(View::Search);
    world.run(SECOND);
    assert_eq!(world.search().hits, hits);
    assert_eq!(world.asked_for("context.search"), asked);
    // Magic Context doesn't know the page of hits any more there. It begins once from the start, which has nothing new.
    world.on_search(OnSearch::More);
    world.run(2 * SECOND);
    assert_eq!(world.search().state, Finding::Found);
    assert_eq!(world.search().hits, hits);
    world.on_search(OnSearch::More);
    world.run(2 * SECOND);
    assert!(world.search().hits.len() > hits.len());
}

/// A photo of the person and a file of another kind. Nobody but the row says what they are.
#[test]
fn a_tap_on_a_file_of_a_row_opens_it_where_the_chat_is_now() {
    let (mut world, ids) = talking(2, 1, 28);
    let ada = ids[0].as_str();
    let photo = world.library.has_media(png(100, 30_000));
    let notes = world.library.has_media(b"a few words\n".to_vec());
    world.in_the_chat(ada, |chat| {
        chat.person("w3");
        let stored = chat.messages.last_mut().expect("the message");
        let parts = stored["parts"].as_array_mut().expect("parts");
        for (nth, (sha256, mime)) in [(&photo, "image/png"), (&notes, "text/plain")]
            .into_iter()
            .enumerate()
        {
            parts.push(json!({
                "type": "file", "mime": mime, "sha256": sha256, "bytes": 7, "partIndex": nth + 1,
                "partKey": (nth + 1).to_string(),
            }));
        }
    });
    world.opens_the_chat(ada);
    world.run(3 * SECOND);
    let files = |world: &World| {
        let page = world.screens.chat.as_ref().expect("a chat");
        let mut files = page.rows.iter().filter_map(|row| match &row.says {
            Says::Person(person) if !person.files.is_empty() => Some(person.files.clone()),
            _ => None,
        });
        files.next().expect("a message with files")
    };
    let tapped = files(&world);
    assert_eq!(tapped.len(), 2);
    for (at, file, sum) in [(0, &tapped[0], &photo), (1, &tapped[1], &notes)] {
        let document = OpenDocument::InChat {
            page: world.chat_number(),
            file: file.opens.clone().expect("a tap opens it"),
        };
        let end = world.opens_over_the_chat(document);
        world.run(5 * SECOND);
        assert_eq!(world.screens.ends[&end], End::Done);
        assert_eq!(world.shown_bytes(), world.library.media[sum]);
        assert_eq!(world.library.last_asked, Some(at));
        world.comes_back_to(View::Chat);
        world.run(SECOND);
        // The row is the same after the Fonso has gone to the other computer.
        world.change_truth(|truth| {
            let fonso = truth.fonsos.get_mut(ada).expect("it stays");
            (fonso.at, fonso.epoch) = (1, fonso.epoch + 1);
        });
        world.run(10 * SECOND);
    }
    // On a page that is gone it's nothing.
    let page = world.chat_number();
    let file = tapped[0].opens.clone().expect("a tap opens it");
    world.show(View::Home);
    world.run(SECOND);
    let end = world.command(Kind::Open(OpenPage::Document(OpenDocument::InChat {
        page,
        file,
    })));
    world.run(SECOND);
    assert_eq!(world.screens.ends[&end], End::Refused(Refused::Gone));
}

/// Nothing is asked for in the back, and in front everything goes on from where it was.
#[test]
fn in_the_back_a_covered_chat_and_its_step_ask_for_nothing_and_go_on_in_front() {
    let (mut world, ada) = working(29);
    let call = world.calls_on_the_page()[2].clone();
    world.opens_a_step(&call);
    world.run(SECOND);
    let (number, step) = (world.chat_number(), world.step_page().number);
    world.go_back();
    world.settle();
    assert_eq!(world.talks.watched(), Vec::<&str>::new());
    let asked = world.talks.asked.len();
    world.in_the_chat(&ada, |chat| {
        chat.words("w5 ");
        chat.prints(" goes on\nwhile nobody looks, with so many words that some come\n");
    });
    world.run(10 * MINUTE);
    assert_eq!(world.talks.asked.len(), asked);
    let batches = world.step_page().batches.len();
    world.go_front();
    world.run(5 * SECOND);
    assert_eq!(world.step_page().number, step);
    assert!(world.step_page().batches.len() > batches);
    assert_eq!(world.step_page().printed()[1].1, "and goes on");
    world.check_the_step(&ada);
    world.comes_back_to(View::Chat);
    world.run(0);
    assert_eq!(world.chat_number(), number);
    let page = world.screens.chat.as_ref().expect("a chat");
    assert!(page.rows.iter().any(|row| text_of(row).contains("w5")));
    assert!(page.batches[1..].iter().all(|batch| !batch.is_new));
}

/// The new core knows nothing of a step or a search. Kotlin begins with the chat, as `goes_on_in_a_new_core` does.
#[test]
fn a_step_and_a_search_end_with_their_core() {
    let (mut world, ada) = working(30);
    let call = world.calls_on_the_page()[2].clone();
    world.opens_a_step(&call);
    world.run(SECOND);
    let (chat, step) = (world.chat_number(), world.step_page().number);
    let batches = world.step_page().batches.len();
    ends_and_opens(&mut world);
    world.command(Kind::OnPage(step, PageInput::Step(OnStep::Next)));
    let opens = OpenStep { chat, call };
    let end = world.command(Kind::Open(OpenPage::Step(opens)));
    world.run(MINUTE);
    assert_eq!(world.screens.ends[&end], End::Refused(Refused::Gone));
    assert_eq!(world.step_page().batches.len(), batches);
    world.opens_the_chat(&ada);
    world.run(SECOND);
    assert_eq!(world.calls_on_the_page().len(), 3);
}

/// The photo of the person, a picture that the Fonso has sent, and one that a call has returned. Each stands small in its place as
/// soon as its row is near, and a tap opens it whole.
#[test]
fn small_pictures_come_for_the_rows_that_are_near() {
    let (mut world, ids) = talking(2, 1, 34);
    let ada = ids[0].as_str();
    let photo = world.library.has_media(png(1_000, 300_000));
    let returned = world.library.has_media(png(1_000, 200_000));
    world.library.has_artifact(
        0,
        "art_0123456789abcdef",
        Some("image/png"),
        png(1_000, 100_000),
    );
    world.in_the_chat(ada, |chat| {
        chat.person("w3");
        let stored = chat.messages.last_mut().expect("the message");
        let parts = stored["parts"].as_array_mut().expect("parts");
        parts.push(json!({
            "type": "file", "mime": "image/png", "sha256": photo, "bytes": 7, "width": 1_000, "height": 100,
            "partIndex": 1, "partKey": "1",
        }));
        chat.message(
            "assistant",
            json!([{
                "type": "message", "text": "w4", "partIndex": 0, "partKey": "0",
                "media": [{"kind": "image", "artifact": "art_0123456789abcdef", "mime": "image/png", "title": "A map"}],
            }]),
        );
        chat.words("w5 ");
        let call = chat.call("a.png");
        chat.returns.insert(
            call.rsplit(':').next().expect("its id").to_owned(),
            json!([{"type": "file", "mime": "image/png", "sha256": returned, "width": 640, "height": 160}]),
        );
        chat.rest();
    });
    world.opens_the_chat(ada);
    world.run(3 * SECOND);
    let media = |world: &World| world.library.calls.get("session.media").copied();
    assert_eq!(media(&world), None, "nobody has said what is near");
    let page = world.screens.chat.as_ref().expect("a chat");
    let row = |is_it: &dyn Fn(&Says) -> bool| {
        let mut rows = page.rows.iter();
        rows.find(|row| is_it(&row.says))
            .expect("a row")
            .key
            .clone()
    };
    let person = row(&|says| matches!(says, Says::Person(person) if !person.files.is_empty()));
    let sent = row(&|says| matches!(says, Says::Pictures(_)));
    let words = page.rows[0].key.clone();
    world.does_in_the_chat(OnChat::Near {
        on_screen: vec![words, person.clone()],
        beside: vec![sent.clone()],
    });
    world.run(3 * SECOND);
    let look = |world: &World, row: &phone_chat::Key| {
        let page = world.screens.chat.as_ref().expect("a chat");
        let [picture] = &page.pictures[row][..] else {
            panic!("{:?}", page.pictures)
        };
        assert!(
            matches!(picture.small.shows, Shows::Picture(_)),
            "{picture:?} after {:?}",
            world.library.calls
        );
        picture.clone()
    };
    look(&world, &person);
    let map = look(&world, &sent);
    assert_eq!(
        world.screens.chat.as_ref().expect("a chat").pictures.len(),
        2
    );
    assert_eq!(media(&world), Some(2), "one small one for each");
    // A step over the chat asks for its own, and nothing is asked for twice.
    let call = world.calls_on_the_page()[0].clone();
    world.opens_a_step(&call);
    world.run(3 * SECOND);
    let [picture] = &world.step_page().pictures[..] else {
        panic!("{:?}", world.step_page().pictures)
    };
    assert!(matches!(picture.small.shows, Shows::Picture(_)));
    assert_eq!(media(&world), Some(3));
    let whole = picture.opens.clone();
    world.opens_over_the_chat(OpenDocument::Named(Box::new(whole)));
    world.run(3 * SECOND);
    assert_eq!(world.shown_bytes(), world.library.media[&returned]);
    world.comes_back_to(View::Step);
    world.comes_back_to(View::Chat);
    world.run(SECOND);
    let asked = media(&world);
    world.opens_over_the_chat(OpenDocument::Named(Box::new(map.opens)));
    world.run(3 * SECOND);
    assert_eq!(world.shown_bytes().len(), 100_000);
    world.comes_back_to(View::Chat);
    world.run(SECOND);
    assert_eq!(media(&world), asked);
    // The screen has lost the page. It comes whole, and its pictures behind it, without a question.
    let pictures = |world: &mut World| {
        let page = world.screens.chat.as_mut().expect("a chat");
        std::mem::take(&mut page.pictures)
    };
    let before = pictures(&mut world);
    world.core().next(Some(View::Chat));
    world.run(SECOND);
    assert_eq!(pictures(&mut world), before);
    // The Fonso goes to the other computer. What is on the phone stays there, and a tap goes to the new place.
    world.change_truth(|truth| {
        let fonso = truth.fonsos.get_mut(ada).expect("it stays");
        (fonso.at, fonso.epoch) = (1, fonso.epoch + 1);
    });
    world.run(10 * SECOND);
    let after = pictures(&mut world);
    let opens = format!("{:?}", after[&person][0].opens);
    assert!(opens.contains(&*key_of(1)), "{opens}");
    // Once the chat is left, nothing of it is asked for.
    world.show(View::Home);
    world.run(MINUTE);
    assert_eq!(world.core().work_of_the_documents().open_calls, 0);
}

/* ------------------------------------------------------------------ what it costs */

/// 4 MB of output are opened and scrolled to their end. Each line crosses once, never more than a window at a time, and Rust
/// holds the text once.
#[test]
fn four_megabytes_cross_in_windows() {
    let (mut world, ada) = working(31);
    let line = "0123456789 abcdefghij 0123456789 abcdefghij";
    let text: String = (0..90_000).map(|n| format!("{n} {line}\n")).collect();
    assert!(text.len() > 4 << 20);
    world.in_the_chat(&ada, |chat| {
        chat.prints(&text);
        chat.store_step();
        chat.end_call();
    });
    world.run(SECOND);
    let call = world.calls_on_the_page()[2].clone();
    world.opens_a_step(&call);
    world.run(5 * SECOND);
    let page = world.step_page();
    assert_eq!(page.step.whole, Whole::Here);
    let first: usize = page.batches.iter().sum();
    let output = page.output().text.clone();
    let (number, lines) = (output.number, output.lines);
    let held = world.core().held_for_the_step();
    let facts = format!("{:?}", world.step_page().step).len();
    loop {
        let last = world.step_page().printed().last().map_or(0, |line| line.0);
        if last == lines {
            break;
        }
        world.on_step(OnStep::Lines {
            text: number,
            from: RowsFrom::At(last + 1),
        });
        world.run(10);
    }
    let page = world.step_page();
    let bytes: usize = page.batches.iter().sum();
    println!(
        "4 MB: {} bytes in {lines} lines. Opened with {first} bytes, scrolled to its end with {bytes} in {} batches, the \
         largest {}. The facts beside them have {facts}. Rust holds {held}",
        output.bytes,
        page.batches.len(),
        page.batches.iter().max().expect("a batch"),
    );
    assert_eq!(page.printed().len() as u64, lines);
    assert!(bytes as u64 <= output.bytes + 64 * 1024, "each line once");
    assert!(first <= 128 * 1024 && facts < 3_000);
    assert!(held as u64 <= output.bytes + 1_000);
    world.check_the_step(&ada);
}

#[test]
fn a_thousand_lines_a_second_are_four_batches_a_second() {
    let (mut world, ada) = working(32);
    let call = world.calls_on_the_page()[2].clone();
    world.opens_a_step(&call);
    world.run(3 * SECOND);
    let before = world.step_page().batches.len();
    let chat = chat_batches(&world);
    for tenth in 0..600 {
        let lines: String = (0..100)
            .map(|n| format!("line {tenth} {n} of a command that prints a lot\n"))
            .collect();
        world.in_the_chat(&ada, |chat| chat.prints(&lines));
        world.run(100);
    }
    let held = world.core().held_for_the_step();
    let page = world.step_page();
    let batches = &page.batches[before..];
    let bytes: usize = batches.iter().sum();
    println!(
        "a thousand lines a second for a minute: {} batches with {bytes} bytes, the largest {}, and {held} bytes held",
        batches.len(),
        batches.iter().max().expect("a batch"),
    );
    assert!((220..=241).contains(&batches.len()), "{}", batches.len());
    assert!(held < 260 * 1024);
    assert!(chat_batches(&world) <= chat + 1, "the chat has nothing new");
    world.check_the_step(&ada);
    // Nothing more is printed, and nothing more is drawn.
    world.run(SECOND);
    let (rests, asked) = (world.step_page().batches.len(), world.talks.asked.len());
    world.run(HOUR);
    assert_eq!(world.step_page().batches.len(), rests);
    assert_eq!(world.talks.asked.len(), asked);
}

#[test]
fn ten_searches_typed_quickly_are_one_question() {
    let (mut world, _) = with_a_harbour(33);
    world.opens_the_search();
    world.run(SECOND);
    let asked = world.talks.asked.len();
    for words in [
        "h",
        "ha",
        "har",
        "harb",
        "harbo",
        "harbou",
        "harbour",
        "harbour ",
        "harbour o",
        "harbour of",
    ] {
        world.on_search(OnSearch::Types(words.into()));
        world.run(120);
    }
    world.run(2 * SECOND);
    assert_eq!(world.search().state, Finding::Found);
    let calls: Vec<&str> = (world.talks.asked[asked..].iter())
        .map(|its| its.1)
        .collect();
    println!(
        "ten searches typed quickly: {calls:?}, in {} batches",
        world.search().batches
    );
    assert_eq!(calls, ["context.search"]);
}

/* ------------------------------------------------------------------ whatever happens */

/// What the person does over the chat that is open, and what its commands do.
fn over_the_chat(world: &mut World, random: &mut Random, seen: &mut BTreeSet<&'static str>) {
    if !world.front && world.has_a_core() && random.once_in(4) {
        world.go_front();
    }
    let Some(fonso) = world.fonso_of_the_chat() else {
        let fonso = world.truth.fonsos.keys().next().cloned();
        if let Some(fonso) = fonso.filter(|_| world.has_a_core()) {
            world.opens_the_chat(&fonso);
        }
        return;
    };
    let has_screen = world.has_a_core() && world.screens.chat.is_some();
    let word = 1 + random.below(world.last_word() as usize + 1) as u64;
    let what = random.below(34);
    world.trace(&format!("OVER {what} at {:?}", world.view));
    match what {
        0..=6 => {
            let printed = format!("p{word} ñ and what is held back of these words\nhalf a");
            let printed = printed.repeat(1 + random.below(3));
            world.in_the_chat(&fonso, |chat| chat.prints(&printed));
        }
        7 => {
            let much = format!("p{word} ñ and more\n").repeat(9_000);
            world.in_the_chat(&fonso, |chat| chat.prints(&much));
        }
        8..=10 => {
            let kind = ["foreground", "background"][random.below(2)];
            world.in_the_chat(&fonso, |chat| {
                if !chat.busy {
                    chat.person("Build it.");
                    chat.words("I run it. ");
                }
                chat.run("make", kind);
            });
        }
        11 => {
            world.in_the_chat(&fonso, Chat::ends_behind);
        }
        12 => {
            world.in_the_chat(&fonso, |chat| {
                chat.end_call();
            });
        }
        13 => world.tools_restart(&fonso),
        _ if !has_screen => {}
        14..=18 => {
            let calls = world.calls_on_the_page();
            if !calls.is_empty() && world.view == View::Chat {
                let call = random.one_of(&calls);
                world.opens_a_step(&call);
            }
        }
        19 | 20 if world.view == View::Chat => {
            world.opens_the_search();
        }
        21 | 22 if world.view == View::Search && world.screens.search.is_some() => {
            // Most often it's a word that is there.
            let words = world.words_in_the_chat(&fonso);
            let word = match words.is_empty() || random.once_in(4) {
                true => word,
                false => random.one_of(&words),
            };
            world.on_search(OnSearch::Types(format!("w{word}")));
            world.run(2 * SECOND);
        }
        23 | 24 if world.view == View::Search && world.screens.search.is_some() => {
            let hit = world.search().hits.last().map(|hit| hit.message.clone());
            match hit {
                Some(hit) => {
                    seen.insert("a hit that was tapped");
                    world.on_search(OnSearch::GoTo(hit));
                }
                None => world.on_search(OnSearch::Again),
            }
        }
        25 if world.view == View::Chat => world.comes_back_to(View::Search),
        26 if world.view == View::Search && world.screens.search.is_some() => {
            world.on_search(OnSearch::More);
        }
        29 | 30 => {
            let page = world.screens.chat.as_ref().expect("a chat");
            let keys: Vec<_> = page.rows.iter().map(|row| row.key.clone()).collect();
            let on_screen = keys.iter().rev().take(5).cloned().collect();
            let beside = keys.iter().rev().skip(5).take(10).cloned().collect();
            world.does_in_the_chat(OnChat::Near { on_screen, beside });
        }
        27 | 28 if matches!(world.view, View::Step | View::Search) => {
            world.comes_back_to(View::Chat);
        }
        _ if world.view == View::Step && world.screens.step.is_some() => {
            let page = world.step_page();
            let texts = page.step.texts();
            let text = texts.last().map_or(0, |text| text.number);
            let line = 1 + random.below(3_000) as u64;
            let input = match random.below(9) {
                0..=2 => OnStep::Next,
                3 => OnStep::Before,
                4 => OnStep::Again,
                5 => OnStep::Follows(random.once_in(2)),
                6 => OnStep::Copy(text),
                7 => OnStep::Share(text),
                _ => OnStep::Lines {
                    text,
                    from: if random.once_in(2) {
                        RowsFrom::At(line)
                    } else {
                        RowsFrom::Before(line)
                    },
                },
            };
            world.on_step(input);
        }
        _ => {}
    }
}

fn looks_around(world: &World, seen: &mut BTreeSet<&'static str>) {
    if world.view == View::Step
        && let Some(page) = &world.screens.step
    {
        let from = page.step.output.as_ref().map(|output| output.from);
        for (what, is_so) in [
            ("an output that is printed", from == Some(Origin::Running)),
            ("a stored output", from == Some(Origin::Stored)),
            (
                "a command in the background",
                page.step.row.state == CallState::RunsBehind,
            ),
            (
                "a call that failed to come",
                page.step.whole == Whole::Failed,
            ),
            ("a text for the clipboard", page.copied.is_some()),
            ("a file", matches!(page.file, CopyIs::There(_))),
        ] {
            if is_so {
                seen.insert(what);
            }
        }
    }
    if world.view == View::Search
        && let Some(page) = &world.screens.search
    {
        match page.state {
            Finding::Found if !page.hits.is_empty() => {
                seen.insert("hits");
            }
            Finding::Failed => {
                seen.insert("a search that failed");
            }
            _ => {}
        }
    }
}

/// Everything has been said, so nobody watches or asks for a page that isn't open, and nobody at all in the back.
fn check_what_is_asked(world: &World) {
    if !world.has_a_core() || world.is_slow || world.is_stopped() {
        return;
    }
    let watched = world.talks.watched();
    let tools = watched.iter().filter(|its| its.starts_with("shells."));
    let most = if world.front && world.view == View::Step {
        2
    } else {
        0
    };
    assert!(
        tools.count() <= most,
        "{watched:?} while {:?} is shown",
        world.view
    );
}

/// The rows of the page as text, without the name of each. What is still in the outbox isn't the chat's: a message that nobody can
/// settle any more, see `ends_well`, shows on a phone that has been switched on just now.
fn rows(world: &World) -> Vec<String> {
    let page = world.screens.chat.as_ref().expect("a chat");
    let rows = page.rows.iter();
    let rows = rows.filter(|row| !matches!(row.says, Says::Own(_)));
    rows.map(|row| match &row.says {
        Says::Call(call) => format!("{} {} {:?}", call.title, call.detail, call.state),
        Says::Stretch(stretch) => format!("{:?}", stretch.done),
        _ => text_of(row),
    })
    .collect()
}

/// Commands run and print, the person goes from step to step, searches and opens hits, while chats move and are written anew, the
/// network breaks and the app ends. What is shown is always what a computer has, and in the end the chats are what they are for a
/// phone that has done nothing of it.
#[test]
fn whatever_lies_over_a_chat_is_true_and_the_chat_does_not_notice() {
    let seen = Mutex::new(BTreeMap::<&str, u32>::new());
    cases(
        "whatever_lies_over_a_chat_is_true_and_the_chat_does_not_notice",
        60,
        |case| {
            let mut here = BTreeSet::new();
            // By itself, so that the world does the same whatever the person looks at.
            let mut random = Random::new(case + 5_000_000);
            let (mut world, ids) = talking(2, 2, case);
            world.opens_the_chat(&ids[0]);
            for _ in 0..220 {
                if random.once_in(3) {
                    something(&mut world, &ids);
                } else {
                    over_the_chat(&mut world, &mut random, &mut here);
                }
                let span: Millis = match random.below(6) {
                    0 => 0,
                    1..5 => random.between(0, 2 * SECOND),
                    _ => random.between(0, MINUTE),
                };
                world.run(span);
                world.settles_what_was_deleted();
                world.check_the_chat();
                if let Some(fonso) = world.fonso_of_the_chat()
                    && world.view == View::Step
                {
                    world.check_the_step(&fonso);
                }
                check_what_is_asked(&world);
                looks_around(&world, &mut here);
            }
            ends_well(&mut world, &ids);
            // At rest nobody asks for anything.
            world.run(2 * MINUTE);
            assert_eq!(world.talks.waiting(), 0);
            assert_eq!(world.talks.watched(), ["session.chat_watch"; 2]);
            let asked = world.talks.asked.len();
            world.run(HOUR);
            assert_eq!(world.talks.asked.len(), asked);
            // The rows of a phone that has only now been switched on.
            let last = ids[1].clone();
            reads_the_whole_chat(&mut world);
            let page = rows(&world);
            world.show(View::Home);
            world.end_core();
            world.forgets_all_chats();
            world.screens.chat = None;
            world.go_front_unopened();
            world.open();
            world.run(10 * SECOND);
            world.opens_the_chat(&last);
            world.run(10 * SECOND);
            reads_the_whole_chat(&mut world);
            assert_eq!(rows(&world), page);
            let mut seen = seen.lock().expect("nobody panics with it");
            for what in here {
                *seen.entry(what).or_default() += 1;
            }
        },
    );
    let seen = seen.into_inner().expect("nobody panics with it");
    println!("{seen:#?}");
    if std::env::var_os("PHONE_CORE_CASE").is_none() {
        assert_eq!(seen.len(), 9, "not everything has come up: {seen:?}");
    }
}
