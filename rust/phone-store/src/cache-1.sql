-- cache.db has one version for each version of the app and is never brought from one to the next, so this may change. `tests/files/cache-1.db`
-- is a file with these tables, and it's made anew then.

-- The version of the app that has made the file.
CREATE TABLE made_by (app TEXT NOT NULL) STRICT;

-- When a computer has answered last, in Unix milliseconds.
CREATE TABLE computers (
    computer TEXT PRIMARY KEY,
    last_answer INTEGER NOT NULL
) STRICT, WITHOUT ROWID;

-- What a computer said last, as it said it.
CREATE TABLE parts (
    computer TEXT NOT NULL,
    part TEXT NOT NULL,
    body BLOB NOT NULL,
    PRIMARY KEY (computer, part)
) STRICT;

-- The last board of a Fonso, as its computer said it. There is one for each Fonso and not one for each computer: a Fonso
-- that has moved has its board on the new computer, and the old one would only be older.
CREATE TABLE boards (
    fonso TEXT PRIMARY KEY,
    computer TEXT NOT NULL,
    version TEXT,
    body BLOB NOT NULL,
    -- Until when it was surely so, in Unix milliseconds of the phone.
    seen_at INTEGER NOT NULL,
    -- When the board had last changed, in the word of the computer's list of its Fonsos.
    listed_at INTEGER,
    -- The higher, the later it was shown or read.
    used INTEGER NOT NULL
) STRICT;

-- The last state of a review, which is what a computer calls the notes on a document with their answers. A document can have
-- several. The record is in the form of `phone-notes`.
CREATE TABLE reviews (
    review TEXT NOT NULL,
    document TEXT NOT NULL,
    computer TEXT NOT NULL,
    -- The higher, the later it was written.
    used INTEGER NOT NULL,
    record BLOB NOT NULL,
    PRIMARY KEY (document, review)
) STRICT;

-- The newest events of the rooms that were opened last, in the words of `phone-rooms`. Several computers can have the same
-- room, and its events are the same on each.
CREATE TABLE rooms (
    room TEXT PRIMARY KEY,
    computer TEXT NOT NULL,
    body BLOB NOT NULL,
    -- The higher, the later it was opened.
    used INTEGER NOT NULL
) STRICT;

-- What a computer has last said about what may be done there without asking, in the form of `phone-permissions`. It's read when
-- the page of the permissions is opened, and not at the start.
CREATE TABLE permissions (
    computer TEXT PRIMARY KEY,
    list BLOB NOT NULL
) STRICT;

-- What is known of each file in the folder of documents, in the form of `phone-documents`: where it came from, and when it was
-- opened last. It's read when the first document or chat is opened, or a moment after the start.
CREATE TABLE documents (
    file TEXT PRIMARY KEY,
    note BLOB NOT NULL
) STRICT;

-- Which pages of the web that Fonsos made may run fully, because the person has said so. It's one value for all of them, in the
-- form of `phone-documents`. When it's lost, the person is asked again.
CREATE TABLE run_fully (
    only_one INTEGER PRIMARY KEY CHECK (only_one = 1),
    list BLOB NOT NULL
) STRICT;

-- What the merge of several computers remembers. `about` is a Fonso or a room, and `computer` is empty where none
-- belongs to the entry.
CREATE TABLE memory (
    kind TEXT NOT NULL,
    about TEXT NOT NULL,
    computer TEXT NOT NULL,
    number INTEGER NOT NULL,
    PRIMARY KEY (kind, about, computer)
) STRICT, WITHOUT ROWID;

-- What the Fonsos' pictures are drawn from, 16 KB each. The bytes come last: SQLite reads a row from its beginning, and
-- when the app starts it needs everything but them.
CREATE TABLE genomes (
    fingerprint TEXT PRIMARY KEY,
    -- Red, green and blue as one number. NULL until it was worked out.
    color INTEGER,
    -- The higher, the later it was used.
    used INTEGER NOT NULL,
    genome BLOB NOT NULL
) STRICT;

-- The chats that were open, up to half a megabyte each. The bytes come last here, too.
CREATE TABLE chats (
    page TEXT PRIMARY KEY,
    harness TEXT NOT NULL,
    session TEXT NOT NULL,
    computer TEXT,
    -- The higher, the later it was opened or kept.
    used INTEGER NOT NULL,
    -- How many bytes the chat has, so that nobody has to look at them for that.
    size INTEGER NOT NULL,
    chat BLOB NOT NULL
) STRICT;

-- What the features keep only to save a moment, each under its name and with a limit of its own.
CREATE TABLE kept_for_features (
    feature TEXT NOT NULL,
    key TEXT NOT NULL,
    -- The computer that it's about, if it's about one.
    computer TEXT,
    -- The higher, the later it was written or read.
    used INTEGER NOT NULL,
    size INTEGER NOT NULL,
    value BLOB NOT NULL,
    PRIMARY KEY (feature, key)
) STRICT;

-- The cards that the makers of the tools have drawn for their calls. They belong to no computer: the same version of a tool has the same card
-- everywhere.

-- What a maker has for a version of a tool. The body comes last, because a start of the app reads everything but it.
CREATE TABLE card_views (
    pin TEXT PRIMARY KEY,
    -- How often the maker has made it better.
    revision INTEGER NOT NULL,
    -- The templates that it names, by their digests: the one of its row and the one of its page.
    row_template TEXT,
    page_template TEXT,
    -- The higher, the later it was used.
    used INTEGER NOT NULL,
    body BLOB NOT NULL
) STRICT;

-- The templates, which never change.
CREATE TABLE card_templates (
    digest TEXT PRIMARY KEY,
    template BLOB NOT NULL
) STRICT;
