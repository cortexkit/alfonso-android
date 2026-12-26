//! Messages to a Fonso, through the same outbox as the posts in rooms, see [`posts`](super::posts).
//!
//! A message is for a Fonso and not for a computer, so somebody has to say where its chat is. The lists of all computers
//! say it, and [`Meeting`](crate::meeting::Meeting) looks it up for each Fonso that a message is for:
//!
//! | The lists say | The outbox hears | And then |
//! |---|---|---|
//! | it lives on a paired computer and has a session there | `At` | the message goes, also when the Fonso isn't running. Its computer says so itself then |
//! | it's on its way to another computer or another program | `Moving` | it waits, half an hour at most |
//! | a computer says that it's on one that isn't paired | `Moving` | the same, because for the person it's the same |
//! | a computer says that it's in the archive | `Archived` | it stops at once |
//! | nothing since the start, something contradictory, or no session | `Unknown` | it waits, and can be ended |
//!
//! When a computer refuses a message because the Fonso isn't there any more, the phone's lists are old, and they are read
//! once more.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use chat_outbox::{
    Address, Command, ComputerId, Event, FileId, FonsoId as Whose, Letter, Message, MessageId,
    Mode, Place, State, TakingBack, To, Why,
};
use phone_store::Field;
use phone_views::{ChatOf, ComputerKey, FonsoId, Millis, Now};

use super::facts::SeenChat;
use super::pages::Text;
use super::{Do, Doing};
use crate::chatting::RefusedElsewhere;
use crate::joining::{Beginning, LostMessage};
use crate::kotlin::{CommandId, End, Refused};
use crate::pages::{OnMessage, ToFonso, Unarrived};
use crate::replies::text_of;

/// The lists that say where the Fonsos are aren't read again sooner than this after the last time. A computer can say with
/// each try that a Fonso is moving, and the move takes as long as it takes.
const LISTS: Millis = 10_000;

#[derive(Default)]
pub(super) struct Messages {
    /// Where each Fonso is that a message is for, as the outbox was told last.
    chats: BTreeMap<FonsoId, SeenChat>,
    /// Whom each message is for. Of one that is gone, the outbox doesn't know it any more.
    whose: BTreeMap<MessageId, FonsoId>,
    /// The Fonsos whose chats take a message into the turn that is running.
    steers: BTreeSet<FonsoId>,
    /// The Fonsos about whose messages there's something new to show.
    news: BTreeSet<FonsoId>,
    /// The Fonsos that aren't where the lists have them.
    is_old: BTreeSet<FonsoId>,
    lists_read: Option<Millis>,
    /// How often something of the messages has changed.
    changes: u64,
    /// The messages that hold words which the person has said.
    spoken: BTreeSet<MessageId>,
    /// The messages that were sent from a field since the start, by the ids under which the person has sent them.
    new: BTreeSet<MessageId>,
}

impl Messages {
    pub fn wake_at(&self) -> Option<Millis> {
        let read = self.lists_read.filter(|_| !self.is_old.is_empty())?;
        Some(read.saturating_add(LISTS))
    }

    /// These messages hold words that the person has said, and no others.
    pub fn were_said(&mut self, messages: Vec<String>) {
        self.spoken = messages.into_iter().map(MessageId::new).collect();
        self.changes += 1;
    }

    /// The computers on which the Fonsos are that messages are for.
    pub fn computers(&self) -> impl Iterator<Item = &ComputerKey> {
        self.chats.values().filter_map(|chat| chat.on.as_ref())
    }
}

/// The place of a chat in the words of the outbox.
fn place_of(chat: &ChatOf) -> Place {
    match chat {
        ChatOf::At {
            computer,
            harness,
            session,
        } => Place::At(Address {
            computer: ComputerId::new(computer.as_str()),
            harness: harness.clone(),
            session: session.clone(),
        }),
        ChatOf::Moving => Place::Moving,
        ChatOf::OutOfReach => Place::OutOfReach,
        ChatOf::Archived => Place::Archived,
        ChatOf::Unknown => Place::Unknown,
    }
}

fn fonso_in(to: &To) -> Option<FonsoId> {
    match to {
        To::Fonso { fonso, .. } => Some(fonso.as_str().into()),
        To::Chat { .. } | To::Room { .. } => None,
    }
}

impl Doing {
    // The person

