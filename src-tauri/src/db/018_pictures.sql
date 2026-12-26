-- Pictures the listener has used on their page, to go back to them. The ones in
-- use are kept in the profile itself.
CREATE TABLE profile_pictures (
    id INTEGER PRIMARY KEY,
    banner INTEGER NOT NULL CHECK(banner IN (0,1)),
    jpeg BLOB NOT NULL,
    -- Counts up. The highest was chosen last.
    used INTEGER NOT NULL
) STRICT;
INSERT INTO profile_pictures(banner,jpeg,used) SELECT 0,picture,1 FROM profile WHERE picture IS NOT NULL;
INSERT INTO profile_pictures(banner,jpeg,used) SELECT 1,banner,1 FROM profile WHERE banner IS NOT NULL;
