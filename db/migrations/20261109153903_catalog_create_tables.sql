-- Catalog tables (T-05 Film Database & Where to Watch, T-06 Upcoming Releases; WBS-16.1).
-- Filled by the TMDB importer (WBS-5.1); users never write here. Film and person ids are TMDB
-- ids (kernel::FilmId, kernel::PersonId). Image columns hold TMDB's raw paths ("/abc.jpg"):
-- clients build the CDN URL, we never store images (R-01).
--
-- Two levels of data:
--   * catalog.films: the film list (~100k films), always kept. Search, genre and year filters
--     and film cards use only this table.
--   * catalog.film_details (+ credits, film_providers): full details. Permanent for the top
--     films, Turkish films and films added by the nightly sync; for any other film they are
--     fetched when its page is first opened and deleted after 30 days without a view.

-- pg_trgm: fuzzy, case-insensitive search on titles and names (FR-05.5).
CREATE EXTENSION IF NOT EXISTS pg_trgm;

-- Genres, with TMDB's genre ids.
CREATE TABLE catalog.genres (
    id   integer PRIMARY KEY,
    name text NOT NULL
);

-- The film list. Other areas may reference catalog.films(id); rows are never deleted.
CREATE TABLE catalog.films (
    id             bigint PRIMARY KEY,
    title          text      NOT NULL, -- Turkish title when TMDB has one
    original_title text      NOT NULL,
    -- TMDB's primary release date; the Turkish date is in catalog.releases_tr (FR-06.3).
    release_date   date,
    poster_path    text,
    -- TMDB genre ids (catalog.genres); TMDB's list is fixed, so no per-element foreign key.
    genre_ids      integer[] NOT NULL DEFAULT '{}',
    popularity     real      NOT NULL DEFAULT 0,
    vote_average   real      NOT NULL DEFAULT 0 CHECK (vote_average BETWEEN 0 AND 10),
    vote_count     integer   NOT NULL DEFAULT 0 CHECK (vote_count >= 0),
    synced_at      timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX films_title_trgm_idx ON catalog.films USING gin (title gin_trgm_ops);
CREATE INDEX films_original_title_trgm_idx ON catalog.films USING gin (original_title gin_trgm_ops);
CREATE INDEX films_genre_ids_idx ON catalog.films USING gin (genre_ids);
CREATE INDEX films_release_date_idx ON catalog.films (release_date);
CREATE INDEX films_popularity_idx ON catalog.films (popularity DESC);

-- Full details of a film. A row exists only while the details are stored.
CREATE TABLE catalog.film_details (
    film_id           bigint      PRIMARY KEY REFERENCES catalog.films (id) ON DELETE CASCADE,
    overview          text        NOT NULL DEFAULT '',
    runtime_minutes   integer     CHECK (runtime_minutes > 0),
    original_language text,
    backdrop_path     text,
    -- true: never deleted (top films, Turkish films, films added by the nightly sync).
    -- false: fetched when the page was opened; deleted after 30 days without a view.
    permanent         boolean     NOT NULL DEFAULT false,
    fetched_at        timestamptz NOT NULL DEFAULT now(),
    -- Updated at most once a day per film, not on every view.
    last_viewed_at    timestamptz NOT NULL DEFAULT now()
);

-- Nightly clean-up: non-permanent details not viewed for 30 days.
CREATE INDEX film_details_evictable_idx ON catalog.film_details (last_viewed_at)
    WHERE NOT permanent;

-- People: directors, actors and other crew. People left without credits are removed by the
-- same clean-up that deletes film details.
CREATE TABLE catalog.people (
    id                   bigint PRIMARY KEY,
    name                 text        NOT NULL,
    biography            text        NOT NULL DEFAULT '',
    birthday             date,
    deathday             date,
    known_for_department text,
    profile_path         text,
    popularity           real        NOT NULL DEFAULT 0,
    synced_at            timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX people_name_trgm_idx ON catalog.people USING gin (name gin_trgm_ops);

-- Credits: part of a film's details, deleted with them.
CREATE TABLE catalog.credits (
    id         text    PRIMARY KEY, -- TMDB credit_id
    film_id    bigint  NOT NULL REFERENCES catalog.film_details (film_id) ON DELETE CASCADE,
    person_id  bigint  NOT NULL REFERENCES catalog.people (id) ON DELETE CASCADE,
    kind       text    NOT NULL CHECK (kind IN ('cast', 'crew')),
    character  text,             -- cast only
    department text,             -- crew only, e.g. 'Directing'
    job        text,             -- crew only, e.g. 'Director'
    position   integer NOT NULL DEFAULT 0, -- TMDB billing order, used for "main cast"
    CHECK (kind = 'crew' OR (department IS NULL AND job IS NULL)),
    CHECK (kind = 'cast' OR character IS NULL)
);

-- Film page: cast in billing order, then crew.
CREATE INDEX credits_film_idx ON catalog.credits (film_id, kind, position);
-- Person page filmography and the director / actor filters (FR-05.4, FR-05.6).
CREATE INDEX credits_person_idx ON catalog.credits (person_id, film_id);

-- Watch providers (Netflix, Prime Video, ...), with TMDB's provider ids.
CREATE TABLE catalog.providers (
    id               integer PRIMARY KEY,
    name             text    NOT NULL,
    logo_path        text,
    display_priority integer NOT NULL DEFAULT 0
);

-- Where a film can be watched, per country (FR-05.7, FR-05.10): part of a film's details.
-- TMDB's "flatrate" is stored as 'stream'. No row for a film and country means "Where to
-- watch" is hidden (FR-05.11).
CREATE TABLE catalog.film_providers (
    film_id     bigint  NOT NULL REFERENCES catalog.film_details (film_id) ON DELETE CASCADE,
    country     char(2) NOT NULL CHECK (country ~ '^[A-Z]{2}$'), -- ISO 3166-1, e.g. 'TR'
    kind        text    NOT NULL CHECK (kind IN ('stream', 'rent', 'buy')),
    provider_id integer NOT NULL REFERENCES catalog.providers (id) ON DELETE CASCADE,
    PRIMARY KEY (film_id, country, kind, provider_id)
);

-- Turkish release dates (FR-06.1), on the film list so "Coming Soon" works without details.
-- A film without a row falls back to films.release_date, shown with a label (FR-06.3). The
-- nightly sync overwrites a changed date (FR-06.8).
CREATE TABLE catalog.releases_tr (
    film_id      bigint   PRIMARY KEY REFERENCES catalog.films (id) ON DELETE CASCADE,
    release_date date     NOT NULL,
    -- TMDB release type: 1 premiere, 2 limited theatrical, 3 theatrical, 4 digital, 5 physical, 6 TV.
    release_type smallint NOT NULL CHECK (release_type BETWEEN 1 AND 6)
);

-- "Coming Soon": upcoming films, nearest first (FR-06.2).
CREATE INDEX releases_tr_date_idx ON catalog.releases_tr (release_date);

-- One row per importer run, so failures are visible (FR-05.1, R-02).
CREATE TABLE catalog.import_runs (
    id              uuid        PRIMARY KEY, -- Uuid::now_v7() in Rust
    kind            text        NOT NULL CHECK (kind IN ('initial', 'nightly', 'upcoming')),
    status          text        NOT NULL DEFAULT 'running'
                                CHECK (status IN ('running', 'succeeded', 'failed')),
    started_at      timestamptz NOT NULL DEFAULT now(),
    finished_at     timestamptz,
    films_upserted  integer     NOT NULL DEFAULT 0,
    people_upserted integer     NOT NULL DEFAULT 0,
    error           text,
    CHECK ((status = 'running') = (finished_at IS NULL)),
    CHECK (status = 'failed' OR error IS NULL)
);

CREATE INDEX import_runs_kind_started_idx ON catalog.import_runs (kind, started_at DESC);
