-- Spoiler marks in the queue (FR-15.12; moderation contract K6). Chat counts the marks; when an
-- author reaches the threshold, chat hands over the counted marks and they join the author's
-- `user` queue item. Each row is a copy of the marked message as chat sent it, so a message the
-- author deleted later is still shown.
--
-- Keys follow the reports table (ADR 0020): `marked_by` is ON DELETE SET NULL and keeps a
-- username snapshot. `message_id` and `room_id` are chat's ids, without a key across schemas.

CREATE TABLE moderation.spoiler_marks (
    item_id        uuid        NOT NULL REFERENCES moderation.queue_items (id) ON DELETE CASCADE,
    message_id     uuid        NOT NULL,
    room_id        uuid        NOT NULL,
    room_name      text        NOT NULL,
    text           text        NOT NULL,
    marked_by      uuid        REFERENCES identity.users (id) ON DELETE SET NULL,
    marked_by_name text        NOT NULL,
    marked_at      timestamptz NOT NULL,
    PRIMARY KEY (item_id, message_id)
);

-- Deleting an account looks up the marks it made (db/CLAUDE.md).
CREATE INDEX spoiler_marks_marked_by ON moderation.spoiler_marks (marked_by)
    WHERE marked_by IS NOT NULL;
