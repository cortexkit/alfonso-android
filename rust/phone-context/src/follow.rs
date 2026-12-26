//! How the steps of a chat are read and followed.
//!
//! The watch is opened first. A step that is made between a reading and the opening would otherwise be lost until the next one.
//! Then come the older steps, then the feed page by page to its end, and from then on one reading after the last cursor for each
//! notice. A watch only says how far the feed goes and never brings a step.
//!
//! Further back than the newest of the older steps it goes page by page, one for each word of the screen that the person is near
//! the end. Such a page runs beside the feed, so that a slow one never holds up what is new.
//!
//! The cursor of the feed has nothing to do with the number that an older step carries. With the one the feed goes on, and from
//! the other the older steps are read further back. So the number has a type of its own, [`ListNumber`](wire::ListNumber).

use std::{collections::HashSet, sync::Arc};

use phone_merge::FonsoId;

use crate::{
    events::{Address, Failure, Millis},
    held::{Steps, Way},
    rows::{self, NoSteps, StepsStand},
    turn::{OFTEN, Pause, SECOND, Turn, What, Which, is_not_offered},
    wire,
};

/// The reading begins after so long, also when the watch doesn't stand yet. What is new until it stands is read then.
const OPENING: Millis = 5 * SECOND;

/// A step that has just been made can take a few seconds until it's in the feed. So after a break the feed is read this much
/// later.
const SETTLES: Millis = 3 * SECOND;

/// So long a watch rests that has ended, so that one that always ends isn't opened hundreds of times a minute.
const RESTS: Millis = SECOND;

/// A watch that has stood for so long was a good one, whatever ended it.
const LASTED: Millis = 60 * SECOND;

/// After so many watches in a row that have ended soon and without a word, the feed is read from time to time instead.
const IN_VAIN: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Watching {
    /// It isn't open, and is opened from this moment on.
    Closed(Option<Millis>),
    Opening(Millis),
    Stands(Millis),
    /// The feed is read every five seconds instead, until the tab comes to the front anew or there is a new session.
    GivenUp,
}

/// Where the newest of the older steps are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Older {
    Owed,
    Here,
    /// The computer can't read them for this chat.
    Unavailable,
}

/// Where the next page before them is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    /// Nobody has asked for it.
    Unwanted,
    /// The person is near the end, and the page is asked for as soon as that is possible.
    Wanted,
    /// It's on its way.
    Asked,
}

#[derive(Debug)]
pub(crate) struct Follow {
    pub steps: Steps,
    /// Where the next reading of the feed begins.
    cursor: Option<Arc<str>>,

    watch: Watching,
    in_vain: u8,
    /// The watch has said something.
    has_spoken: bool,
    /// A watch has ended since the tab came to the front.
    had_a_break: bool,

    older: Older,
    older_at: Option<Millis>,
    older_pause: Pause,

    page: Page,
    page_at: Option<Millis>,
    page_pause: Pause,
    page_has_failed: bool,
    /// The service hasn't known the number of the last page's place, and none has come since.
    number_was_unknown: bool,

    /// The feed has to be read to its end.
    is_owed: bool,
    /// That is being done, and the next page is to be asked for.
    goes_on: bool,
    /// How far the feed goes, as a notice has said it during the reading.
    noticed: Option<Arc<str>>,
    /// The cursors that this reading has begun a page with.
    begun_with: HashSet<Arc<str>>,
    not_before: Option<Millis>,
    pause: Pause,
    has_failed: bool,
    /// The service hasn't known the cursor, and the reading began anew for that.
    was_unknown: bool,
    /// The feed was read to its end since the last break.
    is_whole: bool,
    read_at: Option<Millis>,
}

impl Follow {
    pub fn new() -> Self {
        Self {
            steps: Steps::default(),
            cursor: None,
            watch: Watching::Closed(None),
            in_vain: 0,
            has_spoken: false,
            had_a_break: false,
            older: Older::Owed,
            older_at: None,
            older_pause: Pause::new(SECOND),
            page: Page::Unwanted,
            page_at: None,
            page_pause: Pause::new(SECOND),
            page_has_failed: false,
            number_was_unknown: false,
            is_owed: true,
            goes_on: false,
            noticed: None,
            begun_with: HashSet::new(),
            not_before: None,
            pause: Pause::new(SECOND),
            has_failed: false,
            was_unknown: false,
            is_whole: false,
            read_at: None,
        }
    }

