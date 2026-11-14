-- Ratings (T-08 Watch Diary & Reviews, FR-08.2; WBS-8.1). One current rating per user and film;
-- a new rating replaces the older one. They are the input of taste matching (T-09) and
-- recommendations (T-10), which read them through ProfileService, never from this table.
--
-- film_id is ON DELETE RESTRICT (issue #49): catalog never deletes films, so an accidental
-- delete fails instead of silently removing users' data.
-- user_id gets its foreign key to identity.users in a later migration, once identity's tables
-- are on develop (the same approach as recommender's tables).
CREATE TABLE profile.ratings (
    user_id    uuid        NOT NULL,
    film_id    bigint      NOT NULL REFERENCES catalog.films (id) ON DELETE RESTRICT,
    -- Half stars, so every value is exact: 1 = 0.5 stars ... 10 = 5 stars.
    half_stars smallint    NOT NULL CHECK (half_stars BETWEEN 1 AND 10),
    rated_at   timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, film_id)
);

-- A film's ratings, for its average on the film page (FR-08.7).
CREATE INDEX ratings_film_id_idx ON profile.ratings (film_id);
