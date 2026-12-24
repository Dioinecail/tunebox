-- One row per listen that got far enough to count. The Home screen ranks
-- favourites and finds neglected music from these.
CREATE TABLE plays (
    id INTEGER PRIMARY KEY,
    track_id INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
    played_at INTEGER NOT NULL DEFAULT (unixepoch())
) STRICT;
CREATE INDEX plays_by_track ON plays(track_id,played_at);
CREATE INDEX plays_by_time ON plays(played_at);
