-- Recommendations (T-10, WBS-10.1; design: docs/superpowers/specs/2026-11-16-recommender-recommendations-design.md).

-- A stored model has no rater counts, so it is dropped (with its vectors); the next job run
-- fits a new one from the ratings.
DELETE FROM recommender.models;

-- How many users rated each film at the fit. "For you" and group suggestions list only films
-- with at least MIN_FILM_RATERS raters.
ALTER TABLE recommender.film_vectors
    ADD COLUMN raters integer NOT NULL CHECK (raters > 0);

-- "People who liked this also liked" (FR-10.2), counted at each fit: for film_id, the films most
-- often rated at least HIGH_RATING by the users who rated film_id at least HIGH_RATING. Kept with
-- the model and dropped with it, like the vectors. film_id and other_film_id are catalog.films
-- ids; no foreign key, as for film_vectors.
CREATE TABLE recommender.also_liked (
    model_version bigint   NOT NULL REFERENCES recommender.models (version) ON DELETE CASCADE,
    film_id       bigint   NOT NULL,
    -- 0 is the first film of the list.
    rank          smallint NOT NULL CHECK (rank >= 0),
    other_film_id bigint   NOT NULL,
    -- Users who liked both films; at least MIN_FILM_RATERS.
    likers        integer  NOT NULL CHECK (likers > 0),
    PRIMARY KEY (model_version, film_id, rank)
);
