-- Chat rooms and the room contract used by screenings (WBS-16.6, first part of WBS-11.1).
-- Design: docs/superpowers/specs/2026-11-16-chat-room-contract-design.md.
--
-- A private conversation between two matched users is a room of kind 'direct' (C1), so Movie
-- Nights and Film Events reference one room id in rooms and conversations alike.
-- The user columns get foreign keys to identity.users(id) ON DELETE CASCADE in a later
-- migration, once identity's tables are on develop.

CREATE TABLE chat.rooms (
    id          uuid PRIMARY KEY,
    kind        text        NOT NULL CHECK (kind IN ('public', 'private', 'direct')),
    -- 3-50 characters (FR-11.1); a direct room has no name and no description.
    name        text,
    description text,
    created_at  timestamptz NOT NULL DEFAULT now(),
    -- Set when the last member leaves (FR-11.7); a closed room is shown nowhere.
    closed_at   timestamptz,
    CHECK ((kind = 'direct') = (name IS NULL)),
    CHECK (kind <> 'direct' OR description IS NULL)
);

-- Current members. Leaving or being removed deletes the row (FR-11.5).
CREATE TABLE chat.members (
    room_id   uuid        NOT NULL REFERENCES chat.rooms (id) ON DELETE CASCADE,
    user_id   uuid        NOT NULL,
    role      text        NOT NULL CHECK (role IN ('owner', 'moderator', 'member')),
    joined_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (room_id, user_id)
);

-- "My rooms" and every membership check by user.
CREATE INDEX members_user_id_idx ON chat.members (user_id);
-- At most one owner per room (FR-11.6, FR-11.7).
CREATE UNIQUE INDEX members_one_owner_idx ON chat.members (room_id) WHERE role = 'owner';

-- One direct room per pair of users; the pair is stored in id order.
CREATE TABLE chat.conversations (
    user_low  uuid NOT NULL,
    user_high uuid NOT NULL,
    room_id   uuid NOT NULL UNIQUE REFERENCES chat.rooms (id) ON DELETE CASCADE,
    PRIMARY KEY (user_low, user_high),
    CHECK (user_low < user_high)
);

-- The room timeline: text messages and Movie Night / Film Event cards in one order (FR-11.15).
-- Spoilers, deletion and moderation removal come with their own migrations (WBS-11.1).
CREATE TABLE chat.messages (
    id         uuid PRIMARY KEY,
    room_id    uuid        NOT NULL REFERENCES chat.rooms (id) ON DELETE CASCADE,
    author_id  uuid        NOT NULL,
    body       text,
    card_kind  text CHECK (card_kind IN ('movie_night', 'film_event')),
    card_id    uuid,
    created_at timestamptz NOT NULL DEFAULT now(),
    CHECK ((body IS NULL) = (card_kind IS NOT NULL)),
    CHECK ((card_kind IS NULL) = (card_id IS NULL))
);

-- History pages, newest first (FR-11.9).
CREATE INDEX messages_room_created_idx ON chat.messages (room_id, created_at DESC, id DESC);
-- A night or an event has one card (post_card is idempotent).
CREATE UNIQUE INDEX messages_card_idx ON chat.messages (card_kind, card_id)
    WHERE card_kind IS NOT NULL;
