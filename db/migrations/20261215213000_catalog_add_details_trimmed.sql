-- The clean-up of details nobody opens (SR-11) keeps the row with the runtime and the film's
-- director credits: other areas read both (profile's yearly statistics, the end of a Movie Night).
-- true: the texts, cast, other crew and providers are gone, and the film's page fetches them again
-- when it is opened.
ALTER TABLE catalog.film_details ADD COLUMN trimmed boolean NOT NULL DEFAULT false;

-- What is left for the clean-up: trimmed rows are done.
DROP INDEX catalog.film_details_evictable_idx;
CREATE INDEX film_details_evictable_idx ON catalog.film_details (last_viewed_at)
    WHERE NOT permanent AND NOT trimmed;
