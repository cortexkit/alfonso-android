//! A world to measure in: thirty Fonsos on two computers, and one of them has a chat of ten thousand messages. It's made when it begins and
//! stands in no file of the library.
//!
//! **It goes on after the app has ended,** as real computers do: the phone finds the same chat again, with the replies that were played before.
//! For that it writes one line for each of them into a file of its own beside those of the app. What the line stands for is worked out anew.

mod chat;
mod home;
mod replies;
mod texts;

use std::fs;
use std::io::Write as _;
use std::path::PathBuf;

use phone_core::{Call, Millis};
use serde_json::Value;

use self::chat::Chat;
use self::replies::Script;
use crate::world::{Files, World};

/// The program in which the Fonsos run, as their computers call it.
const HARNESS: &str = "broca";

/// How long the chat of the first Fonso is, and that of each other one.
const LONG: u64 = 10_000;
const SHORT: u64 = 20;

/// A computer says so often that a watch still stands. An app that hears nothing for longer opens it again.
const SIGN: Millis = 20_000;

/// What was played on this phone.
#[derive(Default)]
pub struct Diary {
    /// `None` in a test, which keeps nothing.
    file: Option<PathBuf>,
    /// When the world began for the first time, in Unix milliseconds.
    began: Millis,
    played: Vec<(usize, Script, Millis)>,
}

impl Diary {
    /// One that is only in memory.
    pub fn new(now: Millis) -> Self {
        Self {
            began: now,
            ..Self::default()
        }
    }

    /// Reads the file, or begins one.
    pub fn open(file: PathBuf, now: Millis) -> Self {
        let text = fs::read_to_string(&file).unwrap_or_default();
        let mut lines = text.lines();
        let began = lines.next().and_then(|line| line.parse().ok());
        if let Some(began) = began {
            let played = lines.filter_map(|line| {
                let mut parts = line.split(' ');
                let at = parts
                    .next()?
                    .parse()
                    .ok()
                    .filter(|at| *at < home::NAMES.len())?;
                Some((
                    at,
                    Script::read(parts.next()?)?,
                    parts.next()?.parse().ok()?,
                ))
            });
            let played = played.collect();
            return Self {
                file: Some(file),
                began,
                played,
            };
        }
        let mut new = Self::new(now);
        // Without a file the world begins anew with each start of the app, and the first scene that needs the kept chat says so.
        if fs::write(&file, format!("{now}\n")).is_ok() {
            new.file = Some(file);
        }
        new
    }

    fn adds(&mut self, at: usize, script: Script, now: Millis) {
        self.played.push((at, script, now));
        if let Some(file) = &self.file
            && let Ok(mut file) = fs::OpenOptions::new().append(true).open(file)
        {
            let _ = writeln!(file, "{at} {} {now}", script.name());
        }
    }
}

/// The part of the world that no file has: the chats and the pictures. `W` names somebody who watches.
pub(crate) struct Long<W> {
    diary: Diary,
    /// By the place of their Fonso. A chat is made when somebody asks for it first.
    chats: Vec<Option<Chat<W>>>,
    /// The chat that somebody has opened last.
    open: Option<usize>,
    /// When the watches hear next that they still stand.
    sign_at: Option<Millis>,
}

impl<W: Clone + PartialEq> Long<W> {
    /// The world, and what has to be asked beside it. `now` is the time of day.
    pub fn new(diary: Diary, now: Millis) -> (World, Self) {
        let files = home::files(diary.began, now);
        let files: Files<'_> = (files.iter())
            .map(|(name, body)| (name.as_str(), body.as_slice()))
            .collect();
        let world = World::read(&files, crate::TEST_MARK, now);
        let long = Self {
            diary,
            chats: home::NAMES.iter().map(|_| None).collect(),
            open: None,
            sign_at: None,
        };
        (world.unwrap_or_else(|mistake| panic!("{mistake}")), long)
    }

