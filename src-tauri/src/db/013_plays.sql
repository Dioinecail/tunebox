-- One row per listen that got far enough to count. The Home screen ranks
-- favourites and finds neglected music from these. Libraries opened by an early
-- redesign build already have the table; see renumber in mod.rs.
CREATE TABLE IF NOT EXISTS plays (
    id INTEGER PRIMARY KEY,
    track_id INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
    played_at INTEGER NOT NULL DEFAULT (unixepoch())
) STRICT;
CREATE INDEX IF NOT EXISTS plays_by_track ON plays(track_id,played_at);
CREATE INDEX IF NOT EXISTS plays_by_time ON plays(played_at);