    /// The tab has come to the front, or there is a new session. Nothing is open, and the reading goes on from what is held.
    pub fn begin(&mut self) {
        let before = std::mem::replace(self, Self::new());
        self.steps = before.steps;
        self.steps.listens_no_more();
        self.cursor = before.cursor;
        if self.cursor.is_none() {
            // The last reading didn't get anywhere, and nobody knows for how long the feed holds what came after it.
            self.steps.begin_anew();
        } else if before.older == Older::Here && self.steps.way() != Way::Lost {
            self.older = Older::Here;
        }
    }

    /// The tab isn't in front any more. Whoever comes back begins at the top.
    pub fn is_left(&mut self) {
        self.steps.keep_newest();
        self.begin();
    }

    /// The person is near the last rows.
    pub fn near_the_end(&mut self) {
        // Before anybody has said that there are older ones, the end is only that of a list that isn't here yet.
        let has_older = matches!(self.steps.way(), Way::From(_) | Way::Lost);
        if has_older && self.page == Page::Unwanted {
            self.page = Page::Wanted;
        }
    }

    /// What the foot of the list says. `goes_back` is whether the computer can read further back.
    pub fn older(&self, goes_back: bool) -> rows::Older {
        let has_no_place = match self.steps.way() {
            Way::Unknown => return rows::Older::Unknown,
            Way::Start => return rows::Older::Nothing,
            Way::From(_) => false,
            // The newest ones, which are still to be read, bring one.
            Way::Lost => self.older == Older::Here,
        };
        let is_unavailable = self.older == Older::Unavailable;
        if !goes_back || has_no_place || is_unavailable || !self.steps.has_room() {
            rows::Older::NotShown
        } else if self.page != Page::Unwanted {
            rows::Older::Loading
        } else if self.page_has_failed {
            rows::Older::NotLoaded
        } else {
            rows::Older::Exist
        }
    }

    pub fn is_whole(&self) -> bool {
        self.is_whole
    }

    pub fn stands(&self) -> StepsStand {
        let older_failed = self.older == Older::Owed && self.older_at.is_some();
        if self.has_failed || older_failed {
            StepsStand::NotRead
        } else if self.is_whole {
            StepsStand::Current
        } else {
            StepsStand::Reading
        }
    }

    /// Does what is due.
    pub fn pursue(&mut self, fonso: &FonsoId, at: &Address, turn: &mut Turn) {
        if turn.no_steps(at).is_some() {
            self.page = Page::Unwanted;
            return turn.give_up(fonso, is_ours);
        }
        if let Watching::Closed(from) = self.watch
            && turn.has_come(from)
        {
            self.watch = if turn.is_offered(at, What::FeedWatch) {
                turn.ask(fonso, at, What::FeedWatch, wire::chat(at));
                Watching::Opening(turn.now.steady)
            } else {
                Watching::GivenUp
            };
        }
        if self.older == Older::Owed && !turn.has_older(at) {
            self.has_no_older();
        }
        self.go_back(fonso, at, turn);
        let reads_already = match self.watch {
            Watching::Closed(_) => false,
            Watching::Opening(since) => turn.has_come(Some(since + OPENING)),
            Watching::Stands(_) | Watching::GivenUp => true,
        };
        if !reads_already
            || turn.is_open(fonso, What::History)
            || turn.is_open(fonso, What::Feed)
            || !turn.has_come(self.not_before)
        {
            return;
        }
        if self.older == Older::Owed && turn.has_come(self.older_at) {
            return turn.ask(fonso, at, What::History, wire::chat(at));
        }
        if self.watch == Watching::GivenUp && !self.is_owed && !self.goes_on {
            self.is_owed = turn.has_come(self.read_at.map(|read| read + OFTEN));
        }
        if self.goes_on || self.is_owed {
            if !self.goes_on {
                self.is_owed = false;
                self.noticed = None;
                self.begun_with.clear();
            }
            self.goes_on = false;
            self.begun_with.extend(self.cursor.clone());
            let params = wire::feed(at, self.cursor.as_deref());
            turn.ask(fonso, at, What::Feed, params);
        }
    }

    /// Asks for the page that is wanted.
    fn go_back(&mut self, fonso: &FonsoId, at: &Address, turn: &mut Turn) {
        if self.older == Older::Owed {
            // The place that it was asked from may be none any more.
            if self.page == Page::Asked {
                self.page = Page::Unwanted;
                self.steps.listens_no_more();
                turn.give_up(fonso, |what| what == What::Earlier);
            }
            return;
        }
        if self.page != Page::Wanted {
            return;
        }
        let Way::From(from) = self.steps.way() else {
            self.page = Page::Unwanted;
            return;
        };
        if self.older == Older::Unavailable || !turn.goes_back(at) || !self.steps.has_room() {
            self.page = Page::Unwanted;
        } else if turn.has_come(self.page_at) {
            self.page = Page::Asked;
            self.steps.listens();
            let params = wire::earlier(at, from.number);
            turn.ask(fonso, at, What::Earlier, params);
        }
    }

