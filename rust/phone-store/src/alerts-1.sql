-- The first version of alerts.db. Once it is on phones it never changes; a new version is a step of its own.
-- Moments are the time of day in Unix milliseconds.

-- The version of the app that has begun the file. Every later one uses it, too.
CREATE TABLE made_by (app TEXT NOT NULL) STRICT;

-- The key that the phone's own keys are sealed with, as Android has wrapped it. At most one line.
CREATE TABLE wrapped_key (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    wrapped BLOB NOT NULL
) STRICT;

-- The phone's private keys for alerts. There are several after the phone has changed its key. The public half stands in the open, so
-- that the app can see at each start whether these are the right ones without asking Android for the key. `name` is what the key is
-- sealed for, and that's the public half, too.
CREATE TABLE phone_keys (
    name TEXT PRIMARY KEY,
    public TEXT NOT NULL,
    sealed BLOB NOT NULL -- sealed
) STRICT, WITHOUT ROWID;

-- The computers that this file has heard of. `pairing` is the number of the newest pairing with one. The line stays when
-- that pairing is over: an answer that was asked for in it can still be on its way, and must find out here that it's late.
CREATE TABLE computers (
    computer TEXT PRIMARY KEY,
    machine TEXT,
    pairing INTEGER NOT NULL,
    is_over INTEGER NOT NULL CHECK (is_over IN (0, 1))
) STRICT, WITHOUT ROWID;

-- The public keys that a computer signs its alerts with. Two computers can have the same one. A key that the computer
-- doesn't name any more has an `unnamed_for`: for how long that has been so for sure, in milliseconds.
CREATE TABLE sender_keys (
    computer TEXT NOT NULL,
    key BLOB NOT NULL CHECK (length(key) = 32),
    key_id BLOB NOT NULL CHECK (length(key_id) = 8),
    unnamed_for INTEGER CHECK (unnamed_for >= 0),
    PRIMARY KEY (computer, key)
) STRICT, WITHOUT ROWID;

-- A removed computer may still send alerts. Remember only its key IDs, not the keys that could open them.
CREATE TABLE removed_senders (
    number INTEGER PRIMARY KEY,
    key_id BLOB NOT NULL UNIQUE CHECK (length(key_id) = 8),
    computer TEXT NOT NULL
) STRICT;

-- Until when `unnamed_for` and each `over_for` are counted, on the clock that begins anew with each start of the phone. At most one line.
CREATE TABLE counted (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    until INTEGER NOT NULL
) STRICT;

-- The newest event of each item. `seen` is when this phone has heard of it.
CREATE TABLE newest (
    computer TEXT NOT NULL,
    item TEXT NOT NULL,
    event INTEGER NOT NULL,
    seen INTEGER NOT NULL,
    PRIMARY KEY (computer, item)
) STRICT, WITHOUT ROWID;

-- Confirmations, which end by the clock of another service than the one they began by. `expires` is missing when the end
-- came first.
CREATE TABLE confirmations (
    computer TEXT NOT NULL,
    item TEXT NOT NULL,
    expires INTEGER,
    ended INTEGER NOT NULL,
    seen INTEGER NOT NULL,
    PRIMARY KEY (computer, item)
) STRICT, WITHOUT ROWID;

-- What a tap on a notification opens. `computer` is missing when nobody can say which one has sent it. `at` is the time of
-- day. `arrived` is the same moment on the clock that begins anew with each start of the phone, and a start of the phone
-- also takes every notification away. So what is on the screen can be compared by it, whoever sets the time of day.
CREATE TABLE tickets (
    number INTEGER PRIMARY KEY,
    ticket BLOB NOT NULL UNIQUE CHECK (length(ticket) = 16),
    tag TEXT NOT NULL,
    computer TEXT,
    kind TEXT NOT NULL,
    target TEXT NOT NULL,
    at INTEGER NOT NULL,
    arrived INTEGER NOT NULL
) STRICT;
CREATE INDEX tickets_by_tag ON tickets (tag);

-- Notifications of computers that aren't paired any more. Nothing is left of them but what it takes to name them: the app can end
-- after a computer was forgotten and before the notification was taken away. `at` is the time of day of that.
CREATE TABLE to_take_away (
    tag TEXT PRIMARY KEY,
    ticket BLOB NOT NULL CHECK (length(ticket) = 16),
    at INTEGER NOT NULL
) STRICT, WITHOUT ROWID;

-- The order of the phone's own keys for alerts, and when each may go. A computer goes on sealing for the key that it was told of last,
-- so an earlier key is needed until nobody can seal for it any more, and seven days longer: Google holds an alert that long for a
-- phone that is switched off.
--
-- The key with the highest number is the newest. `over_for` says for how long nobody can have sealed for an earlier one, counted
-- like `unnamed_for`. It's missing for the newest key, and as long as some computer may still seal for the key.
CREATE TABLE phone_key_order (
    public TEXT PRIMARY KEY,
    number INTEGER NOT NULL UNIQUE,
    over_for INTEGER CHECK (over_for >= 0)
) STRICT, WITHOUT ROWID;

-- What each paired computer knows of the phone's own key, in the pairing with this number.
--   lists: 1 if it takes that key from the phone, and 0 if it never has: then it asks the account's service for the newest one. 2 if it
--          did earlier: then an older version of its program was put back on the computer. That one doesn't look at the key that the
--          newer one had noted, but the note is still there, and counts again after the next update.
--          Missing as long as this file hasn't heard from the computer
--   key:   the public half that it has surely taken last
CREATE TABLE seal_key_taken (
    computer TEXT PRIMARY KEY,
    pairing INTEGER NOT NULL,
    lists INTEGER CHECK (lists IN (0, 1, 2)),
    key TEXT
) STRICT, WITHOUT ROWID;

-- What a computer and this phone alone know, for each key that the computer signs its alerts with. An alert that is sealed with it as
-- well opens only with it.
--
-- A key has one secret at a time, the one with the highest number, and only that is ever named to the computer. An earlier one stays
-- for alerts that are on their way: `over_for` says for how long the computer surely hasn't sealed with it, counted like
-- `unnamed_for`. It's missing for the one that counts, and as long as the computer may still seal with this one.
--
-- `secret_id` is what a computer calls the secret. It's made from it, and tells nothing about it.
CREATE TABLE sender_secrets (
    computer TEXT NOT NULL,
    key BLOB NOT NULL CHECK (length(key) = 32),
    secret_id BLOB NOT NULL CHECK (length(secret_id) = 8),
    number INTEGER NOT NULL,
    sealed BLOB NOT NULL, -- sealed
    over_for INTEGER CHECK (over_for >= 0),
    PRIMARY KEY (computer, key, secret_id)
) STRICT, WITHOUT ROWID;

-- Wherever a key goes, its secrets go with it.
CREATE TRIGGER secrets_go_with_their_key AFTER DELETE ON sender_keys BEGIN
    DELETE FROM sender_secrets WHERE computer = OLD.computer AND key = OLD.key;
END;

-- The files with the Fonsos' finished pictures, because an alert has no time to draw one. A file that a line names can be gone or broken
-- at any time, and then the alert shows without a picture.
CREATE TABLE faces (
    fonso TEXT PRIMARY KEY,
    file TEXT NOT NULL
) STRICT, WITHOUT ROWID;
CREATE INDEX faces_by_file ON faces (file);