    /// What a plain chat message takes and what its computer takes. The id on a draft has the same length as the one on a send.
    pub(crate) fn message_size(
        &self,
        id: CommandId,
        chat: &SeenChat,
        text_bytes: usize,
    ) -> chat_outbox::RequestTooLong {
        let (harness, session) = match &chat.chat {
            ChatOf::At {
                harness, session, ..
            } => (harness.as_str(), session.as_str()),
            _ => ("", ""),
        };
        let mode = self
            .messages
            .steers
            .contains(&chat.fonso)
            .then_some(Mode::Steer);
        let bytes = chat_outbox::message_body_bytes(
            &MessageId::new(text_of(id)),
            harness,
            session,
            mode,
            text_bytes,
        );
        let max_bytes = self
            .posts
            .request_limit(chat.on.as_ref(), chat_outbox::ENQUEUE);
        chat_outbox::RequestTooLong { bytes, max_bytes }
    }

    /// The person sends a message to a Fonso, which is at `chat` now.
    ///
    /// One that is given `again` may have been stored by an earlier core, with files that the field doesn't have any more. The
    /// outbox knows it then, and otherwise the storage finds out what isn't there.
    pub fn writes_to_a_fonso(
        &mut self,
        id: CommandId,
        to: ToFonso,
        chat: SeenChat,
        again: bool,
        now: Now,
    ) {
        let ToFonso {
            fonso,
            text,
            edition,
            files,
        } = to;
        if text.trim().is_empty() && files.is_empty() {
            return self.reply(id, End::Refused(Refused::Malformed));
        }
        // One that is known already was stored before, and a second "no" would leave its words in two places.
        let is_known = self.posts.message(&MessageId::new(text_of(id))).is_some();
        if !is_known {
            let size = self.message_size(id, &chat, chat_outbox::json_text_bytes(&text));
            if size.bytes > size.max_bytes {
                return self.reply(id, End::Refused(Refused::MessageTooLong(size)));
            }
        }
        // First, so that it can go with the same write that stores it.
        self.fonso_is_at(chat, now);
        if !again && let Err(why) = self.may_go(&fonso, &files) {
            return self.reply(id, End::Refused(Refused::Files(why)));
        }
        let to = self.to_fonso(&fonso);
        self.writes(id, to, (text.into(), edition), files, now);
    }

    /// The person does something with a message that another device has sent and that couldn't be delivered. The outbox takes it over,
    /// and from then on it's a message like those of this phone.
    pub fn on_message_of_another_device(
        &mut self,
        id: CommandId,
        its: RefusedElsewhere,
        what: OnMessage,
        now: Now,
    ) {
        let new_id = match what {
            OnMessage::Edit => None,
            // Its files are on the other device, and without them it would be another message.
            OnMessage::SendAgain if !its.has_files => Some(MessageId::new(text_of(id))),
            // "Delete" goes through the page of the chat.
            _ => return self.reply(id, End::Refused(Refused::NotNow)),
        };
        // While nobody knows where the chat is, nobody can be asked for it.
        let Some(chat) = its.chat else {
            return self.reply(id, End::Refused(Refused::NotNow));
        };
        self.is_for(&its.id, &its.fonso);
        let command = match new_id {
            Some(_) => {
                // The person waits for the answer to it, as if they had written it here.
                self.messages.new.insert(its.id.clone());
                Command::SendAgain
            }
            None => Command::Edit,
        };
        self.asks_the_outbox(id, its.id.clone(), command, None);
        let letter = Letter {
            to: self.to_fonso(&its.fonso),
            id: its.id,
            text: its.text.into(),
            files: Vec::new(),
            written: its.written.unwrap_or(now.real),
        };
        let event = Event::TakeOver {
            letter,
            chat,
            new_id,
        };
        self.tell_outbox(event, now);
    }

    /// The Fonso as an outbox needs it for a message that is written now.
    pub(super) fn to_fonso(&self, fonso: &FonsoId) -> To {
        To::Fonso {
            fonso: Whose::new(fonso.as_str()),
            mode: (self.messages.steers.contains(fonso)).then_some(Mode::Steer),
        }
    }

    /// Notes whom a message is for that the outbox doesn't know yet.
    pub(super) fn is_for(&mut self, message: &MessageId, fonso: &FonsoId) {
        self.messages.whose.insert(message.clone(), fonso.clone());
    }

    /// Hands something that the person has written in a field to the outbox. What they share from another app is written in no
    /// field, and [`shares`](super::shares) makes its letters. With the edition of the field that the words come from.
    pub(super) fn writes(
        &mut self,
        id: CommandId,
        to: To,
        (text, edition): (Text, u32),
        files: Vec<FileId>,
        now: Now,
    ) {
        let message = MessageId::new(text_of(id));
        if let Some(field) = self.field_of(&to) {
            self.posts.fields.insert(message.clone(), field);
            (self.posts.words).insert(message.clone(), (text.clone(), edition));
        }
        if let Some(fonso) = fonso_in(&to) {
            self.messages.whose.insert(message.clone(), fonso);
            self.messages.new.insert(message.clone());
        }
        self.asks_the_outbox(id, message.clone(), Command::Send, None);
        let letter = Letter {
            id: message,
            to,
            text,
            files,
            written: now.real,
        };
        self.tell_outbox(Event::Send(letter), now);
    }

