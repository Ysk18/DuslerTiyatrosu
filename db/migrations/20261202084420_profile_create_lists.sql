-- Custom lists (T-07, FR-07.7; design:
-- docs/superpowers/specs/2026-11-26-profile-api-design.md §8).

CREATE TABLE profile.lists (
    id          uuid        PRIMARY KEY,
    user_id     uuid        NOT NULL REFERENCES identity.users (id) ON DELETE CASCADE,
    title       text        NOT NULL CHECK (char_length(title) BETWEEN 1 AND 100),
    -- Optional; NULL rather than empty.
    description text        CHECK (char_length(description) BETWEEN 1 AND 1000),
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    -- Set when a moderator removes the list (FR-15.6): hidden from everyone but staff.
    removed_at  timestamptz
);

-- A user's lists, newest first; also the index of the user key (ADR 0020).
CREATE INDEX lists_user_id_idx ON profile.lists (user_id, created_at DESC);

-- The films of a list in the owner's order. One row per film: adding a film twice is refused
-- (FR-07.7). Positions start at 1 and may have gaps after a removal; reordering rewrites them.
CREATE TABLE profile.list_films (
    list_id  uuid        NOT NULL REFERENCES profile.lists (id) ON DELETE CASCADE,
    film_id  bigint      NOT NULL REFERENCES catalog.films (id) ON DELETE RESTRICT,
    position integer     NOT NULL CHECK (position >= 1),
    added_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (list_id, film_id)
);

-- Catalog deletes only films nobody uses: the RESTRICT check looks films up by film_id.
CREATE INDEX list_films_film_id_idx ON profile.list_films (film_id);
CREATE INDEX list_films_order_idx ON profile.list_films (list_id, position);
