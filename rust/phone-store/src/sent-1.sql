-- The first version of sent.db. Once it is on phones it never changes; a new version is a step of its own.
-- Moments are the time of day in Unix milliseconds. "Sealed" is a value that only this phone can open.

-- One line. `again` repeats all the others in one text, because a wrong byte in here would do harm that nobody sees.
CREATE TABLE identity (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    name TEXT NOT NULL,
    epoch TEXT NOT NULL,
    changes_reserved INTEGER NOT NULL CHECK (changes_reserved >= 0),
    catalogs_reserved INTEGER NOT NULL CHECK (catalogs_reserved >= 0),
    wrapped_key BLOB,
    key_proof BLOB, -- sealed
    again TEXT NOT NULL,
    CHECK ((wrapped_key IS NULL) = (key_proof IS NULL))
) STRICT;

-- The file that this one has replaced, until the person has heard of it. At most one line.
CREATE TABLE put_aside (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    reason TEXT NOT NULL,
    file TEXT NOT NULL
) STRICT;

-- What the person has to know after signing out, until they have read it. At most one line. Nothing in here is sealed, because
-- a file has no key yet at its beginning.
CREATE TABLE signed_out (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    note TEXT NOT NULL
) STRICT;

CREATE TABLE settings (
    name TEXT PRIMARY KEY,
    value TEXT NOT NULL
) STRICT, WITHOUT ROWID;

-- The person's choice follows the Fonso, even if its computer is no longer paired.
CREATE TABLE chat_levels (
    fonso TEXT PRIMARY KEY,
    level TEXT NOT NULL
) STRICT, WITHOUT ROWID;

-- Store the computer's time so a phone whose clock differs can't hide another failure.
CREATE TABLE seen_failures (
    fonso TEXT PRIMARY KEY,
    at_ms INTEGER NOT NULL
) STRICT, WITHOUT ROWID;

-- The paired computers that the bell never lists as silent, because the person has said so. It isn't in the line of the computer:
-- that one is made anew when the same computer is paired once more, and then the choice stays.
CREATE TABLE quiet_computers (
    computer TEXT PRIMARY KEY
) STRICT, WITHOUT ROWID;

-- The Fonsos in the dock from left to right.
CREATE TABLE dock (
    position INTEGER PRIMARY KEY CHECK (position >= 0),
    fonso TEXT NOT NULL
) STRICT;

-- `edition` goes up whenever the app itself changes the words of a draft, and stays while the person types. Whoever saves
-- words names the edition that they were written over, so that neither side writes over words that it doesn't know.
-- `cursor` is the place in the text, in UTF-16 units, as Android's fields count. `spoken` says which parts of the text came from
-- recordings, in the form of `phone-voice`, or is null. `answers` is the number of the post in the room that this one answers, and
-- `urgent` says that it wakes those whom it addresses. Only a room has the two.
CREATE TABLE drafts (
    kind TEXT NOT NULL,
    id TEXT NOT NULL,
    computer TEXT NOT NULL,
    text TEXT NOT NULL,
    at INTEGER NOT NULL,
    edition INTEGER NOT NULL DEFAULT 0 CHECK (edition >= 0),
    cursor INTEGER CHECK (cursor >= 0),
    spoken TEXT,
    answers INTEGER CHECK (answers > 0),
    urgent INTEGER NOT NULL DEFAULT 0 CHECK (urgent IN (0, 1)),
    CHECK (kind = 'room' OR (answers IS NULL AND urgent = 0)),
    PRIMARY KEY (kind, id)
) STRICT;

-- Half-written answers, never with the words of the question. `recordings` has the ids of the recordings whose words stand in it,
-- as a list in JSON, or is null. It's needed before the key is open. Which words they are stands in the content.
CREATE TABLE answers (
    question TEXT PRIMARY KEY,
    computer TEXT NOT NULL,
    content BLOB NOT NULL, -- sealed
    at INTEGER NOT NULL,
    recordings TEXT
) STRICT;