    /// The field that such words come from and go back to, and the computer that its draft names.
    pub(super) fn field_of(&self, to: &To) -> Option<(Field, ComputerKey)> {
        match to {
            To::Room { room, .. } => {
                let field = Field::Room(room.room.as_str().into());
                Some((field, room.computer.as_str().into()))
            }
            To::Fonso { .. } => {
                let fonso = fonso_in(to)?;
                let on = self.messages.chats.get(&fonso);
                let on = on.and_then(|chat| chat.on.clone());
                // A draft goes with its computer when that one is unpaired. While nobody knows where the Fonso is, there's
                // none with which it could go.
                Some((Field::Fonso(fonso), on.unwrap_or_else(|| "".into())))
            }
            // A worker's chat. No page writes to one yet.
            To::Chat { .. } => None,
        }
    }

    // Where the Fonsos are

    /// The computer that has this Fonso by the last word of the lists, also when nobody knows its chat.
    pub(super) fn last_computer_of(&self, fonso: &FonsoId) -> Option<&ComputerKey> {
        self.messages.chats.get(fonso)?.on.as_ref()
    }

    /// The Fonsos of all messages, whose chats the lists have to name.
    pub(super) fn fonsos_with_messages(&self) -> BTreeSet<FonsoId> {
        let messages = self.posts.all().into_iter();
        let mut fonsos: BTreeSet<FonsoId> = messages
            .filter_map(|message| fonso_in(&message.to))
            .collect();
        let waiting = self.posts.fonsos().into_iter();
        fonsos.extend(waiting.map(|fonso| fonso.as_str().into()));
        fonsos
    }

    pub(super) fn fonsos_were_seen(&mut self, now: Now) {
        for chat in self.seen.chats.clone() {
            if (chat.on.as_ref()).is_some_and(|on| self.has_yet_to_say_it(on)) {
                continue;
            }
            self.fonso_is_at(chat, now);
        }
    }

    /// The address of the chat of this Fonso, as far as it's known.
    pub(super) fn address_of(&self, fonso: &FonsoId) -> Option<Address> {
        match place_of(&self.messages.chats.get(fonso)?.chat) {
            Place::At(address) => Some(address),
            Place::Moving | Place::OutOfReach | Place::Archived | Place::Unknown => None,
        }
    }

    pub fn fonso_is_at(&mut self, mut chat: SeenChat, now: Now) {
        let before = self.messages.chats.get(&chat.fonso);
        chat.place_was_read |= before.is_some_and(|before| before.place_was_read);
        if before == Some(&chat) {
            return;
        }
        let place_was_read = chat.place_was_read;
        let event = Event::Fonso(Whose::new(chat.fonso.as_str()), place_of(&chat.chat));
        self.messages.chats.insert(chat.fonso.clone(), chat);
        if place_was_read {
            self.tell_outbox(event, now);
        }
    }

    /// A computer says that this Fonso isn't where the lists have it.
    pub(super) fn place_is_old(&mut self, fonso: &Whose, now: Now) {
        self.messages.is_old.insert(fonso.as_str().into());
        self.reads_the_lists_again(now);
    }

    pub(super) fn reads_the_lists_again(&mut self, now: Now) {
        if self.messages.wake_at().is_some_and(|at| at > now.steady) {
            return;
        }
        for fonso in std::mem::take(&mut self.messages.is_old) {
            self.messages.lists_read = Some(now.steady);
            self.act(Do::PlaceIsOld(fonso));
        }
    }

    // What the chat says

    /// Whether the chat of this Fonso takes a message into the turn that is running, by the facts that the computer names
    /// for it. Until somebody says so, messages go without a word about it, and the computer decides.
    ///
    /// Whoever reads the chat says it. It counts for messages that are written afterwards: a repeat must be the same.
    pub fn chat_takes(&mut self, fonso: &FonsoId, steer: bool) {
        if steer {
            self.messages.steers.insert(fonso.clone());
        } else {
            self.messages.steers.remove(fonso);
        }
    }

    /// What the chat says of the messages that went there.
    ///
    /// Without it, a message that was taken stays on the phone as it is, for thirty days at most, which harms nothing.
    pub fn chat_shows(&mut self, shows: chat_outbox::ChatShows, now: Now) {
        self.tell_outbox(Event::ChatShows(shows), now);
    }

    /// Whether messages that wait in this chat can be taken back.
    pub fn chat_gives_back(&mut self, chat: Address, is_offered: bool, now: Now) {
        self.tell_outbox(Event::ChatTakesBack { chat, is_offered }, now);
    }

