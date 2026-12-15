CREATE TABLE folders (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    path TEXT NOT NULL,
    prefix TEXT NOT NULL UNIQUE
) STRICT;

CREATE TABLE tracks (
    id INTEGER PRIMARY KEY,
    path TEXT NOT NULL,
    path_key TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    artist TEXT NOT NULL,
    album TEXT,
    album_artist TEXT,
    genre TEXT,
    year INTEGER,
    track_no INTEGER,
    disc_no INTEGER,
    duration_ms INTEGER,
    size INTEGER NOT NULL,
    mtime INTEGER NOT NULL,
    date_added INTEGER NOT NULL DEFAULT (unixepoch()),
    missing INTEGER NOT NULL DEFAULT 0,
    content_hash BLOB,
    tag_error TEXT
) STRICT;

CREATE INDEX tracks_order ON tracks(title COLLATE NOCASE, id);
CREATE INDEX unhashed ON tracks(id) WHERE content_hash IS NULL AND missing = 0;

-- Prefixes include the trailing slash. Membership is independent of scan order.
CREATE VIEW library_tracks AS
SELECT * FROM tracks t WHERE EXISTS (
    SELECT 1 FROM folders f WHERE instr(t.path_key, f.prefix) = 1
);
