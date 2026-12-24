-- How a song sounds as a row of numbers, so songs can be compared. Made by
-- listening to parts of the file. The data is empty if nothing could be read.
CREATE TABLE sketches (
    track_id INTEGER PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE,
    version INTEGER NOT NULL,
    -- Of the song at the time, to notice when the file holds another one.
    length INTEGER NOT NULL,
    data BLOB NOT NULL
) STRICT;

-- What a catalog says about an artist, and the listener's own picture.
CREATE TABLE artists (
    name TEXT PRIMARY KEY COLLATE NOCASE,
    -- Popular songs, similar artists and where the picture is, as JSON.
    found TEXT,
    -- The downloaded picture, by its hash in the artwork cache.
    picture TEXT,
    checked_at INTEGER,
    chosen BLOB
) STRICT;