    // What is shown

    /// At the start: there is something to show of every message that is kept.
    pub fn has_news_of_all_messages(&mut self) {
        self.messages.news = self.fonsos_with_messages();
        self.messages.changes += 1;
    }

    /// The messages to this Fonso that its chat doesn't show yet, in their order.
    pub fn messages_of(&self, fonso: &FonsoId) -> Vec<Unarrived> {
        let messages = self.posts.of(Whose::new(fonso.as_str())).into_iter();
        messages
            .map(|message| Unarrived {
                files: self.files.named(&message.files),
                progress: self.progress_of(message),
                is_spoken: self.messages.spoken.contains(&message.id),
                is_new: self.messages.new.contains(&message.first_id),
                message: message.clone(),
            })
            .collect()
    }

    /// The Fonsos of whose messages [`messages_of`](Self::messages_of) has something else to say than when this was asked
    /// last.
    pub fn take_news_of_messages(&mut self) -> BTreeSet<FonsoId> {
        std::mem::take(&mut self.messages.news)
    }

    /// The ids under which nothing was sent any more when the app started. Once, for the chats.
    pub fn take_settled_messages(&mut self) -> Option<Vec<MessageId>> {
        self.posts.take_settled()
    }

    /// The messages that have stopped by themselves and surely haven't arrived, for each Fonso: the id of each and since when.
    ///
    /// One that the person has taken back has stopped, too, and that's no news to them. And of one that may have arrived nobody can say
    /// that it couldn't be sent.
    pub fn stopped_messages(&self) -> BTreeMap<FonsoId, Vec<(String, Millis)>> {
        let mut stopped = BTreeMap::<_, Vec<_>>::new();
        for message in self.posts.all() {
            if let State::Stopped { why, since, .. } = &message.state
                && !matches!(why, Why::TakenBack | Why::MayHaveArrived)
                && let Some(fonso) = fonso_in(&message.to)
            {
                let its = (message.id.as_str().to_owned(), *since);
                stopped.entry(fonso).or_default().push(its);
            }
        }
        stopped
    }

    /// Something else is to be shown of this message or post, or nothing any more.
    pub(super) fn message_has_changed(&mut self, id: &MessageId) {
        let is_there = self.posts.message(id).is_some();
        match self.fonso_of(id) {
            Some(fonso) if is_there => {
                self.messages.whose.insert(id.clone(), fonso.clone());
                self.has_news_of_messages(fonso);
            }
            Some(fonso) => {
                self.messages.whose.remove(id);
                self.has_news_of_messages(fonso);
            }
            None => {
                self.posts.has_news = true;
                self.posts.is_untold = true;
            }
        }
    }

    /// Whom this message is for. `None` for a post.
    pub(super) fn fonso_of(&self, id: &MessageId) -> Option<FonsoId> {
        match self.posts.message(id) {
            Some(message) => fonso_in(&message.to),
            None => self.messages.whose.get(id).cloned(),
        }
    }

    pub(super) fn has_news_of_messages(&mut self, fonso: FonsoId) {
        self.messages.news.insert(fonso);
        self.messages.changes += 1;
    }

    /// It rises whenever the messages, or how far their files are, may have changed.
    pub fn changes_of_messages(&self) -> u64 {
        self.messages.changes
    }

    /// The photos of the messages that the outbox still has, by their checksums, each with its file on the phone. When the
    /// outbox lets a message go, its files are deleted.
    pub fn photos_of_messages(&self) -> Vec<(String, PathBuf)> {
        let messages = self.posts.all().into_iter();
        let files = messages.flat_map(|message| self.files.named(&message.files));
        let photos = files.filter(|file| file.mime.starts_with("image/"));
        photos
            .map(|file| (file.sha256.clone(), self.files.path_of(&file)))
            .collect()
    }

    /// The messages that haven't arrived, for the page that asks before they are thrown away. One that the person is taking back
    /// is among them: soon its words may be nowhere else.
    pub fn unsent_messages(&self) -> Vec<LostMessage> {
        let is_unsent = |message: &&Message| {
            !matches!(message.state, State::Taken { .. })
                || matches!(
                    message.taking_back,
                    Some(TakingBack::Edit | TakingBack::SendAgain)
                )
        };
        let messages = self.posts.all().into_iter().filter(is_unsent);
        let lost = messages.filter_map(|message| {
            let fonso = fonso_in(&message.to)?;
            let on = self.messages.chats.get(&fonso);
            Some(LostMessage {
                computer: on.and_then(|chat| chat.on.clone()),
                fonso,
                words: Beginning::of(&message.text),
                files: message.files.len(),
                may_have_arrived: self.posts.is_unsure(&message.id),
            })
        });
        lost.collect()
    }
}