-- What the person has written on a document and its computer hasn't got yet, one line for each document, in the form of
-- `phone-notes`. It isn't sealed, as the drafts of messages aren't: what is on its way has to go on before the key is open.
-- `document` is the crate's name for it, and `fonso` the one that gets the notes, once that is known.
CREATE TABLE notes (
    document TEXT PRIMARY KEY,
    computer TEXT NOT NULL,
    fonso TEXT,
    record BLOB NOT NULL
) STRICT;

-- A line without a reply: the command may have gone out, and nobody has said what became of it.
CREATE TABLE commands (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL,
    computer TEXT,
    started_at INTEGER NOT NULL,
    reply BLOB,
    ended_at INTEGER,
    CHECK ((reply IS NULL) = (ended_at IS NULL))
) STRICT;

-- Messages and posts, one line for each, in the outbox's own form. A line stays for a while after its words are gone, so
-- that a message that is given twice is recognized. `spoken` is what the draft had when the message was sent. It stays as long as
-- the line does: by it a recording is known whose words have gone already.
CREATE TABLE outbox (
    id TEXT PRIMARY KEY,
    record BLOB NOT NULL,
    spoken TEXT
) STRICT;

-- The files of messages, of drafts, and of what another app has shared. The bytes lie in a folder of their own under
-- `stored_as`. Several lines can name the same bytes, because one share goes to several, and the bytes go only after the
-- last of these lines. `kind` and `owner` are those of a draft, or 'message' and the message's id, or 'staged' and the
-- number of the share, or 'answer' and 'back' and the question's id: the photos beside a half-written answer and beside a
-- question back. Those go with the line in `answers`. The owner's files stand in the order of `position`, which may have gaps. `upload` is what is known of
-- the way to the computer, in the form of `phone-files`; only a message and a question have one.
CREATE TABLE message_files (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL,
    owner TEXT NOT NULL,
    position INTEGER NOT NULL CHECK (position >= 0),
    stored_as TEXT NOT NULL,
    name TEXT NOT NULL,
    mime TEXT NOT NULL,
    size INTEGER NOT NULL CHECK (size >= 0),
    sha256 TEXT NOT NULL CHECK (length(sha256) = 64 AND sha256 NOT GLOB '*[^0-9a-f]*'),
    long_side INTEGER CHECK (long_side >= 0),
    upload BLOB,
    CHECK (upload IS NULL OR kind IN ('message', 'answer', 'back'))
) STRICT;

-- What another app has shared, one line for each share. `sent` is null until the person has sent it, and then it says to
-- whom, without a word of the share. By that line a second "Send" is recognized when the app has ended before it could
-- answer the first one.
CREATE TABLE shares (
    number TEXT PRIMARY KEY,
    at INTEGER NOT NULL,
    sent TEXT
) STRICT;

-- To whom this phone has last written. The highest `at` is the last one. `kind` and `id` are those of a draft.
CREATE TABLE written_to (
    kind TEXT NOT NULL,
    id TEXT NOT NULL,
    at INTEGER NOT NULL,
    PRIMARY KEY (kind, id)
) STRICT;

-- Small things that a computer only has to hear some time, such as a notice that was read. The newest line for a thing
-- takes the place of the older one.
CREATE TABLE owed (
    computer TEXT NOT NULL,
    key TEXT NOT NULL,
    content TEXT NOT NULL,
    since INTEGER NOT NULL,
    PRIMARY KEY (computer, key)
) STRICT;

-- A yes that a vault has to hear before its card does, one line for each card. It's written before the first byte leaves and
-- goes when it's known what the vault has made of it. `computer` has the card, and `vault` is the computer whose vault it is.
CREATE TABLE vault_answers (
    computer TEXT NOT NULL,
    card TEXT NOT NULL,
    round INTEGER NOT NULL,
    vault TEXT NOT NULL,
    content BLOB NOT NULL, -- sealed
    PRIMARY KEY (computer, card, round)
) STRICT;

-- What the person has signed in the list of their permissions, one line for each signature. It's written before the first byte
-- leaves and goes when it's known what the computer has made of it. `key` has the ids of the signed records.
CREATE TABLE signed_records (
    computer TEXT NOT NULL,
    key TEXT NOT NULL,
    content BLOB NOT NULL, -- sealed
    PRIMARY KEY (computer, key)
) STRICT;

