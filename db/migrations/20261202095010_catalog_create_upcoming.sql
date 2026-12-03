-- "Coming Soon" and release reminders (T-06, WBS-6.1; design:
-- docs/superpowers/specs/2026-11-25-catalog-upcoming-releases-design.md).

-- Films the upcoming sync tracks: tonight's "Coming Soon" list (`listed`) and films it still
-- refreshes from TMDB every night (§4.2). A film the sync inserted into catalog.films
-- (`added_by_sync`) is the only kind of film row catalog may delete, and only when nobody uses
-- it: every other area's key to catalog.films is ON DELETE RESTRICT (§5, db/CLAUDE.md).
CREATE TABLE catalog.upcoming_films (
    film_id        bigint  PRIMARY KEY REFERENCES catalog.films (id) ON DELETE CASCADE,
    listed         boolean NOT NULL,
    added_by_sync  boolean NOT NULL,
    last_listed_on date    NOT NULL
);

-- "Coming Soon" reads only tonight's list.
CREATE INDEX upcoming_films_listed_idx ON catalog.upcoming_films (film_id) WHERE listed;

-- One release reminder per film (FR-06.7, FR-06.8): the row is written in the transaction
-- that decides to publish ReleaseUpcoming, so a second run on the same day publishes nothing.
CREATE TABLE catalog.release_reminders (
    film_id      bigint      PRIMARY KEY REFERENCES catalog.films (id) ON DELETE CASCADE,
    release_date date        NOT NULL,
    published_at timestamptz NOT NULL DEFAULT now()
);
