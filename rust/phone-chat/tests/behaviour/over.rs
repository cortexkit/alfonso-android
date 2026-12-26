//! The screens over the chat: the sheet of a step and the search, made only from what they fetch.

use phone_chat::fakes::Chat;
use phone_chat::{Chats, Now, Origin, Search, Step, StepLine, StepLines, TextId};

#[derive(Default)]
pub struct Over {
    pub step: Option<Step>,
    /// The text of its output when the sheet was drawn. The next chunk of a long one can change what the chats have, long before
    /// the sheet is drawn again.
    output: Option<String>,
    /// When the sheet was drawn, each time.
    pub drawn: Vec<i64>,
    pub search: Option<Search>,
}

impl Over {
    pub fn fetch(&mut self, chats: &mut Chats, now: Now) {
        if let Some(step) = chats.step() {
            self.output = chats.step_text(TextId::Output).map(str::to_owned);
            self.step = Some(step);
            self.drawn.push(now.display);
        }
        if !chats.is_step_open() {
            self.step = None;
        }
        self.search = chats.search().or(self.search.take());
        assert!(!chats.has_news_behind(), "it never has all");
    }

    /// The output on the sheet is what the computer has of this call.
    pub fn check_output(&self, chat: &Chat, call: &str) {
        let step = self.step.as_ref().expect("a step is open");
        let output = step.output.as_ref().expect("it has an output");
        let shown = self.output.as_deref().expect("and its text");
        if output.from == Origin::Stored {
            assert_eq!(shown, chat.output_of(call));
        } else {
            let shell = chat.shells.iter().find(|shell| shell.call == call);
            let there = &shell.expect("a command").printed[output.earlier as usize..];
            assert!(there.starts_with(shown), "{shown:?} isn't what was printed");
        }
    }
}

/// Every line of a text, fetched window by window, as a person scrolls. Checks what holds for each window.
pub fn all_lines(chats: &Chats, id: TextId) -> Vec<StepLine> {
    let mut all: Vec<StepLine> = Vec::new();
    let mut next = 0;
    loop {
        let window = chats.step_lines(id, next).expect("a text");
        check(&window);
        assert_eq!(window.more_before, !all.is_empty());
        all.extend(window.lines);
        if !window.more_behind {
            return all;
        }
        next = all.last().unwrap().number + 1;
    }
}

pub fn check(window: &StepLines) {
    assert!(window.lines.len() <= 200);
    let bytes: usize = window.lines.iter().map(|line| line.text.len()).sum();
    assert!(bytes <= 64 * 1024);
    assert!(
        window
            .lines
            .windows(2)
            .all(|two| two[0].number + 1 == two[1].number)
    );
}

/// The text of the lines, as it was before it was cut into them.
pub fn joined(lines: &[StepLine]) -> String {
    lines
        .iter()
        .map(|line| format!("{}\n", line.text))
        .collect()
}
