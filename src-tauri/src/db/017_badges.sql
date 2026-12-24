-- Badges the listener has earned. They stay when songs leave the library, and
-- the day is the one the badge was earned on, counted from 1970.
CREATE TABLE badges (
    id TEXT NOT NULL,
    level INTEGER NOT NULL CHECK(level>0),
    day INTEGER NOT NULL,
    PRIMARY KEY(id,level)
) STRICT, WITHOUT ROWID;
