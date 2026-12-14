-- In-app notifications (WBS-12.1; design docs/superpowers/specs/2026-11-28-notification-backend-design.md).
-- One row per recipient. The text is written when the list is read (design B3), so no names
-- or message bodies are stored.

CREATE TABLE notification.notifications (
    id           uuid PRIMARY KEY,
    recipient_id uuid NOT NULL REFERENCES identity.users (id) ON DELETE CASCADE,
    kind         text NOT NULL CHECK (kind IN (
                     'match_requested', 'match_approved', 'direct_message', 'room_moderator',
                     'removed_from_room', 'content_removed',
                     'night_created', 'vote_reminder', 'night_decided', 'night_pick_needed',
                     'night_live', 'night_changed', 'night_cancelled',
                     'event_changed', 'event_cancelled', 'event_reminder')),
    -- What the actor did is deleted with their account (ADR 0020), so the notice goes too.
    actor_id     uuid REFERENCES identity.users (id) ON DELETE CASCADE,
    target_kind  text NOT NULL CHECK (target_kind IN (
                     'user', 'conversation', 'room', 'movie_night', 'film_event', 'review',
                     'list', 'message')),
    target_id    uuid NOT NULL,
    -- The room the notice belongs to: leaving it hides the notice (FR-12.5).
    room_id      uuid,
    -- The removal reason of `content_removed`, shown to the author (FR-15.6).
    detail       text CHECK (char_length(detail) <= 1000),
    count        integer NOT NULL DEFAULT 1 CHECK (count >= 1),
    -- Two events with the same key are the same news while the notice is unread (FR-12.6).
    event_key    text NOT NULL CHECK (char_length(event_key) <= 200),
    -- The last event folded in (the message id of `direct_message`), so a repeat counts once.
    source       text NOT NULL CHECK (char_length(source) <= 200),
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    read_at      timestamptz
);

-- One unread notice per recipient and key (FR-12.6, FR-12.7).
CREATE UNIQUE INDEX notifications_unread_key
    ON notification.notifications (recipient_id, event_key) WHERE read_at IS NULL;
-- The list, newest first (FR-12.4).
CREATE INDEX notifications_recipient_updated
    ON notification.notifications (recipient_id, updated_at DESC, id DESC);
-- Account deletion follows the actor key.
CREATE INDEX notifications_actor ON notification.notifications (actor_id);
-- Leaving or closing a room, and removed content (FR-12.5).
CREATE INDEX notifications_room ON notification.notifications (room_id) WHERE room_id IS NOT NULL;
CREATE INDEX notifications_target ON notification.notifications (target_kind, target_id);
-- The 90-day clean-up (FR-12.8).
CREATE INDEX notifications_updated ON notification.notifications (updated_at);
