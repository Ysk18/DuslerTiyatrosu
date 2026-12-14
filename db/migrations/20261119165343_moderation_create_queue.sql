-- The moderator queue: stored reports and filter flags, one open item per target
-- (T-15, WBS-15.1; FR-02.8, FR-15.5; design: docs/superpowers/specs/2026-11-19-moderation-queue-design.md).
--
-- Foreign keys follow ADR 0020 (account deletion): reports and queue items are records about
-- another person, so `reporter_id` and `author_id` are ON DELETE SET NULL and keep a username
-- snapshot (`*_name`). A reported user cannot erase the evidence by deleting the account.
-- Every foreign key column is indexed.

-- One item per target and open period. Reports and flags on the same target join the open item;
-- a decision closes it, and a later report opens a new one.
CREATE TABLE moderation.queue_items (
    id          uuid        PRIMARY KEY,
    kind        text        NOT NULL CHECK (kind IN ('user', 'review', 'list', 'message', 'room',
                                                     'movie_night', 'film_event')),
    -- The owner area's id of the content (a user id for `user`).
    target_id   uuid        NOT NULL,
    author_id   uuid        REFERENCES identity.users (id) ON DELETE SET NULL,
    author_name text        NOT NULL,
    -- The newest copy of the content (contract §5).
    text        text        NOT NULL,
    opened_at   timestamptz NOT NULL DEFAULT clock_timestamp(),
    updated_at  timestamptz NOT NULL DEFAULT clock_timestamp(),
    closed_at   timestamptz
);

CREATE UNIQUE INDEX queue_items_open_target
    ON moderation.queue_items (kind, target_id) WHERE closed_at IS NULL;
-- The queue: open items, oldest first.
CREATE INDEX queue_items_open_order
    ON moderation.queue_items (opened_at, id) WHERE closed_at IS NULL;
CREATE INDEX queue_items_author ON moderation.queue_items (author_id);

-- FR-02.8. One row per reporter and item: reporting twice counts once.
CREATE TABLE moderation.reports (
    id            uuid        PRIMARY KEY,
    item_id       uuid        NOT NULL REFERENCES moderation.queue_items (id) ON DELETE CASCADE,
    reporter_id   uuid        REFERENCES identity.users (id) ON DELETE SET NULL,
    reporter_name text        NOT NULL,
    reason        text        NOT NULL CHECK (reason IN ('spam', 'harassment', 'hate_speech',
                                                         'sexual_content', 'spoiler', 'other')),
    comment       text        CHECK (char_length(comment) <= 500),
    -- The content as the reporter saw it; a later edit does not change it.
    text          text        NOT NULL,
    created_at    timestamptz NOT NULL DEFAULT clock_timestamp(),
    UNIQUE (item_id, reporter_id)
);

CREATE INDEX reports_reporter ON moderation.reports (reporter_id);

-- FR-15.1. One row per flagged text; the author is the item's author.
CREATE TABLE moderation.flags (
    id         uuid        PRIMARY KEY,
    item_id    uuid        NOT NULL REFERENCES moderation.queue_items (id) ON DELETE CASCADE,
    reasons    text[]      NOT NULL CHECK (cardinality(reasons) > 0),
    text       text        NOT NULL,
    created_at timestamptz NOT NULL DEFAULT clock_timestamp()
);

CREATE INDEX flags_item ON moderation.flags (item_id);
