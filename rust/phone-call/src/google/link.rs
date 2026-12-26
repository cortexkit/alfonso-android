//! The connection to Google: how it's made, and how it's made again when it's lost.
//!
//! Google ends a call as soon as a second connection to it comes. So each connection begins with closing the one before it and with
//! waiting until that is really closed.

use crate::events::{Action, CallNumber, CloseId, Kind, Message, Millis, PostId, Sdp};
use crate::google::pass::Pass;
use crate::limits::{AGAIN, AGAIN_PAUSES, AGAIN_TRY};
use crate::turn::Turn;
use crate::wire;

#[derive(Debug)]
pub(super) struct Link {
    call: CallNumber,
    state: State,
    /// Until when a lost connection has to be back. `None` when it stands, and for the first one, whose time is that of the call's
    /// beginning.
    until: Option<Millis>,
    /// How many tries have failed since the connection was lost.
    failed: usize,
    /// The next try doesn't begin before this moment.
    not_before: Millis,
    /// The try that goes on is given up at this moment.
    try_until: Millis,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Closing(CloseId),
    /// The old one is closed, and the next one waits for its moment and for an address.
    Closed,
    Offering,
    Posting(PostId),
    /// Google's answer is there, and Google hasn't said yet that the connection carries the call.
    Joining,
    Stands,
}

/// The connection can't be made any more.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Gone;

impl Link {
    pub fn new(call: CallNumber, turn: &mut Turn) -> Self {
        let mut link = Self {
            call,
            state: State::Closed,
            until: None,
            failed: 0,
            not_before: Millis::MIN,
            try_until: Millis::MAX,
        };
        // Before the phone knew whose voices these are, it has made an offer for OpenAI. Its connection goes first.
        link.close(turn);
        link
    }

    fn close(&mut self, turn: &mut Turn) {
        let number = turn.close_number();
        self.state = State::Closing(number);
        turn.act(Action::Close(self.call, number));
    }

    pub fn stands(&self) -> bool {
        self.state == State::Stands
    }

    /// Whether the next connection waits for an address, or soon will.
    pub fn needs_an_address(&self) -> bool {
        !matches!(
            self.state,
            State::Stands | State::Posting(_) | State::Joining
        )
    }

    /// The connection that stood is lost, or the one that is being made.
    pub fn is_lost(&mut self, turn: &mut Turn) -> Result<(), Gone> {
        match self.state {
            // That's an old one, which is closed anyway.
            State::Closing(_) | State::Closed => Ok(()),
            State::Stands => {
                self.until = Some(turn.after(AGAIN));
                self.failed = 0;
                self.not_before = Millis::MIN;
                self.close(turn);
                Ok(())
            }
            State::Offering | State::Posting(_) | State::Joining => self.fails(turn),
        }
    }

    fn fails(&mut self, turn: &mut Turn) -> Result<(), Gone> {
        let pause = AGAIN_PAUSES.get(self.failed);
        let (Some(pause), Some(_)) = (pause, self.until) else {
            return Err(Gone);
        };
        self.failed += 1;
        self.not_before = turn.after(*pause);
        self.close(turn);
        Ok(())
    }

    /// Whether it was this one that is closed now.
    pub fn closed(&mut self, number: CloseId) -> bool {
        let is_it = self.state == State::Closing(number);
        if is_it {
            self.state = State::Closed;
        }
        is_it
    }

    pub fn offered(
        &mut self,
        offer: Option<Sdp>,
        pass: &mut Pass,
        turn: &mut Turn,
    ) -> Result<(), Gone> {
        if self.state != State::Offering {
            return Ok(());
        }
        let Some(offer) = offer.filter(wire::is_an_offer) else {
            return self.fails(turn);
        };
        let Some(address) = pass.take_address() else {
            return self.fails(turn);
        };
        let post = turn.post_number();
        self.state = State::Posting(post);
        turn.act(Action::Post {
            call: self.call,
            post,
            address,
            offer,
        });
        Ok(())
    }

    /// Takes Google's answer to an offer. Says whether Google takes a picture on this connection.
    pub fn posted(
        &mut self,
        post: PostId,
        body: Option<&Message>,
        turn: &mut Turn,
    ) -> Result<Option<bool>, Gone> {
        if self.state != State::Posting(post) {
            return Ok(None);
        }
        let Some(answer) = body.and_then(wire::read_answer_of_google) else {
            return self.fails(turn).map(|()| None);
        };
        let takes_a_picture = wire::takes_a_picture(&answer);
        self.state = State::Joining;
        turn.act(Action::Connect(self.call, answer));
        Ok(Some(takes_a_picture))
    }

    /// Google says that the connection carries the call. Says whether that's news.
    pub fn connected(&mut self) -> bool {
        let is_news = self.state == State::Joining;
        if is_news {
            self.state = State::Stands;
            self.until = None;
        }
        is_news
    }

    pub fn go_on(&mut self, pass: &Pass, turn: &mut Turn) -> Result<(), Gone> {
        if self.until.is_some_and(|until| turn.is_overdue(until)) {
            return Err(Gone);
        }
        if self.state == State::Closed && turn.has_come(self.not_before) && pass.has_address() {
            self.state = State::Offering;
            self.try_until = turn.after(AGAIN_TRY);
            turn.act(Action::MakeOffer(self.call, Kind::Google));
        }
        let is_trying = matches!(
            self.state,
            State::Offering | State::Posting(_) | State::Joining
        );
        // The first one has the time of the call's beginning.
        if is_trying && self.until.is_some() && turn.is_overdue(self.try_until) {
            self.fails(turn)?;
        }
        Ok(())
    }
}
