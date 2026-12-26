//! Replies that arrive while somebody watches. The moments of `quick`, `tools` and `long` are those of the iPhone app's own playback, to the
//! millisecond, so that both apps can be compared. They count from the moment in which the person sends.

use phone_core::Millis;

use super::texts::own;

/// Which reply is played.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Script {
    /// One short reply of a few pieces.
    Quick,
    /// Thinking, three tool calls with words between them, then a reply.
    Tools,
    /// A reply of several screens within three seconds.
    Long,
    /// A paragraph in which a bold mark and then a link close late, so that words on the screen change.
    Correction,
}

pub(super) const ALL: [(&str, Script); 4] = [
    ("quick", Script::Quick),
    ("tools", Script::Tools),
    ("long", Script::Long),
    ("correction", Script::Correction),
];

impl Script {
    pub fn read(name: &str) -> Option<Self> {
        let found = ALL.iter().find(|(its, _)| *its == name);
        found.map(|(_, script)| *script)
    }

    pub fn name(self) -> &'static str {
        let found = ALL.iter().find(|(_, its)| *its == self);
        found.map_or("", |(name, _)| name)
    }
}

/// The messages of one reply. Each gets its place in the chat when it begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Message {
    Sent,
    Check,
    Review,
    Edit,
    Reply,
}

/// A call as it stands in the chat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Called {
    pub tool: &'static str,
    pub title: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Happens {
    /// The person's own message.
    Sent(String),
    Busy,
    Thinks(Message, u32, String),
    Says(Message, u32, String),
    Calls(Message, u32, Called),
    /// The call has its result.
    Returned(Message, u32),
    /// The computer has the message on its disk. Nothing more is written into it.
    Stored(Message),
    Idle,
}

pub(super) type Moments = Vec<(Millis, Happens)>;

const QUESTION: &str = "Can you finish the walk notes, so that I can share them?";
const READ: Called = Called {
    tool: "read",
    title: "route.md",
};
const COMPARE: Called = Called {
    tool: "bash",
    title: "Compare the route and draft",
};
const EDIT: Called = Called {
    tool: "edit",
    title: "draft.md",
};

/// What happens when this script is played. `number` is one that no other message of the chat has.
pub(super) fn moments(script: Script, number: u64) -> Moments {
    let mut all = vec![
        (0, Happens::Sent(own(QUESTION, number))),
        (340, Happens::Busy),
    ];
    let mut at = |ms, what| all.push((ms, what));
    if script == Script::Correction {
        at(720, Happens::Stored(Message::Sent));
        let text = own(include_str!("stock/correction-reply.md"), number);
        reply(&mut all, &text, 20, 1_000, 3_850, 4_250, 4_500);
        return all;
    }
    let thought = |text: String| Happens::Thinks(Message::Check, 0, text);
    at(
        500,
        thought(format!(
            "I should check route {number} against the notes first. "
        )),
    );
    at(720, Happens::Stored(Message::Sent));
    at(
        850,
        thought("The east entrance and the upper path need ".into()),
    );
    at(
        1_200,
        thought("to agree with the timing in the summary.".into()),
    );
    if script == Script::Tools {
        at(1_950, Happens::Calls(Message::Check, 1, READ));
        at(2_720, Happens::Returned(Message::Check, 1));
        at(2_720, Happens::Stored(Message::Check));
        let comment =
            "The route notes agree on the entrance. I’ll check the draft for the older timings.";
        at(
            3_040,
            Happens::Says(Message::Review, 0, own(comment, number)),
        );
        at(3_550, Happens::Calls(Message::Review, 1, COMPARE));
        at(4_850, Happens::Returned(Message::Review, 1));
        at(4_850, Happens::Stored(Message::Review));
        at(5_050, Happens::Calls(Message::Edit, 0, EDIT));
        at(5_850, Happens::Returned(Message::Edit, 0));
        at(5_850, Happens::Stored(Message::Edit));
    } else {
        at(1_550, Happens::Stored(Message::Check));
    }
    match script {
        Script::Quick => {
            let text = own(include_str!("stock/quick-reply.md"), number);
            reply(&mut all, &text, 5, 1_700, 2_450, 2_850, 3_100);
        }
        Script::Tools => {
            let text = own(include_str!("stock/tools-reply.md"), number);
            reply(&mut all, &text, 20, 6_000, 9_000, 9_500, 10_000);
        }
        Script::Long | Script::Correction => {
            let text = own(include_str!("stock/long-reply.md"), number);
            reply(&mut all, &text, 20, 6_000, 9_000, 9_500, 10_000);
        }
    }
    all
}

/// The words of the reply in so many pieces, evenly between two moments.
fn reply(
    all: &mut Moments,
    text: &str,
    pieces: usize,
    from: Millis,
    to: Millis,
    stored: Millis,
    idle: Millis,
) {
    let letters: Vec<char> = text.chars().collect();
    // Rounded up, so that nothing is left over.
    let pieces: Vec<String> = (letters.chunks(letters.len().div_ceil(pieces)))
        .map(|piece| piece.iter().collect())
        .collect();
    let steps = (pieces.len() as Millis - 1).max(1);
    for (nth, piece) in (0..).zip(pieces) {
        let at = from + nth * (to - from) / steps;
        all.push((at, Happens::Says(Message::Reply, 0, piece)));
    }
    all.push((stored, Happens::Stored(Message::Reply)));
    all.push((idle, Happens::Idle));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_script_is_in_the_order_of_time_and_ends_in_rest() {
        for (name, script) in ALL {
            assert_eq!((Script::read(name), script.name()), (Some(script), name));
            let all = moments(script, 7);
            assert!(all.is_sorted_by_key(|(at, _)| *at), "{name}");
            assert_eq!(
                all.last().map(|(_, what)| what),
                Some(&Happens::Idle),
                "{name}"
            );
        }
        assert_eq!(Script::read("slow"), None);
    }

    #[test]
    fn a_long_reply_comes_whole_and_in_many_pieces() {
        let all = moments(Script::Long, 7);
        let pieces: Vec<&str> = all
            .iter()
            .filter_map(|(_, what)| match what {
                Happens::Says(Message::Reply, 0, text) => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(pieces.len(), 20);
        assert_eq!(pieces.concat(), own(include_str!("stock/long-reply.md"), 7));
    }
}
