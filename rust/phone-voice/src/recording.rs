//! One recording: what is kept of it, and what is only known while the app runs.

use chat_outbox::{ComputerId, FonsoId, Millis};
use phone_pieces::{DAMAGED, Pause, Way};
use serde::{Deserialize, Serialize};

use crate::events::{CallId, Field, Gone, Record, RecordingId, Stopped, Strip, WriteId};
use crate::failure::{Failure, Why};
use crate::wire::{Engine, Privacy, Sound};

/// The first byte of a record. One with another first byte is from another version of the app and can't be read.
const VERSION: u8 = 1;

/// What is kept of a recording.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Kept {
    pub field: Field,
    pub fonso: FonsoId,
    /// Where the Fonso is. A job stays where it was begun.
    pub home: ComputerId,
    /// When it began, as the time of day.
    pub began: Millis,
    pub step: Step,
    pub sound: Option<Sound>,
    /// Where speech might go when it was recorded. A setting that is loosened later doesn't count for it.
    pub policy: Option<Privacy>,
    pub upload: Option<Upload>,
    pub job: Option<Job>,
    /// So many jobs have ended without a text. Only then the next one gets another id.
    pub ended_jobs: u32,
}

/// How far a recording is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Step {
    /// The microphone is on.
    Recording,
    /// The person has to say what becomes of it.
    Stopped(Stopped),
    /// The same after a failure.
    Failed(Failure),
    /// The person wants its text.
    Working,
    /// The words are there, and they have to go into the field.
    Text(String),
    /// The words stand in the field.
    InField,
    /// The person doesn't want it any more, and only its job has to be ended.
    Dropped(Gone),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Upload {
    pub computer: ComputerId,
    pub id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Job {
    /// Written down before the computer is asked. As long as its answer isn't known, exactly this is what is asked again.
    Asked {
        computer: ComputerId,
        params: String,
        under: Privacy,
        /// The computer may have taken it.
        may_run: bool,
    },
    /// The computer has given it this id.
    Taken { computer: ComputerId, id: String },
}

impl Job {
    pub fn computer(&self) -> &ComputerId {
        match self {
            Self::Asked { computer, .. } | Self::Taken { computer, .. } => computer,
        }
    }

    pub fn may_run(&self) -> bool {
        !matches!(self, Self::Asked { may_run: false, .. })
    }
}

/// The engine that was chosen for a recording.
#[derive(Clone, Debug)]
pub(crate) struct Choice {
    pub engine: Engine,
    /// What was asked for.
    pub under: Privacy,
}

/// A recording.
#[derive(Debug)]
pub(crate) struct Recording {
    pub kept: Kept,

    // From here on nothing is kept.
    /// When it began, by the steady clock. A recording from before the start of the app can have a negative one.
    pub began: Millis,
    /// The storage has something older.
    pub is_changed: bool,
    pub writing: Option<WriteId>,
    /// Nobody needs its file any more, because of this.
    pub gone: Option<Gone>,
    pub is_deleted: bool,
    /// Nothing of it has to be kept.
    pub is_over: bool,
    pub is_measuring: bool,
    pub is_inserting: bool,

    // What belongs to one try.
    pub choice: Option<Choice>,
    pub way: Way,
    pub is_committed: bool,
    /// The pause of everything but the upload.
    pub pause: Pause,
    /// The call about the upload that has no answer yet.
    pub upload_call: Option<CallId>,
    /// The same for everything else.
    pub other_call: Option<CallId>,
    /// Since then nothing has got any further.
    pub silent_since: Option<Millis>,
    /// What the computer has said meanwhile, if it has said something.
    pub trouble: Option<Failure>,
    /// The person or the app has asked for this job since then.
    pub waits_since: Option<Millis>,
    pub look_at: Millis,
    pub is_done: bool,
    /// The decision has expired once in this try, and another one was made.
    pub is_remade: bool,
    /// The job was asked for in an earlier try. Much can have expired since.
    pub is_repeat: bool,
    /// A call that asks for the job has got lost.
    pub is_unsure: bool,
}

impl Recording {
    pub fn new(kept: Kept, began: Millis) -> Self {
        let mut its = Self {
            kept,
            began,
            is_changed: false,
            writing: None,
            gone: None,
            is_deleted: false,
            is_over: false,
            is_measuring: false,
            is_inserting: false,
            choice: None,
            way: Way::default(),
            is_committed: false,
            pause: Pause::default(),
            upload_call: None,
            other_call: None,
            silent_since: None,
            trouble: None,
            waits_since: None,
            look_at: 0,
            is_done: false,
            is_remade: false,
            is_repeat: false,
            is_unsure: false,
        };
        its.begins_a_try();
        its
    }

    /// Nothing that went wrong in an earlier try counts any more. What the computer has is still good.
    pub fn begins_a_try(&mut self) {
        self.choice = None;
        self.way = Way::default();
        self.is_committed = false;
        self.pause = Pause::default();
        self.silent_since = None;
        self.trouble = None;
        self.waits_since = None;
        self.is_done = false;
        self.is_remade = false;
        self.is_repeat = matches!(self.kept.job, Some(Job::Asked { .. }));
        self.is_unsure = self.is_repeat && self.kept.job.as_ref().is_some_and(Job::may_run);
    }

    pub fn is_working(&self) -> bool {
        self.kept.step == Step::Working
    }

    /// It waits for the person, and nothing goes on by itself.
    pub fn fails(&mut self, failure: impl Into<Failure>) {
        if self.is_working() {
            self.kept.step = Step::Failed(failure.into());
            self.is_changed = true;
        }
    }

    /// The computer has said something, or there is a new session.
    pub fn goes_well(&mut self) {
        self.silent_since = None;
        self.trouble = None;
        self.pause.goes_well();
        self.way.pause.goes_well();
    }

    /// The last call has led to nothing.
    pub fn is_silent(&mut self, now: Millis) {
        self.silent_since.get_or_insert(now);
    }

    /// Its job has ended, and there is no text. So the next one is another one.
    pub fn job_has_ended(&mut self, failure: impl Into<Failure>) {
        self.kept.job = None;
        self.kept.ended_jobs = self.kept.ended_jobs.saturating_add(1);
        self.choice = None;
        self.is_changed = true;
        self.fails(failure);
    }

    /// The computer surely hasn't taken the job that was written down.
    pub fn surely_has_no_job(&mut self) {
        if let Some(Job::Asked { may_run, .. }) = &mut self.kept.job {
            *may_run = false;
            self.is_changed = true;
        }
    }

    /// The upload is worth nothing any more. The next one can be, unless this has happened too often in this try.
    pub fn uploads_anew(&mut self, because: Failure, now: Millis) {
        self.kept.upload = None;
        self.is_committed = false;
        self.is_changed = true;
        if self.way.begins_anew(now) > DAMAGED {
            self.fails(because);
        }
    }

    /// What the computer knows its job by. It's made of the recording's own id, so it's the same again whatever happens in
    /// between.
    pub fn client_job(&self, id: &RecordingId) -> String {
        match self.kept.ended_jobs {
            0 => format!("phone-voice-{id}"),
            ended => format!("phone-voice-{id}-{}", ended.saturating_add(1)),
        }
    }

    pub fn strip(&self, id: &RecordingId) -> Option<Strip> {
        if self.gone.is_some() {
            return None;
        }
        let id = id.clone();
        Some(match &self.kept.step {
            Step::Recording => Strip::Recording {
                id,
                since: self.began,
            },
            // Until the words stand in the field, the field isn't free.
            Step::Working | Step::Text(_) => Strip::Working(id),
            Step::Stopped(why) => Strip::Stopped { id, why: *why },
            Step::Failed(failure) => Strip::Failed {
                id,
                failure: failure.clone(),
            },
            Step::InField | Step::Dropped(_) => return None,
        })
    }

    /// Why nothing has got any further.
    pub fn why_silent(&mut self) -> Failure {
        let trouble = self.trouble.take();
        trouble.unwrap_or_else(|| Why::NotAnswering.into())
    }

    pub fn record(&self) -> Record {
        record(&self.kept)
    }
}

pub(crate) fn record(kept: &impl Serialize) -> Record {
    let mut bytes = vec![VERSION];
    serde_json::to_writer(&mut bytes, kept).expect("a record has only text as keys");
    Record(bytes)
}

pub(crate) fn read<T: serde::de::DeserializeOwned>(record: &Record) -> Option<T> {
    let json = record.bytes().strip_prefix(&[VERSION])?;
    serde_json::from_slice(json).ok()
}
