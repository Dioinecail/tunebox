ALTER TABLE tracks ADD COLUMN art_hash TEXT;
ALTER TABLE tracks ADD COLUMN art_stamp TEXT;
CREATE INDEX cached_art ON tracks(art_hash) WHERE art_hash IS NOT NULL;
CREATE TRIGGER invalidate_art AFTER UPDATE OF path,mtime,size,missing ON tracks
WHEN old.path<>new.path OR old.mtime<>new.mtime OR old.size<>new.size OR old.missing<>new.missing
BEGIN
    UPDATE tracks SET art_hash=NULL,art_stamp=NULL WHERE id=new.id;
END;