-- A hire that the person has pressed for, one line for each. It's written before the first byte leaves, because the same bytes go
-- once more at the next start, so that the computer recognizes it and hires only one Fonso. It goes when nobody needs its key.
CREATE TABLE hires (
    key TEXT PRIMARY KEY,
    computer TEXT NOT NULL,
    content BLOB NOT NULL -- sealed
) STRICT;

CREATE TABLE used_codes (
    digest BLOB PRIMARY KEY CHECK (length(digest) = 32),
    at INTEGER NOT NULL
) STRICT, WITHOUT ROWID;

-- What the client library sends and pairs. A computer's key is its public key in hex. Its fingerprint, which the send
-- log goes by, is made from the key.

-- The send log: each change that has gone to a computer or may have. `number` comes from `identity`. `digest` is there
-- for good, so that the same end can be told from another one when the body is gone. The body is last, because everything
-- behind a long value is slow to read. Of a few operations no body is ever written, see `library/changes.rs`, and their digest is made
-- with the key in `digest_key`.
CREATE TABLE effects (
    number INTEGER PRIMARY KEY CHECK (number > 0),
    fingerprint TEXT NOT NULL,
    incarnation TEXT NOT NULL,
    epoch TEXT NOT NULL,
    module TEXT NOT NULL,
    name TEXT NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('open', 'recorded', 'not_sent', 'ambiguous')),
    settled_at INTEGER,
    kind TEXT,
    is_binary INTEGER,
    digest BLOB,
    body BLOB,
    CHECK ((state = 'open') = (settled_at IS NULL)),
    CHECK ((state = 'recorded') = (kind IS NOT NULL)),
    CHECK ((state = 'recorded') = (is_binary IS NOT NULL)),
    CHECK ((state = 'recorded') = (digest IS NOT NULL)),
    CHECK (digest IS NULL OR length(digest) = 32),
    CHECK (body IS NULL OR state = 'recorded')
) STRICT;

-- It's made for the first answer that isn't written.
CREATE TABLE digest_key (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    content BLOB NOT NULL -- sealed
) STRICT;
CREATE INDEX effects_of_a_computer ON effects (fingerprint, number);
CREATE INDEX open_effects ON effects (fingerprint, number) WHERE state = 'open';

-- The epochs of computers that have lost records. Nothing that changes something may go there.
CREATE TABLE poisons (
    fingerprint TEXT NOT NULL,
    epoch TEXT NOT NULL,
    reason TEXT NOT NULL,
    PRIMARY KEY (fingerprint, epoch)
) STRICT, WITHOUT ROWID;

-- The paired computers, in the order of pairing. A line in here is the pairing, and `number` is its number, which is never
-- given twice, also when the line is gone or when the same computer is paired again. By it a file beside this one can tell
-- what belongs to a pairing that is over.
CREATE TABLE computers (
    number INTEGER PRIMARY KEY AUTOINCREMENT,
    key TEXT NOT NULL UNIQUE CHECK (length(key) = 64 AND key NOT GLOB '*[^0-9a-f]*'),
    name TEXT, -- the last one in the account's list
    machine_id BLOB CHECK (length(machine_id) = 16), -- the one that came with the pairing, or else with the first hello after it
    paired_at INTEGER NOT NULL,
    removed_by_computer INTEGER NOT NULL DEFAULT 0 CHECK (removed_by_computer IN (0, 1))
) STRICT;

-- Addresses of paired computers that this phone has found out itself. The highest number is the newest.
CREATE TABLE addresses (
    number INTEGER PRIMARY KEY,
    computer TEXT NOT NULL,
    address TEXT NOT NULL,
    UNIQUE (computer, address)
) STRICT;

-- Pairings that aren't finished, one for each computer.
CREATE TABLE pairings (
    computer TEXT PRIMARY KEY,
    record TEXT NOT NULL
) STRICT;

-- The account's list of devices, each row as it came. A row counts only for its account.
CREATE TABLE registry (
    account TEXT NOT NULL,
    computer TEXT NOT NULL,
    content TEXT NOT NULL,
    PRIMARY KEY (account, computer)
) STRICT;

