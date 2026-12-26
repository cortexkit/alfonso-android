//! Words for chats of any length, made from a small stock and a number. No two of them are the same: a phone remembers how it has
//! laid out a text, and a chat that repeats itself would only show how quickly that is found again.

/// Sixteen replies of an invented harbour walk. Together they have all that is hard to lay out: long lines of code, a wide table, nested
/// lists, flags, Arabic, words without a space and many links.
const REPLIES: [&str; 16] = [
    include_str!("stock/00.md"),
    include_str!("stock/01.md"),
    include_str!("stock/02.md"),
    include_str!("stock/03.md"),
    include_str!("stock/04.md"),
    include_str!("stock/05.md"),
    include_str!("stock/06.md"),
    include_str!("stock/07.md"),
    include_str!("stock/08.md"),
    include_str!("stock/09.md"),
    include_str!("stock/10.md"),
    include_str!("stock/11.md"),
    include_str!("stock/12.md"),
    include_str!("stock/13.md"),
    include_str!("stock/14.md"),
    include_str!("stock/15.md"),
];

const QUESTIONS: [&str; 7] = [
    "Review the next harbour preview and keep the labels clear.",
    "What should we tell people about the tide and the steep part?",
    "Use the east entrance. The gate beside the visitor centre is the easiest one to find.",
    "Good. Keep the timings approximate, and add something about what to bring. Somebody asked whether dogs may come along, and \
     whether the lighthouse is open that day. If you don’t know, say so in the note instead of guessing.",
    "And in Turkish? “Doğu girişi” is right, isn’t it?",
    "👍🏽",
    "Can you help me get the harbour walk notes ready to share?",
];

const THOUGHTS: [&str; 3] = [
    "Compare contrast around the lighthouse.",
    "The note and the table give different times for the lookout. The table was measured, so the note has to follow it. \
     I should also look at the lower path, because its remark depends on the board at the entrance.",
    "The person asked for something short. Leave out the history of the breakwater.",
];

const NOTICES: [&str; 3] = [
    "The check came back clear.",
    "The preview is ready.",
    "Reminder: the printer wants the file by Thursday.",
];

const COMMANDS: [&str; 4] = [
    "Run the harbour checks",
    "Count the steps in the notes",
    "Compare the route and draft",
    "Measure the label contrast",
];

const FILES: [&str; 5] = ["route", "draft", "signs", "palette", "message-morning"];

/// Numbers that look like chance and are the same in every run.
fn chance(number: u64, salt: u64) -> u64 {
    let mut mixed = (number.wrapping_mul(8_191))
        .wrapping_add(salt)
        .wrapping_mul(0x9E37_79B9_7F4A_7C15);
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    mixed ^ (mixed >> 31)
}

/// More than any chat has messages, so that no number comes twice.
const A_CHAT: u64 = 100_000;

/// The words of one message. `whose` is the number of the chat, because two chats don't say the same either.
#[derive(Clone, Copy)]
pub(super) struct Texts {
    pub whose: u64,
    pub message: u64,
}

impl Texts {
    fn number(self) -> u64 {
        self.whose * A_CHAT + self.message
    }

    fn pick(self, stock: &[&str], salt: u64) -> String {
        let at = chance(self.number(), salt) % stock.len() as u64;
        own(stock[at as usize], self.number())
    }

    pub fn question(self) -> String {
        self.pick(&QUESTIONS, 1)
    }

    pub fn thought(self) -> String {
        self.pick(&THOUGHTS, 2)
    }

    pub fn notice(self) -> String {
        self.pick(&NOTICES, 3)
    }

    pub fn command(self) -> String {
        self.pick(&COMMANDS, 4)
    }

    pub fn file(self) -> String {
        let at = chance(self.number(), 5) % FILES.len() as u64;
        format!("{}-{}.md", FILES[at as usize], self.number())
    }

    pub fn comment(self) -> String {
        own("I’ll check the current preview.", self.number())
    }

    /// The `nth` reply of the chat. Every sixteen of them have each text of the stock once.
    pub fn reply(self, nth: u64) -> String {
        // Seven has no factor in common with sixteen, so each text comes once.
        let round = nth / 16;
        let at = (nth % 16 * 7 + round * 5) % 16;
        own(REPLIES[at as usize], self.number())
    }
}

/// The text with a number of its own in each of its lines, so that not even a paragraph or a line of code comes twice.
pub(super) fn own(text: &str, number: u64) -> String {
    let mut out = String::with_capacity(text.len() + 256);
    let mut in_code = None;
    for (nth, line) in text.trim_end().lines().enumerate() {
        if nth > 0 {
            out.push('\n');
        }
        let number = number * 100 + nth as u64;
        if let Some(language) = line.trim_start().strip_prefix("```") {
            in_code = match in_code {
                None => Some(language),
                Some(_) => None,
            };
            out.push_str(line);
        } else if line.trim().is_empty() || line.starts_with("|---") {
            out.push_str(line);
        } else if let Some(language) = in_code {
            let sign = if language == "python" { '#' } else { '/' };
            out.push_str(&format!("{line}  {sign} {number}"));
        } else if let Some(row) = line.strip_suffix('|') {
            out.push_str(&format!("{row}{number} |"));
        } else {
            let words = line.trim_end_matches(['.', ':', '?', '!']);
            out.push_str(&format!("{words} ({number}){}", &line[words.len()..]));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn no_line_comes_twice() {
        let mut seen = HashSet::new();
        for message in 1..=2_000 {
            let texts = Texts { whose: 1, message };
            for text in [texts.reply(message), texts.thought()] {
                for line in text.lines() {
                    let is_only_form = line.trim().is_empty()
                        || line.starts_with("|---")
                        || line.trim_start().starts_with("```");
                    assert!(is_only_form || seen.insert(line.to_owned()), "{line}");
                }
            }
        }
    }

    #[test]
    fn a_table_code_and_a_sentence_stay_what_they_are() {
        assert_eq!(own("Close the gate.", 7), "Close the gate (700).");
        assert_eq!(own("| a | b |\n|---|---|", 7), "| a | b 700 |\n|---|---|");
        assert_eq!(
            own("```python\nx = 1\n```", 7),
            "```python\nx = 1  # 701\n```"
        );
    }

    #[test]
    fn sixteen_replies_have_every_text_once() {
        for round in 0..4 {
            let all: HashSet<u64> = (0..16).map(|nth| (nth * 7 + round * 5) % 16).collect();
            assert_eq!(all.len(), 16);
        }
    }
}
