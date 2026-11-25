-- Favorite films of the cinema lobby (T-07 Cinema Profile, FR-07.1, FR-07.2; WBS-7.1). Films from
-- the catalogue in the order the user chose (position 1 is shown first). The limit of four comes
-- from the lobby design and is checked in `profile::domain` (MAX_FAVORITES), not here, so
-- changing it needs no migration.
--
-- film_id is ON DELETE RESTRICT (issue #49): catalog never deletes films, so an accidental
-- delete fails instead of silently removing users' data.
-- user_id is ON DELETE CASCADE (ADR 0020): deleting an account removes this data (FR-01.19).
CREATE TABLE profile.favorites (
    user_id  uuid     NOT NULL REFERENCES identity.users (id) ON DELETE CASCADE,
    position smallint NOT NULL CHECK (position >= 1),
    film_id  bigint   NOT NULL REFERENCES catalog.films (id) ON DELETE RESTRICT,
    PRIMARY KEY (user_id, position),
    UNIQUE (user_id, film_id)
);
