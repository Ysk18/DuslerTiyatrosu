-- Watchlist (T-08 Watch Diary & Reviews, FR-08.6; WBS-8.1): films a user wants to watch. It is
-- shown on the profile, newest first (FR-07.5), and read in bulk for the release reminders of
-- T-06 (FR-06.7), always through ProfileService.
--
-- film_id is ON DELETE RESTRICT (issue #49): catalog deletes only films nobody uses (the Coming
-- Soon clean-up, T-06), so deleting a film with user data fails instead of removing that data.
-- user_id is ON DELETE CASCADE (ADR 0020): deleting an account removes this data (FR-01.19).
CREATE TABLE profile.watchlist (
    user_id  uuid        NOT NULL REFERENCES identity.users (id) ON DELETE CASCADE,
    film_id  bigint      NOT NULL REFERENCES catalog.films (id) ON DELETE RESTRICT,
    -- clock_timestamp(), not now(): films added in one transaction still get their own order.
    added_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (user_id, film_id)
);

-- Who waits for a film, for the release reminders (FR-06.7).
CREATE INDEX watchlist_film_id_idx ON profile.watchlist (film_id);
