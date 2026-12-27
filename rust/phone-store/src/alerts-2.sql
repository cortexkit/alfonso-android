-- A date from the computer cannot say how long ago this phone heard that a confirmation ended.
DROP TABLE confirmations;
CREATE TABLE confirmations (
    computer TEXT NOT NULL,
    item TEXT NOT NULL,
    ended_at INTEGER NOT NULL,
    PRIMARY KEY (computer, item)
) STRICT, WITHOUT ROWID;
