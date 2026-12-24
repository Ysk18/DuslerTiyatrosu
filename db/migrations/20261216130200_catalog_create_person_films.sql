-- A person's films from TMDB's movie_credits (person page, UI-113): every credited film that is in
-- catalog.films, not only films with stored details. Replaced on each person fetch.
CREATE TABLE catalog.person_films (
    person_id bigint NOT NULL REFERENCES catalog.people (id) ON DELETE CASCADE,
    film_id   bigint NOT NULL REFERENCES catalog.films (id) ON DELETE CASCADE,
    role      text   NOT NULL CHECK (role IN ('director', 'cast')),
    character text,
    CHECK (role = 'cast' OR character IS NULL),
    PRIMARY KEY (person_id, role, film_id)
);
-- The upcoming clean-up deletes films; the cascade looks rows up by film.
CREATE INDEX person_films_film_idx ON catalog.person_films (film_id);
-- NULL: not fetched yet; refetched after 30 days.
ALTER TABLE catalog.people ADD COLUMN filmography_fetched_at timestamptz;
