-- The listener's own page. How it is laid out is up to the interface, which
-- keeps that as JSON.
CREATE TABLE profile (
    id INTEGER PRIMARY KEY CHECK(id=1),
    name TEXT NOT NULL DEFAULT '' CHECK(length(name)<=60),
    about TEXT NOT NULL DEFAULT '' CHECK(length(about)<=160),
    layout TEXT CHECK(length(layout)<=8000),
    picture BLOB,
    banner BLOB
) STRICT;
INSERT INTO profile(id) VALUES(1);
