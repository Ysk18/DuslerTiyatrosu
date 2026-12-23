-- #467: the word list entries a filter flag matched, as they were when the flag was made, so the
-- queue panel can say "English list · matched ... (whole word) · Flag" after the list changed.
-- Only list entries are kept, never more of the text; a flag of links or spam patterns has none,
-- and flags stored before this migration have none either.
CREATE TABLE moderation.flag_matches (
    flag_id  uuid     NOT NULL REFERENCES moderation.flags (id) ON DELETE CASCADE,
    -- The order the filter met the entries in.
    position smallint NOT NULL CHECK (position >= 0),
    -- NULL only for a filter built without lists (tests).
    list     text     CHECK (list IN ('en', 'tr')),
    entry    text     NOT NULL CHECK (entry <> ''),
    how      text     NOT NULL CHECK (how IN ('whole_word', 'phrase')),
    action   text     NOT NULL CHECK (action IN ('block', 'flag')),
    PRIMARY KEY (flag_id, position)
);
