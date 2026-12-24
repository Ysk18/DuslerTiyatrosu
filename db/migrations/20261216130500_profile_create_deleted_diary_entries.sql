-- BG-PROF-14 (UI-071): a deleted diary entry and its review are kept here for the 10-minute
-- Undo, then purged by the hourly job. Restore puts them back with the same ids and timestamps.
-- Nothing else reads this table.
CREATE TABLE profile.deleted_diary_entries (
    id                 uuid        PRIMARY KEY,
    user_id            uuid        NOT NULL REFERENCES identity.users (id) ON DELETE CASCADE,
    film_id            bigint      NOT NULL REFERENCES catalog.films (id) ON DELETE RESTRICT,
    watched_on         date        NOT NULL,
    half_stars         smallint    CHECK (half_stars BETWEEN 1 AND 10),
    rewatch            boolean     NOT NULL,
    created_at         timestamptz NOT NULL,
    review_id          uuid,
    review_body        text        CHECK (char_length(review_body) BETWEEN 1 AND 5000),
    review_spoiler     boolean,
    review_created_at  timestamptz,
    review_updated_at  timestamptz,
    review_removed_at  timestamptz,
    deleted_at         timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX deleted_diary_entries_user_idx ON profile.deleted_diary_entries (user_id, deleted_at);
CREATE INDEX deleted_diary_entries_film_idx ON profile.deleted_diary_entries (film_id);
CREATE INDEX deleted_diary_entries_deleted_at_idx ON profile.deleted_diary_entries (deleted_at);
