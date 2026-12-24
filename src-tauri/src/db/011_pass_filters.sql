-- Existing profiles have no cutoff filters. Keep their ten-band layout intact.
ALTER TABLE eq_profiles ADD COLUMN pass_filters TEXT
    CHECK(pass_filters IS NULL OR json_valid(pass_filters));
