-- Keep large order snapshots separate from frequently updated checkpoints.
CREATE TABLE queue_orders (
    id INTEGER PRIMARY KEY CHECK(id=1),
    orders TEXT NOT NULL
) STRICT;
CREATE TABLE queue_state (
    id INTEGER PRIMARY KEY CHECK(id=1),
    cursor INTEGER NOT NULL,
    repeat_mode TEXT NOT NULL,
    position_ms INTEGER NOT NULL,
    volume INTEGER NOT NULL CHECK(volume BETWEEN 0 AND 100)
) STRICT;