-- Each time the account has removed a computer. `lineage` is what the service calls `supersession_generation`: a computer
-- that joins again after a removal comes with a higher one. A removal without it is for good.
--
-- `account` is the one that has counted. Each counts by itself, from 1, so a number says nothing in another one. When
-- another account names the computer, the rows of the former account are deleted, except for a removal for good, which holds in every account.
CREATE TABLE tombstones (
    computer TEXT NOT NULL,
    account TEXT NOT NULL,
    generation INTEGER NOT NULL,
    lineage INTEGER,
    PRIMARY KEY (computer, account, generation)
) STRICT, WITHOUT ROWID;

-- The highest lineage under which a computer has joined the account again. A removal with a lower one doesn't count any
-- more. `account` is the same as in `tombstones`.
CREATE TABLE joined_again (
    computer TEXT PRIMARY KEY,
    account TEXT NOT NULL,
    lineage INTEGER NOT NULL
) STRICT, WITHOUT ROWID;

-- The token, the account and the account's key, in one value, so that nobody can read half a sign-in.
CREATE TABLE account (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    content BLOB NOT NULL, -- sealed
    known_name TEXT, -- the last name the account accepted
    refused_name TEXT -- a name the account won't take again
) STRICT;

-- The mail address with which the person has signed in last, and to which account. It counts only for that account: a request that was made
-- earlier can still bring the phone into another one.
CREATE TABLE account_address (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    content BLOB NOT NULL -- sealed, both in one value
) STRICT;

-- A sign-in for which the person still has to type a code, so that its page is there again after the app has ended. It is
-- the app's own. The library's part in `enrollment` begins only behind it.
CREATE TABLE sign_in_begun (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    content BLOB NOT NULL, -- sealed
    good_until INTEGER NOT NULL
) STRICT;

-- What the library keeps of a sign-in that is under way.
CREATE TABLE enrollment (
    name TEXT PRIMARY KEY CHECK (name IN ('pending', 'transition', 'pair_result')),
    content BLOB NOT NULL -- sealed
) STRICT;

-- Public keys that may have reached the account's service, and the question that each has answered. An empty question is
-- one that nobody has named.
CREATE TABLE enrollment_submissions (
    key TEXT NOT NULL,
    challenge TEXT NOT NULL,
    PRIMARY KEY (key, challenge)
) STRICT, WITHOUT ROWID;

-- The phone's own keys, both halves in one value.
CREATE TABLE device_key (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    content BLOB NOT NULL -- sealed
) STRICT;

-- The key that a vault seals things for this phone with, made in the same step as the phone's own keys. Only its secret half
-- is here, because the public one comes out of it.
CREATE TABLE deposit_key (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    content BLOB NOT NULL -- sealed
) STRICT;

-- The phone's keys for alerts. The computers seal an alert with the public half, which the account's list gives them.
--   staged: made for a sign-in that isn't finished, or that nobody knows the end of
--   active: the one in the account's list. There is one at most
--   before: an earlier one. A computer may still seal with it, and an alert that is on its way may need it. `alerts.db` knows when
--           it may go
CREATE TABLE alert_keys (
    public TEXT PRIMARY KEY CHECK (length(public) = 64 AND public NOT GLOB '*[^0-9a-f]*'),
    secret BLOB NOT NULL, -- sealed
    standing TEXT NOT NULL CHECK (standing IN ('staged', 'active', 'before'))
) STRICT, WITHOUT ROWID;

-- The registration of the key with which this phone answers for new devices, as the account's service has confirmed it.
CREATE TABLE approval_key (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    content BLOB NOT NULL -- sealed
) STRICT;

-- The phone's second key for approvals, which signs without asking the person. The line is written before Android is asked to make the
-- key, and has no content yet. So whoever signs out knows that Android may have one, also when it was never used. The content comes as soon
-- as the first key has introduced it: what each computer has to get, unchanged.
CREATE TABLE tap_key (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    content BLOB -- sealed
) STRICT;

-- The notices of the account that this phone has seen, one line for each. The highest version of a notice takes the place
-- of a lower one. A line goes after 30 days, and the time is in the open so that this works without the key.
CREATE TABLE seen_notices (
    number INTEGER PRIMARY KEY,
    at INTEGER NOT NULL,
    content BLOB NOT NULL -- sealed
) STRICT;

