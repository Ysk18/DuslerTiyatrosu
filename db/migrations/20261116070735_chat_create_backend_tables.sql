-- Chat backend (WBS-11.1): removals, invite codes, spoilers, deletion, moderation removal and
-- read marks. Design: docs/superpowers/specs/2026-11-16-chat-backend-design.md.

-- Fuzzy search on room names; created by the catalog migration too, kept here so that this file
-- does not depend on another area.
CREATE EXTENSION IF NOT EXISTS pg_trgm;

-- Set when moderation removes the room (FR-15.6); a removed room is also closed.
ALTER TABLE chat.rooms ADD COLUMN removed_at timestamptz;

-- The lengths of FR-11.1 and FR-11.8 hold whichever code path writes the row.
ALTER TABLE chat.rooms
    ADD CONSTRAINT rooms_name_length_check CHECK (char_length(name) BETWEEN 3 AND 50),
    ADD CONSTRAINT rooms_description_length_check CHECK (char_length(description) <= 300);
ALTER TABLE chat.messages
    ADD CONSTRAINT messages_body_length_check CHECK (char_length(body) BETWEEN 1 AND 2000);

-- Users removed from a room; they cannot join again until the removal is lifted (FR-11.5).
CREATE TABLE chat.removals (
    room_id    uuid        NOT NULL REFERENCES chat.rooms (id) ON DELETE CASCADE,
    user_id    uuid        NOT NULL,
    removed_by uuid        NOT NULL,
    removed_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (room_id, user_id)
);

-- Invite codes of private rooms (FR-11.3): 8 characters without look-alikes, valid for 7 days.
CREATE TABLE chat.invites (
    code       text        PRIMARY KEY CHECK (code ~ '^[A-HJ-NP-Z2-9]{8}$'),
    room_id    uuid        NOT NULL REFERENCES chat.rooms (id) ON DELETE CASCADE,
    created_by uuid        NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz NOT NULL,
    revoked_at timestamptz
);

CREATE INDEX invites_room_id_idx ON chat.invites (room_id);

-- Spoiler tag and film (FR-11.11), deletion by the author or a room moderator (FR-11.10) and
-- removal by moderation (FR-15.6).
ALTER TABLE chat.messages
    ADD COLUMN spoiler         boolean NOT NULL DEFAULT false,
    ADD COLUMN spoiler_film_id bigint REFERENCES catalog.films (id) ON DELETE RESTRICT,
    ADD COLUMN deleted_at      timestamptz,
    ADD COLUMN deleted_by      uuid,
    ADD COLUMN removed_at      timestamptz,
    ADD CONSTRAINT messages_spoiler_film_check CHECK (spoiler OR spoiler_film_id IS NULL),
    ADD CONSTRAINT messages_deleted_check CHECK ((deleted_at IS NULL) = (deleted_by IS NULL));

-- When each member last opened each room, for the unread counters (FR-11.14).
CREATE TABLE chat.read_marks (
    room_id      uuid        NOT NULL REFERENCES chat.rooms (id) ON DELETE CASCADE,
    user_id      uuid        NOT NULL,
    last_read_at timestamptz NOT NULL,
    PRIMARY KEY (room_id, user_id)
);

-- The public room list, sorted by members and searched by name (FR-11.2).
CREATE INDEX rooms_public_name_idx ON chat.rooms USING gin (name gin_trgm_ops)
    WHERE kind = 'public' AND closed_at IS NULL;

-- Times leave the database as RFC 3339 UTC text (design D9: the workspace has no date crate).
-- STABLE, not IMMUTABLE: `AT TIME ZONE` reads the time zone database. An empty search_path and
-- schema-qualified names keep objects created later from taking the place of `to_char`.
CREATE FUNCTION chat.rfc3339(at timestamptz) RETURNS text
    LANGUAGE sql STABLE STRICT
    SET search_path = ''
    RETURN pg_catalog.to_char(at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"');
