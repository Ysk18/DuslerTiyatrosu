-- Watch diary (T-08 Watch Diary & Reviews, FR-08.1, FR-08.4, FR-08.5; WBS-8.1). One row per
-- viewing, so the same film can be logged again ("rewatch"). The rating given in a log is kept
-- with the entry; the user's current rating of the film is in profile.ratings.
--
-- film_id is ON DELETE RESTRICT (issue #49): catalog deletes only films nobody uses (the Coming
-- Soon clean-up, T-06), so deleting a film with user data fails instead of removing that data.
-- user_id is ON DELETE CASCADE (ADR 0020): deleting an account removes this data (FR-01.19).
CREATE TABLE profile.diary_entries (
    id         uuid        PRIMARY KEY,
    user_id    uuid        NOT NULL REFERENCES identity.users (id) ON DELETE CASCADE,
    film_id    bigint      NOT NULL REFERENCES catalog.films (id) ON DELETE RESTRICT,
    watched_on date        NOT NULL,
    -- Half stars as in profile.ratings (1 = 0.5 stars … 10 = 5 stars); NULL: no rating in this log.
    half_stars smallint    CHECK (half_stars BETWEEN 1 AND 10),
    rewatch    boolean     NOT NULL DEFAULT false,
    -- clock_timestamp(): entries of the same day keep the order they were logged in.
    created_at timestamptz NOT NULL DEFAULT clock_timestamp()
);

-- A user's diary, newest viewing first (FR-08.5).
CREATE INDEX diary_entries_user_watched_idx
    ON profile.diary_entries (user_id, watched_on DESC, created_at DESC);

-- A film's diary entries; also what the ON DELETE RESTRICT check of a catalog delete reads.
CREATE INDEX diary_entries_film_id_idx ON profile.diary_entries (film_id);
