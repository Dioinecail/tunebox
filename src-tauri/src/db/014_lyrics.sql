-- Lyrics that were looked up, picked or typed for a song. Lyrics inside the
-- file or in an .lrc beside it are read from there and never copied here.
CREATE TABLE lyrics (
    track_id INTEGER PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK(kind IN ('text','instrumental','none')),
    text TEXT NOT NULL DEFAULT '',
    -- Picked or typed by the listener, so it goes before anything else.
    chosen INTEGER NOT NULL DEFAULT 0,
    checked_at INTEGER NOT NULL DEFAULT (unixepoch())
) STRICT;