-- The keys that Android holds, one for each computer, to prove that this app is a real one. A number is never given
-- twice, also when its line is gone: Android may still have a key under that name. `challenge` is what the key was made for,
-- and by it the end of a pairing finds the key again. It has no index: there are a handful of lines, and a damaged index is
-- only noticed when something is written.
CREATE TABLE release_keys (
    number INTEGER PRIMARY KEY AUTOINCREMENT,
    computer TEXT NOT NULL CHECK (length(computer) = 64 AND computer NOT GLOB '*[^0-9a-f]*'),
    challenge BLOB NOT NULL CHECK (length(challenge) = 32),
    standing TEXT NOT NULL CHECK (standing IN ('offered', 'kept', 'to_delete'))
) STRICT;

-- The few things of the features that must outlive a new version of the app, each under the feature's name: what the person has
-- chosen there, and what a computer was asked to do and hasn't said the end of. What is about a computer goes with it.
CREATE TABLE kept_for_features (
    feature TEXT NOT NULL,
    key TEXT NOT NULL,
    computer TEXT,
    value BLOB NOT NULL,
    PRIMARY KEY (feature, key)
) STRICT;

-- The same for what nobody but this phone may read, such as something that the person has signed. The key of the line isn't sealed.
CREATE TABLE sealed_for_features (
    feature TEXT NOT NULL,
    key TEXT NOT NULL,
    computer TEXT,
    value BLOB NOT NULL, -- sealed
    PRIMARY KEY (feature, key)
) STRICT;

-- The runs of commands with "/" whose end the person hasn't seen yet, one line for each press on "Run". It's written together
-- with its line in `commands`, before anything leaves, and goes when the person has seen how the run has ended. By it a new start
-- finds out what became of the run: the send log, `effects`, knows it, but not which of its lines belongs to which press.
--
-- What belongs to a press stands in the log behind the number `since`, and not behind `until`, if there is one. Behind
-- `mixed_from` it can also belong to another press, because that one was out at the same time. `computer` is the one that the run was
-- sent to, and `fingerprint` its name in the log. `record` is in the form of `phone-commands`.
CREATE TABLE kept_runs (
    press TEXT PRIMARY KEY,
    computer TEXT NOT NULL,
    fingerprint TEXT NOT NULL,
    since INTEGER NOT NULL CHECK (since >= 0),
    until INTEGER CHECK (until >= since),
    mixed_from INTEGER CHECK (mixed_from >= 0),
    record TEXT NOT NULL
) STRICT;

-- The last edition that any draft was given. The line of a draft goes when its words are sent, and a new one in the same field
-- mustn't begin with a number that a screen has seen already.
CREATE TABLE last_edition (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    edition INTEGER NOT NULL CHECK (edition >= 0)
) STRICT;
INSERT INTO last_edition (id, edition) VALUES (1, 0);

-- What is known of a recording, in the form of `phone-voice`. The sound lies in a folder of its own, in a file with the
-- recording's id as its name. A record can hold words that somebody has said. It isn't sealed, as drafts aren't: a recording goes on
-- before the key is open.
CREATE TABLE recordings (
    id TEXT PRIMARY KEY,
    record BLOB NOT NULL
) STRICT;

-- The words that help to understand what is said to a Fonso, as its computer has said them, in the form of `phone-voice`.
CREATE TABLE word_lists (
    computer TEXT NOT NULL,
    fonso TEXT NOT NULL,
    record BLOB NOT NULL,
    PRIMARY KEY (computer, fonso)
) STRICT;

-- The ends of calls with Fonsos that their computers still have to hear of, one line for each call. A line is there before the
-- computer is asked for the call and goes when it has taken the end: a call that nobody ends costs money. `content` is in the form of
-- `phone-call`. Nothing that was said is in a line, and nothing about whom the call was with, so it isn't sealed.
CREATE TABLE call_ends (
    call TEXT PRIMARY KEY,
    computer TEXT NOT NULL,
    content TEXT NOT NULL,
    since INTEGER NOT NULL
) STRICT;
