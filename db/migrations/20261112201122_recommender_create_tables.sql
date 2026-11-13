-- Recommender tables for taste matching (T-09; WBS-9.1).
--
-- User ids are identity.users ids. The foreign keys to identity.users(id) (ON DELETE CASCADE)
-- are added by a later migration once identity's tables are on develop; until then nothing
-- checks that a user exists.

-- Each user's precomputed "Find your film twin" list (FR-09.1, FR-09.2). Written by the
-- recompute job, read by requests, so a list answers without running the engine.
CREATE TABLE recommender.similarities (
    user_id     uuid        NOT NULL,
    twin_id     uuid        NOT NULL,
    score       real        NOT NULL CHECK (score BETWEEN -1 AND 1),
    computed_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, twin_id),
    CHECK (user_id <> twin_id)
);

CREATE INDEX similarities_user_score_idx ON recommender.similarities (user_id, score DESC);

-- Match requests (FR-09.4). A pending request has declined_at NULL. Approving deletes the
-- request and creates the match; a declined request is kept so it is not shown again.
CREATE TABLE recommender.match_requests (
    requester_id uuid        NOT NULL,
    target_id    uuid        NOT NULL,
    created_at   timestamptz NOT NULL DEFAULT now(),
    declined_at  timestamptz,
    PRIMARY KEY (requester_id, target_id),
    CHECK (requester_id <> target_id)
);

-- Requests waiting for a user's answer.
CREATE INDEX match_requests_target_idx ON recommender.match_requests (target_id, created_at DESC)
    WHERE declined_at IS NULL;

-- Matches (FR-09.4, FR-09.5). One row per pair, stored with the smaller id first.
CREATE TABLE recommender.matches (
    user_a     uuid        NOT NULL,
    user_b     uuid        NOT NULL,
    matched_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (user_a, user_b),
    CHECK (user_a < user_b)
);

CREATE INDEX matches_user_b_idx ON recommender.matches (user_b);

-- Users whose ratings changed since the last recompute (RatingLogged). The job takes and
-- deletes the rows when it starts, so a rating logged during a run is picked up by the next one.
CREATE TABLE recommender.dirty_users (
    user_id   uuid        PRIMARY KEY,
    marked_at timestamptz NOT NULL DEFAULT now()
);

-- The fitted taste model (WBS-9.1; plan part 5). Only the latest version is kept: saving a new
-- one deletes the older rows, and their film and user vectors with them. Numbers are stored as
-- double precision so a loaded model gives exactly the same results as the fitted one.
CREATE TABLE recommender.models (
    version          bigint             GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    fitted_at        timestamptz        NOT NULL DEFAULT now(),
    mean             double precision   NOT NULL,
    user_bias_shrink double precision   NOT NULL,
    -- S_k, largest first; its length is k.
    singular_values  double precision[] NOT NULL,
    ratings_at_fit   bigint             NOT NULL CHECK (ratings_at_fit >= 0)
);

-- Each film the model knows: its bias and its column of V_k^T (k values). film_id is a
-- catalog.films id; no foreign key, so a film removed from the catalog does not block a model.
CREATE TABLE recommender.film_vectors (
    model_version bigint             NOT NULL REFERENCES recommender.models (version) ON DELETE CASCADE,
    position      integer            NOT NULL CHECK (position >= 0),
    film_id       bigint             NOT NULL,
    bias          double precision   NOT NULL,
    direction     double precision[] NOT NULL,
    PRIMARY KEY (model_version, position),
    UNIQUE (model_version, film_id)
);

-- Taste vector of every user with enough ratings (FR-09.1), from the fit or a later fold-in.
-- Twin lists are computed from these at request time (twin_index), not stored.
CREATE TABLE recommender.user_vectors (
    user_id       uuid               PRIMARY KEY,
    model_version bigint             NOT NULL REFERENCES recommender.models (version) ON DELETE CASCADE,
    rating_count  integer            NOT NULL CHECK (rating_count > 0),
    vector        double precision[] NOT NULL,
    updated_at    timestamptz        NOT NULL DEFAULT now()
);
