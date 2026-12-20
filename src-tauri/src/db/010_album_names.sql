-- An album is one title. Tracks tagged with different album artists (or none)
-- still belong to the same album, so identify and order albums by name alone.
DROP INDEX by_album;
DROP INDEX by_album_desc;
ALTER TABLE tracks DROP COLUMN album_owner;
ALTER TABLE tracks DROP COLUMN credit;
CREATE INDEX by_album ON tracks(record_name,coalesce(disc_no,1),track_no IS NULL,track_no,title COLLATE NOCASE,id) WHERE in_library=1;
CREATE INDEX by_album_desc ON tracks(record_name DESC,coalesce(disc_no,1),track_no IS NULL,track_no,title COLLATE NOCASE,id) WHERE in_library=1;