    /* ------------------------------------------------------- the watch */

    pub fn watch_stands(&mut self, turn: &Turn) {
        self.watch = Watching::Stands(turn.now.steady);
        self.is_owed = true;
        if self.had_a_break {
            self.not_before = self.not_before.max(turn.after(SETTLES));
        }
    }

    pub fn notice(&mut self, body: &[u8], is_reading: bool, turn: &mut Turn) {
        self.has_spoken = true;
        match wire::notice(body) {
            Ok(through) if is_reading || self.goes_on => self.noticed = Some(through),
            // It names what is here already.
            Ok(through) if self.cursor.as_ref() == Some(&through) => {}
            Ok(_) => self.is_owed = true,
            // Something is new, and nobody knows what.
            Err(why) => {
                turn.log(What::FeedWatch, &why.to_string());
                self.is_owed = true;
            }
        }
    }

    pub fn watch_ended(&mut self, result: Result<(), Failure>, at: &Address, turn: &mut Turn) {
        let is_opened_again = match &result {
            Ok(()) | Err(Failure::WayLost) => true,
            Err(Failure::Refused { code, .. }) => {
                turn.log(What::FeedWatch, code);
                match code.as_str() {
                    // The phone was too slow for its notices. The next reading brings what they were about.
                    "lagged" => true,
                    "not_permitted" => return turn.has_no_steps(at, NoSteps::NotPermitted),
                    code => {
                        if is_not_offered(code) {
                            turn.is_not_offered(at, What::FeedWatch);
                        }
                        false
                    }
                }
            }
        };
        let has_lasted = match self.watch {
            Watching::Stands(since) => turn.now.steady - since >= LASTED,
            _ => false,
        };
        self.in_vain = if std::mem::take(&mut self.has_spoken) || has_lasted {
            0
        } else {
            self.in_vain + 1
        };
        self.is_owed = true;
        self.is_whole = false;
        self.watch = if is_opened_again && self.in_vain < IN_VAIN {
            self.had_a_break = true;
            Watching::Closed(turn.after(RESTS))
        } else {
            Watching::GivenUp
        };
    }

    /* ------------------------------------------------------- the older steps */

    pub fn older_came(
        &mut self,
        result: Result<Vec<u8>, Failure>,
        at: &Address,
        turn: &mut Turn,
    ) -> bool {
        let code = match result {
            Ok(body) => match wire::history(&body, at, wire::NEWEST) {
                Ok(list) => {
                    if self.steps.take_newest(list) {
                        // The end that the person was near has gone.
                        self.page = Page::Unwanted;
                    }
                    self.older = Older::Here;
                    self.older_at = None;
                    return true;
                }
                Err(why) => why.to_string(),
            },
            Err(Failure::Refused { code, .. }) => code,
            Err(Failure::WayLost) => "no answer".to_owned(),
        };
        turn.log(What::History, &code);
        match code.as_str() {
            "not_permitted" => turn.has_no_steps(at, NoSteps::NotPermitted),
            // It doesn't read this program's sessions.
            "unknown_harness" => {
                turn.has_no_older(at, Which::Of(at.harness.clone()));
                self.has_no_older();
            }
            // It doesn't understand the question.
            "malformed" | "invalid_request" => self.has_no_older(),
            code if is_not_offered(code) => {
                turn.is_not_offered(at, What::History);
                self.has_no_older();
            }
            // The newest steps are those that matter, so the feed doesn't wait for it.
            _ => self.older_at = turn.after(self.older_pause.next()),
        }
        false
    }

