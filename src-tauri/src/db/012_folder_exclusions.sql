CREATE TABLE excluded_folders (prefix TEXT PRIMARY KEY) STRICT;

-- Keep the cached membership flag in sync for imports, Open With and relinks.
DROP TRIGGER root_added;
CREATE TRIGGER root_added AFTER INSERT ON folders BEGIN
    UPDATE tracks SET in_library=1 WHERE in_library=0 AND missing=0
        AND instr(path_key,new.prefix)=1
        AND NOT EXISTS (SELECT 1 FROM excluded_folders WHERE instr(tracks.path_key,prefix)=1);
END;
DROP TRIGGER track_outside;
CREATE TRIGGER track_outside AFTER INSERT ON tracks
WHEN NOT EXISTS(SELECT 1 FROM folders WHERE instr(new.path_key,prefix)=1)
  OR EXISTS(SELECT 1 FROM excluded_folders WHERE instr(new.path_key,prefix)=1) BEGIN
    UPDATE tracks SET in_library=0 WHERE id=new.id;
END;
DROP TRIGGER track_moved;
CREATE TRIGGER track_moved AFTER UPDATE OF path_key,missing ON tracks
WHEN old.path_key<>new.path_key OR (old.missing=1 AND new.missing=0) BEGIN
    UPDATE tracks SET in_library=EXISTS(SELECT 1 FROM folders WHERE instr(new.path_key,prefix)=1)
        AND NOT EXISTS(SELECT 1 FROM excluded_folders WHERE instr(new.path_key,prefix)=1)
        WHERE id=new.id;
END;
