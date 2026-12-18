ALTER TABLE tracks ADD COLUMN record_name TEXT COLLATE NOCASE
    AS (coalesce(album,'')) VIRTUAL;
ALTER TABLE tracks ADD COLUMN credit TEXT COLLATE NOCASE
    AS (coalesce(nullif(trim(album_artist),''),artist)) VIRTUAL;
ALTER TABLE tracks ADD COLUMN style TEXT COLLATE NOCASE
    AS (coalesce(genre,'')) VIRTUAL;

-- Cache root membership so OFFSET can skip rows directly in the sort index.
ALTER TABLE tracks ADD COLUMN in_library INTEGER NOT NULL DEFAULT 1;
UPDATE tracks SET in_library=0 WHERE NOT EXISTS (
    SELECT 1 FROM folders WHERE instr(tracks.path_key,prefix)=1
);
DROP VIEW library_tracks;
CREATE VIEW library_tracks AS SELECT * FROM tracks WHERE in_library=1;
CREATE TRIGGER root_added AFTER INSERT ON folders BEGIN
    UPDATE tracks SET in_library=1 WHERE in_library=0 AND instr(path_key,new.prefix)=1;
END;
CREATE TRIGGER root_removed AFTER DELETE ON folders BEGIN
    UPDATE tracks SET in_library=0 WHERE instr(path_key,old.prefix)=1
        AND NOT EXISTS (SELECT 1 FROM folders WHERE instr(tracks.path_key,prefix)=1);
END;
CREATE TRIGGER track_moved AFTER UPDATE OF path_key ON tracks BEGIN
    UPDATE tracks SET in_library=EXISTS(SELECT 1 FROM folders WHERE instr(new.path_key,prefix)=1)
        WHERE id=new.id;
END;
CREATE TRIGGER track_outside AFTER INSERT ON tracks
WHEN NOT EXISTS(SELECT 1 FROM folders WHERE instr(new.path_key,prefix)=1) BEGIN
    UPDATE tracks SET in_library=0 WHERE id=new.id;
END;

DROP INDEX tracks_order;
CREATE INDEX tracks_order ON tracks(title COLLATE NOCASE,id) WHERE in_library=1;
CREATE INDEX by_artist ON tracks(artist COLLATE NOCASE,title COLLATE NOCASE,id) WHERE in_library=1;
CREATE INDEX by_album ON tracks(record_name,credit,coalesce(disc_no,1),track_no IS NULL,track_no,title COLLATE NOCASE,id) WHERE in_library=1;
CREATE INDEX by_album_desc ON tracks(record_name DESC,credit DESC,coalesce(disc_no,1),track_no IS NULL,track_no,title COLLATE NOCASE,id) WHERE in_library=1;
CREATE INDEX by_genre ON tracks(style,title COLLATE NOCASE,id) WHERE in_library=1;
CREATE INDEX by_year ON tracks(year,title COLLATE NOCASE,id) WHERE in_library=1;
CREATE INDEX by_added ON tracks(date_added,title COLLATE NOCASE,id) WHERE in_library=1;
CREATE INDEX by_modified ON tracks(mtime,title COLLATE NOCASE,id) WHERE in_library=1;

-- Trigrams preserve substring searches, including matches inside a word.
CREATE VIRTUAL TABLE song_search USING fts5(
    title, artist, album, album_artist, genre, content='tracks', content_rowid='id', tokenize='trigram'
);
INSERT INTO song_search(song_search) VALUES('rebuild');
CREATE TRIGGER search_insert AFTER INSERT ON tracks BEGIN
    INSERT INTO song_search(rowid,title,artist,album,album_artist,genre)
    VALUES(new.id,new.title,new.artist,new.album,new.album_artist,new.genre);
END;
CREATE TRIGGER search_delete AFTER DELETE ON tracks BEGIN
    INSERT INTO song_search(song_search,rowid,title,artist,album,album_artist,genre)
    VALUES('delete',old.id,old.title,old.artist,old.album,old.album_artist,old.genre);
END;
CREATE TRIGGER search_update AFTER UPDATE OF title,artist,album,album_artist,genre ON tracks BEGIN
    INSERT INTO song_search(song_search,rowid,title,artist,album,album_artist,genre)
    VALUES('delete',old.id,old.title,old.artist,old.album,old.album_artist,old.genre);
    INSERT INTO song_search(rowid,title,artist,album,album_artist,genre)
    VALUES(new.id,new.title,new.artist,new.album,new.album_artist,new.genre);
END;