    /// The page before them has come, or won't.
    pub fn page_of_older_came(
        &mut self,
        result: Result<Vec<u8>, Failure>,
        at: &Address,
        turn: &mut Turn,
    ) -> bool {
        self.page = Page::Unwanted;
        let told = self.steps.listens_no_more();
        let code = match result {
            Ok(body) => match wire::history(&body, at, wire::EARLIER) {
                Ok(list) => {
                    if !self.steps.take_earlier(list, &told) {
                        turn.log(What::Earlier, "a page from another place");
                        self.number_is_unknown(at, turn);
                        return false;
                    }
                    self.page_at = None;
                    self.page_pause = Pause::new(SECOND);
                    self.page_has_failed = false;
                    self.number_was_unknown = false;
                    return true;
                }
                Err(why) => why.to_string(),
            },
            Err(Failure::Refused { code, .. }) => code,
            Err(Failure::WayLost) => "no answer".to_owned(),
        };
        turn.log(What::Earlier, &code);
        match code.as_str() {
            "not_permitted" => turn.has_no_steps(at, NoSteps::NotPermitted),
            // It doesn't know the member. No chat can be read further back there.
            "malformed" => turn.has_no_way_back(at, Which::All),
            "unknown_harness" => turn.has_no_way_back(at, Which::Of(at.harness.clone())),
            "invalid_request" => self.number_is_unknown(at, turn),
            code if is_not_offered(code) => turn.is_not_offered(at, What::Earlier),
            // It isn't asked for again by itself. Whoever still wants it says so.
            _ => {
                self.page_has_failed = true;
                self.page_at = turn.after(self.page_pause.next());
            }
        }
        false
    }

    /// The service doesn't know the place to go back from, as after its store was made anew. The newest steps are read once more and
    /// bring another one. If that is refused as well, the service can't do it for this chat.
    fn number_is_unknown(&mut self, at: &Address, turn: &mut Turn) {
        if std::mem::replace(&mut self.number_was_unknown, true) {
            let one = Which::One(at.harness.clone(), at.session.clone());
            return turn.has_no_way_back(at, one);
        }
        self.steps.forget_numbers();
        self.older = Older::Owed;
        self.older_at = None;
    }

    fn has_no_older(&mut self) {
        self.older = Older::Unavailable;
        self.older_at = None;
        if self.is_whole {
            self.steps.is_alone();
        }
    }

    /* ------------------------------------------------------- the feed */

    pub fn page_came(
        &mut self,
        result: Result<Vec<u8>, Failure>,
        at: &Address,
        turn: &mut Turn,
    ) -> bool {
        let code = match result {
            Ok(body) => match wire::feed_page(&body, at) {
                Ok(page) => {
                    self.take_page(page, turn);
                    return true;
                }
                Err(why) => why.to_string(),
            },
            Err(Failure::Refused { code, .. }) => code,
            Err(Failure::WayLost) => "no answer".to_owned(),
        };
        turn.log(What::Feed, &code);
        self.is_owed = true;
        match code.as_str() {
            "not_permitted" => turn.has_no_steps(at, NoSteps::NotPermitted),
            // An older service doesn't know the filter for one chat. All that it could give are the steps of everybody.
            "malformed" => turn.has_no_steps(at, NoSteps::CannotFilter),
            code if is_not_offered(code) => turn.has_no_steps(at, NoSteps::NotOffered),
            "cursor_expired" if self.cursor.is_some() => self.begin_anew(),
            // It doesn't know the cursor, as after its store was made anew.
            "invalid_request" if self.cursor.is_some() && !self.was_unknown => {
                self.was_unknown = true;
                self.steps.forget_numbers();
                self.begin_anew();
            }
            // It asks for a moment itself.
            "draining" | "lagged" => self.not_before = turn.after(OFTEN),
            _ => {
                self.has_failed = true;
                self.not_before = turn.after(self.pause.next());
            }
        }
        false
    }

    /// What lies between the last cursor and what the feed still has is lost for the feed. The older steps can have it, so all is
    /// read as at first.
    fn begin_anew(&mut self) {
        self.cursor = None;
        self.older = Older::Owed;
        self.older_at = None;
        self.is_whole = false;
        self.steps.begin_anew();
    }

    fn take_page(&mut self, page: wire::FeedPage, turn: &Turn) {
        self.steps.take(page.steps);
        self.pause = Pause::new(SECOND);
        self.has_failed = false;
        self.was_unknown = false;
        // After the last page the next reading begins at the end of the whole feed. The last step of this chat can be far before
        // it, and everything of all other chats would be looked through again and again.
        let next = page.next.clone();
        self.cursor = Some(page.next.unwrap_or(page.through));
        // A service that names the same page once more would be asked for ever.
        self.goes_on = next.is_some_and(|next| !self.begun_with.contains(&next));
        if !self.goes_on {
            self.read_at = Some(turn.now.steady);
            if !std::mem::replace(&mut self.is_whole, true) {
                self.steps.is_finished();
            }
            self.is_owed |= self
                .noticed
                .take()
                .is_some_and(|it| Some(it) != self.cursor);
            if self.older == Older::Unavailable {
                self.steps.is_alone();
            }
        }
    }
}

/// Whether something was asked for the steps.
pub(crate) fn is_ours(what: What) -> bool {
    matches!(
        what,
        What::FeedWatch | What::History | What::Earlier | What::Feed
    )
}
