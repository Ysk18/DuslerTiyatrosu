-- Favorite films of the cinema lobby (T-07 Cinema Profile, FR-07.1, FR-07.2; WBS-7.1). Films from
-- the catalogue in the order the user chose (position 1 is shown first). The limit of four comes
-- from the lobby design and is checked in `profile::domain` (MAX_FAVORITES), not here, so
-- changing it needs no migration.
--
-- film_id is ON DELETE RESTRICT (issue #49): catalog deletes only films nobody uses (the Coming
-- Soon clean-up, T-06), so deleting a film with user data fails instead of removing that data.
-- user_id is ON DELETE CASCADE (ADR 0020): deleting an account removes this data (FR-01.19).
CREATE TABLE profile.favorites (
    user_id  uuid     NOT NULL REFERENCES identity.users (id) ON DELETE CASCADE,
    position smallint NOT NULL CHECK (position >= 1),
    film_id  bigint   NOT NULL REFERENCES catalog.films (id) ON DELETE RESTRICT,
    PRIMARY KEY (user_id, position),
    UNIQUE (user_id, film_id)
);

-- What the ON DELETE RESTRICT check of a catalog delete reads (the UNIQUE index starts with
-- user_id, so it does not help a lookup by film alone).
CREATE INDEX favorites_film_id_idx ON profile.favorites (film_id);
