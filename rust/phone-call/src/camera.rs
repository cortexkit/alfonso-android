//! The camera of a call, and how long it was on.
//!
//! The provider doesn't say how long it got a picture, and it costs money. So the phone counts it: from the moment at which the
//! camera is known to run until it's switched off, whether or not a picture comes at each moment in between.

use crate::events::{Action, CallNumber, CameraId, CameraTrouble, Lens, Millis};
use crate::limits::{CAMERA, LONGEST_VIDEO};
use crate::page::CameraPage;
use crate::turn::Turn;

#[derive(Debug)]
pub(crate) struct Camera {
    /// The provider takes a picture on this call.
    is_offered: bool,
    lens: Lens,
    state: State,
    trouble: Option<CameraTrouble>,
    /// The spans that are over.
    total: Millis,
    /// Since when it's on.
    since: Option<Millis>,
    /// Since when it turns to the other one. If that never works, it was on until this moment.
    turning_since: Option<Millis>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Off,
    Starting { camera: CameraId, until: Millis },
    On(CameraId),
}

impl Camera {
    pub fn new() -> Self {
        Self {
            is_offered: false,
            lens: Lens::Back,
            state: State::Off,
            trouble: None,
            total: 0,
            since: None,
            turning_since: None,
        }
    }

    pub fn offer(&mut self, is_offered: bool) {
        self.is_offered = is_offered;
    }

    /// The person has switched it on.
    pub fn start(&mut self, call: CallNumber, turn: &mut Turn) {
        if self.is_offered && self.state == State::Off {
            self.trouble = None;
            self.start_this(call, turn);
        }
    }

    /// The person wants the other camera.
    pub fn turn(&mut self, call: CallNumber, turn: &mut Turn) {
        if self.state == State::Off {
            return;
        }
        if self.since.is_some() {
            self.turning_since.get_or_insert(turn.now.steady);
        }
        self.lens = self.lens.other();
        self.start_this(call, turn);
    }

    fn start_this(&mut self, call: CallNumber, turn: &mut Turn) {
        let camera = turn.camera_number();
        self.state = State::Starting {
            camera,
            until: turn.after(CAMERA),
        };
        turn.act(Action::StartCamera {
            call,
            camera,
            lens: self.lens,
        });
    }

    /// The camera with this number runs. Another one was replaced meanwhile.
    pub fn runs(&mut self, number: CameraId, turn: &Turn) {
        if matches!(self.state, State::Starting { camera, .. } if camera == number) {
            self.state = State::On(number);
            self.turning_since = None;
            self.since.get_or_insert(turn.now.steady);
        }
    }

    /// The camera with this number doesn't run.
    pub fn failed(
        &mut self,
        number: CameraId,
        trouble: CameraTrouble,
        call: CallNumber,
        at_most: Millis,
        turn: &mut Turn,
    ) {
        let is_it = match self.state {
            State::Off => false,
            State::Starting { camera, .. } | State::On(camera) => camera == number,
        };
        if is_it {
            self.stop(call, at_most, turn);
            self.trouble = Some(trouble);
        }
    }

    /// Switches it off, if it isn't. After `at_most` nothing can have gone out any more, so it wasn't on for longer.
    pub fn stop(&mut self, call: CallNumber, at_most: Millis, turn: &mut Turn) {
        if self.state == State::Off {
            return;
        }
        self.state = State::Off;
        turn.act(Action::StopCamera(call));
        let end = (self.turning_since.take().unwrap_or(turn.now.steady)).min(at_most);
        if let Some(since) = self.since.take() {
            self.total += (end - since).max(0);
        }
    }

    /// Whether a start is late. It counts as failed then.
    pub fn go_on(&mut self, call: CallNumber, at_most: Millis, turn: &mut Turn) {
        if let State::Starting { camera, until } = self.state
            && turn.is_overdue(until)
        {
            self.failed(camera, CameraTrouble::Failed, call, at_most, turn);
        }
    }

    pub fn is_on(&self) -> bool {
        matches!(self.state, State::On(_))
    }

    /// How long it was on. Only right once it's off.
    pub fn time(&self) -> Millis {
        self.total.min(LONGEST_VIDEO)
    }

    pub fn page(&self) -> CameraPage {
        match self.state {
            _ if !self.is_offered => CameraPage::NotOffered,
            State::Off => CameraPage::Off(self.trouble),
            State::Starting { .. } => CameraPage::Starting(self.lens),
            State::On(_) => CameraPage::On(self.lens),
        }
    }
}
