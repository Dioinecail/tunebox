CREATE TABLE eq_profiles (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL CHECK(length(name) BETWEEN 1 AND 64),
    name_key TEXT NOT NULL UNIQUE,
    layout_version INTEGER NOT NULL,
    preamp REAL NOT NULL CHECK(preamp BETWEEN -24 AND 12),
    bands TEXT NOT NULL CHECK(json_valid(bands) AND json_array_length(bands) = 10)
) STRICT;
