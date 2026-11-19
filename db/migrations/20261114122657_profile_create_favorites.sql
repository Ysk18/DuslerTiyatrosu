-- Favorite films of the cinema lobby (T-07 Cinema Profile, FR-07.1, FR-07.2; WBS-7.1). Films from
-- the catalogue in the order the user chose (position 1 is shown first). The limit of four comes
-- from the lobby design and is checked in `profile::domain` (MAX_FAVORITES), not here, so
-- changing it needs no migration.
--
-- film_id is ON DELETE RESTRICT (issue #49): catalog never deletes films, so an accidental
-- delete fails instead of silently removing users' data.
-- user_id gets its foreign key to identity.users in a later migration, once identity's tables
-- are on develop (the same approach as recommender's tables).
CREATE TABLE profile.favorites (
    user_id  uuid     NOT NULL,
    position smallint NOT NULL CHECK (position >= 1),
    film_id  bigint   NOT NULL REFERENCES catalog.films (id) ON DELETE RESTRICT,
    PRIMARY KEY (user_id, position),
    UNIQUE (user_id, film_id)
);
