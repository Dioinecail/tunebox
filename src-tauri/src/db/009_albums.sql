-- Identify an album by its album artist when tagged. Tracks from a compilation
-- that only carries per-track artists share an empty owner, so the album is
-- listed once and its artists can be shown together.
ALTER TABLE tracks ADD COLUMN album_owner TEXT COLLATE NOCASE
    AS (coalesce(nullif(trim(album_artist),''),'')) VIRTUAL;

DROP INDEX by_album;
DROP INDEX by_album_desc;
CREATE INDEX by_album ON tracks(record_name,album_owner,coalesce(disc_no,1),track_no IS NULL,track_no,title COLLATE NOCASE,id) WHERE in_library=1;
CREATE INDEX by_album_desc ON tracks(record_name DESC,album_owner DESC,coalesce(disc_no,1),track_no IS NULL,track_no,title COLLATE NOCASE,id) WHERE in_library=1;