    fn chat(&mut self, at: usize) -> &mut Chat<W> {
        let diary = &self.diary;
        self.chats[at].get_or_insert_with(|| {
            let count = if at == 0 { LONG } else { SHORT };
            let ended = home::rests_since(at, diary.began);
            let mut chat = Chat::new(home::session(at), at as u64 + 1, count, ended);
            // What was played before the app was started anew has ended meanwhile, also if the app was gone before.
            for (_, script, began) in diary.played.iter().filter(|(its, ..)| *its == at) {
                chat.plays(*script, *began);
                chat.stops();
            }
            chat
        })
    }

    /// The chat of a call, if it's one of this computer.
    fn chat_of(&self, computer: usize, params: &Value) -> Option<usize> {
        let session = params["session"].as_str()?;
        let mut its = (0..home::NAMES.len()).filter(|at| home::home_of(*at) == computer);
        its.find(|at| home::session(*at) == session)
    }

    /// The answer to a call that no file of the world has. `now` is the time of day.
    pub fn answers(&mut self, computer: usize, call: &Call, now: Millis) -> Option<Vec<u8>> {
        let answer = match call.operation {
            "agent.avatar_read" => home::pictures(computer),
            "session.chat_read" => {
                let params = serde_json::from_str(&call.params).ok()?;
                let at = self.chat_of(computer, &params)?;
                self.chat(at).reads(&params, now)
            }
            _ => return None,
        };
        Some(answer.to_string().into_bytes())
    }

    /// Somebody opens a watch. Returns the first thing that they hear, if it's one of a chat.
    pub fn opens(&mut self, computer: usize, call: &Call, who: W, now: Millis) -> Option<Vec<u8>> {
        if call.operation != "session.chat_watch" {
            return None;
        }
        let params = serde_json::from_str(&call.params).ok()?;
        let at = self.chat_of(computer, &params)?;
        self.open = Some(at);
        self.sign_at.get_or_insert(now + SIGN);
        Some(
            self.chat(at)
                .opens(who, &params, now)
                .to_string()
                .into_bytes(),
        )
    }

    /// Plays a reply into the chat that somebody has opened last, or ends the one that is played: `stop`. `false` when there's no such reply,
    /// no open chat, or another reply in it.
    pub fn plays(&mut self, name: &str, now: Millis) -> Option<Vec<(W, Vec<u8>)>> {
        let at = self.open?;
        let chat = self.chat(at);
        if name == "stop" {
            return Some(bodies(chat.stops()));
        }
        let script = Script::read(name)?;
        if !chat.plays(script, now) {
            return None;
        }
        self.diary.adds(at, script, now);
        Some(Vec::new())
    }

    /// When the next thing happens.
    pub fn due(&self) -> Option<Millis> {
        let chats = self.chats.iter().flatten().filter_map(Chat::due);
        chats.chain(self.sign_at).min()
    }

    /// Lets everything happen until now. `is_there` says who still watches.
    pub fn goes_on(&mut self, now: Millis, is_there: impl Fn(&W) -> bool) -> Vec<(W, Vec<u8>)> {
        if self.due().is_none_or(|due| due > now) {
            return Vec::new();
        }
        let is_time = self.sign_at.take_if(|at| *at <= now).is_some();
        let mut heard = Vec::new();
        for chat in self.chats.iter_mut().flatten() {
            chat.keeps(&is_there);
            heard.extend(chat.goes_on(now));
            if is_time {
                heard.extend(chat.signs(now));
                if !chat.watches.is_empty() {
                    self.sign_at = Some(now + SIGN);
                }
            }
        }
        bodies(heard)
    }
}

fn bodies<W>(heard: Vec<(W, Value)>) -> Vec<(W, Vec<u8>)> {
    let bodies = heard.into_iter();
    bodies
        .map(|(who, body)| (who, body.to_string().into_bytes()))
        .collect()
}
