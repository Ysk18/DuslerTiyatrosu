-- Movie Nights and Film Events (T-13, T-14). Design: docs/superpowers/specs/2026-11-19-screenings-design.md,
-- section 3. Rooms belong to chat, so `room_id` has no foreign key (only identity.users and
-- catalog.films may be referenced, db/CLAUDE.md).
--
-- Users (ADR 0020): a user's own rows (participation, votes, ticket marks) cascade with the
-- account. Nights, events and candidates the user created are shared with others and stay:
-- `created_by` / `added_by` become NULL and the `*_name` snapshot keeps showing who it was.
-- Films are referenced with ON DELETE RESTRICT (db/CLAUDE.md, issue #49).

CREATE TABLE screenings.movie_nights (
    id               uuid        PRIMARY KEY,
    room_id          uuid        NOT NULL,
    created_by       uuid        REFERENCES identity.users (id) ON DELETE SET NULL,
    created_by_name  text        NOT NULL,
    title            text        CHECK (char_length(title) BETWEEN 1 AND 80),
    -- UTC; clients send their offset (NFR-34). N1's "now <" parts are checked by the service.
    starts_at        timestamptz NOT NULL,
    voting_deadline  timestamptz NOT NULL,
    state            text        NOT NULL DEFAULT 'voting'
                                 CHECK (state IN ('voting', 'awaiting_pick', 'scheduled',
                                                  'live', 'ended', 'cancelled')),
    winner_film_id   bigint      REFERENCES catalog.films (id) ON DELETE RESTRICT,
    ends_at          timestamptz, -- starts_at + runtime, stored with the winner (V6)
    time_changed_at  timestamptz, -- the card's "time changed" flag (FR-13.10)
    cancel_reason    text        CHECK (cancel_reason IN ('creator', 'room_moderator',
                                                          'no_participants', 'no_film',
                                                          'room_closed', 'moderation')),
    vote_reminder_at timestamptz, -- job step done (FR-13.12, NFR-33)
    removed_at       timestamptz, -- hidden by moderation from everyone but staff (FR-15.6)
    created_at       timestamptz NOT NULL DEFAULT clock_timestamp(),
    CHECK (voting_deadline < starts_at),
    CHECK ((state = 'cancelled') = (cancel_reason IS NOT NULL)),
    CHECK ((winner_film_id IS NULL) = (ends_at IS NULL)),
    CHECK (state NOT IN ('scheduled', 'live', 'ended') OR winner_film_id IS NOT NULL),
    CHECK (state NOT IN ('voting', 'awaiting_pick') OR winner_film_id IS NULL)
);

-- The room's nights, newest first.
CREATE INDEX movie_nights_room_idx ON screenings.movie_nights (room_id, created_at DESC);
CREATE INDEX movie_nights_created_by_idx ON screenings.movie_nights (created_by)
    WHERE created_by IS NOT NULL;
-- The minute job (design J1): voting reaching its deadline, and starts and ends coming due.
CREATE INDEX movie_nights_voting_idx ON screenings.movie_nights (voting_deadline)
    WHERE state = 'voting';
CREATE INDEX movie_nights_due_idx ON screenings.movie_nights (starts_at)
    WHERE state IN ('awaiting_pick', 'scheduled', 'live');

CREATE TABLE screenings.night_participants (
    night_id  uuid        NOT NULL REFERENCES screenings.movie_nights (id) ON DELETE CASCADE,
    user_id   uuid        NOT NULL REFERENCES identity.users (id) ON DELETE CASCADE,
    joined_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (night_id, user_id)
);

CREATE INDEX night_participants_user_idx ON screenings.night_participants (user_id);

CREATE TABLE screenings.night_candidates (
    night_id      uuid        NOT NULL REFERENCES screenings.movie_nights (id) ON DELETE CASCADE,
    film_id       bigint      NOT NULL REFERENCES catalog.films (id) ON DELETE RESTRICT,
    source        text        NOT NULL CHECK (source IN ('suggested', 'added')),
    -- Who added the film (C2); a suggestion has nobody. The pair check follows the name, so
    -- deleting the account does not break it (db/CLAUDE.md).
    added_by      uuid        REFERENCES identity.users (id) ON DELETE SET NULL,
    added_by_name text,
    added_at      timestamptz NOT NULL DEFAULT clock_timestamp(), -- "added first" (FR-13.7)
    PRIMARY KEY (night_id, film_id),
    CHECK ((source = 'added') = (added_by_name IS NOT NULL))
);

CREATE INDEX night_candidates_added_by_idx ON screenings.night_candidates (added_by)
    WHERE added_by IS NOT NULL;

-- A vote needs a participant and a candidate: leaving the night, deleting the account (through
-- the participant row) or removing an unvoted suggestion (C3) takes the votes with it.
CREATE TABLE screenings.night_votes (
    night_id uuid        NOT NULL,
    film_id  bigint      NOT NULL,
    user_id  uuid        NOT NULL,
    yes      boolean     NOT NULL,
    voted_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (night_id, film_id, user_id),
    FOREIGN KEY (night_id, film_id)
        REFERENCES screenings.night_candidates (night_id, film_id) ON DELETE CASCADE,
    FOREIGN KEY (night_id, user_id)
        REFERENCES screenings.night_participants (night_id, user_id) ON DELETE CASCADE
);

CREATE INDEX night_votes_participant_idx ON screenings.night_votes (night_id, user_id);

CREATE TABLE screenings.film_events (
    id              uuid        PRIMARY KEY,
    room_id         uuid        NOT NULL,
    created_by      uuid        REFERENCES identity.users (id) ON DELETE SET NULL,
    created_by_name text        NOT NULL,
    film_id         bigint      NOT NULL REFERENCES catalog.films (id) ON DELETE RESTRICT,
    starts_at       timestamptz NOT NULL,
    venue_name      text        NOT NULL CHECK (char_length(venue_name) BETWEEN 1 AND 100),
    venue_address   text        NOT NULL CHECK (char_length(venue_address) BETWEEN 1 AND 200),
    -- Links pass moderation's link check first (FR-15.3); these CHECKs only back it up.
    festival_url    text        CHECK (festival_url ~ '^https://' AND char_length(festival_url) <= 2048),
    ticket_url      text        CHECK (ticket_url ~ '^https://' AND char_length(ticket_url) <= 2048),
    note            text        CHECK (char_length(note) BETWEEN 1 AND 500),
    changed_at      timestamptz, -- "changed" on the card and the ticket card (FR-14.6)
    cancelled_at    timestamptz,
    cancel_reason   text        CHECK (cancel_reason IN ('creator', 'room_moderator',
                                                         'room_closed', 'moderation')),
    reminder_at     timestamptz, -- 24-hour reminder sent (FR-14.5, NFR-33)
    removed_at      timestamptz, -- hidden by moderation from everyone but staff (FR-15.6)
    created_at      timestamptz NOT NULL DEFAULT clock_timestamp(),
    CHECK ((cancelled_at IS NULL) = (cancel_reason IS NULL))
);

CREATE INDEX film_events_room_idx ON screenings.film_events (room_id, starts_at DESC);
CREATE INDEX film_events_created_by_idx ON screenings.film_events (created_by)
    WHERE created_by IS NOT NULL;
-- The minute job's reminder step (E5).
CREATE INDEX film_events_reminder_idx ON screenings.film_events (starts_at)
    WHERE cancelled_at IS NULL AND reminder_at IS NULL;

CREATE TABLE screenings.event_participants (
    event_id   uuid        NOT NULL REFERENCES screenings.film_events (id) ON DELETE CASCADE,
    user_id    uuid        NOT NULL REFERENCES identity.users (id) ON DELETE CASCADE,
    has_ticket boolean     NOT NULL DEFAULT false,
    joined_at  timestamptz NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (event_id, user_id)
);

CREATE INDEX event_participants_user_idx ON screenings.event_participants (user_id);
