CREATE TABLE playlists (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL CHECK(length(name) BETWEEN 1 AND 100),
    name_key TEXT NOT NULL UNIQUE
) STRICT;
CREATE TABLE playlist_tracks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    playlist_id INTEGER NOT NULL REFERENCES playlists(id) ON DELETE CASCADE,
    track_id INTEGER NOT NULL REFERENCES tracks(id),
    position INTEGER NOT NULL,
    UNIQUE(playlist_id,position)
) STRICT;
CREATE INDEX playlist_references ON playlist_tracks(track_id);

-- A new path may already have been queued while hashing was in progress.
-- Keep its provisional ID reserved and resolve it to the original track.
ALTER TABLE tracks ADD COLUMN redirect INTEGER REFERENCES tracks(id);
ALTER TABLE tracks ADD COLUMN standalone INTEGER NOT NULL DEFAULT 0;
ALTER TABLE tracks ADD COLUMN pending_move INTEGER NOT NULL DEFAULT 0;
CREATE INDEX move_candidates ON tracks(size,duration_ms,content_hash) WHERE redirect IS NULL;
CREATE INDEX redirects ON tracks(redirect) WHERE redirect IS NOT NULL;
CREATE VIEW playable_tracks AS SELECT * FROM tracks
    WHERE redirect IS NULL AND (in_library=1 OR standalone=1);
