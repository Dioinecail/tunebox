CREATE TABLE tags (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL CHECK(length(name) BETWEEN 1 AND 64),
    name_key TEXT NOT NULL UNIQUE,
    color TEXT
) STRICT;
CREATE TABLE track_tags (
    track_id INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
    tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY(track_id,tag_id)
) STRICT;
CREATE TABLE playlist_tags (
    playlist_id INTEGER NOT NULL REFERENCES playlists(id) ON DELETE CASCADE,
    tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY(playlist_id,tag_id)
) STRICT;
CREATE INDEX tracks_for_tag ON track_tags(tag_id,track_id);
CREATE INDEX playlists_for_tag ON playlist_tags(tag_id,playlist_id);

-- Maintain search and ordering projections in the same transaction as edits.
ALTER TABLE tracks ADD COLUMN custom_tags TEXT NOT NULL DEFAULT '';
ALTER TABLE tracks ADD COLUMN tag_sort_key TEXT;
CREATE INDEX by_tag ON tracks(tag_sort_key IS NULL,tag_sort_key,title COLLATE NOCASE,id) WHERE in_library=1;
CREATE INDEX by_tag_desc ON tracks(tag_sort_key IS NULL,tag_sort_key DESC,title COLLATE NOCASE,id) WHERE in_library=1;
CREATE VIEW track_tag_summary AS
    SELECT track_id, min(name_key) AS first_key,
           group_concat(name,char(10) ORDER BY name_key) AS names
    FROM track_tags JOIN tags ON tags.id=tag_id GROUP BY track_id;
CREATE TRIGGER tag_assigned AFTER INSERT ON track_tags BEGIN
    UPDATE tracks SET (tag_sort_key,custom_tags)=(
        SELECT first_key,names FROM track_tag_summary WHERE track_id=new.track_id
    ) WHERE id=new.track_id;
END;
CREATE TRIGGER tag_removed AFTER DELETE ON track_tags BEGIN
    UPDATE tracks SET tag_sort_key=(SELECT first_key FROM track_tag_summary WHERE track_id=old.track_id),
        custom_tags=coalesce((SELECT names FROM track_tag_summary WHERE track_id=old.track_id),'')
    WHERE id=old.track_id;
END;
CREATE TRIGGER tag_renamed AFTER UPDATE OF name ON tags WHEN old.name<>new.name BEGIN
    UPDATE tracks SET (tag_sort_key,custom_tags)=(
        SELECT first_key,names FROM track_tag_summary WHERE track_id=tracks.id
    ) WHERE id IN (SELECT track_id FROM track_tags WHERE tag_id=new.id);
END;

DROP TRIGGER search_insert;
DROP TRIGGER search_delete;
DROP TRIGGER search_update;
DROP TABLE song_search;
CREATE VIRTUAL TABLE song_search USING fts5(
    title,artist,album,album_artist,genre,custom_tags,content='tracks',content_rowid='id',tokenize='trigram'
);
INSERT INTO song_search(song_search) VALUES('rebuild');
CREATE TRIGGER search_insert AFTER INSERT ON tracks BEGIN
    INSERT INTO song_search(rowid,title,artist,album,album_artist,genre,custom_tags)
    VALUES(new.id,new.title,new.artist,new.album,new.album_artist,new.genre,new.custom_tags);
END;
CREATE TRIGGER search_delete AFTER DELETE ON tracks BEGIN
    INSERT INTO song_search(song_search,rowid,title,artist,album,album_artist,genre,custom_tags)
    VALUES('delete',old.id,old.title,old.artist,old.album,old.album_artist,old.genre,old.custom_tags);
END;
CREATE TRIGGER search_update AFTER UPDATE OF title,artist,album,album_artist,genre,custom_tags ON tracks BEGIN
    INSERT INTO song_search(song_search,rowid,title,artist,album,album_artist,genre,custom_tags)
    VALUES('delete',old.id,old.title,old.artist,old.album,old.album_artist,old.genre,old.custom_tags);
    INSERT INTO song_search(rowid,title,artist,album,album_artist,genre,custom_tags)
    VALUES(new.id,new.title,new.artist,new.album,new.album_artist,new.genre,new.custom_tags);
END;
