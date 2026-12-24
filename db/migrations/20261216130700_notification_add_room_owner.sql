-- "You're now the owner of {room}" (BG-CHAT-13, FR-11.7, FR-12.1). The notice links to the room
-- (target kind 'room', already allowed). The rest of the list is unchanged.

ALTER TABLE notification.notifications
    DROP CONSTRAINT notifications_kind_check,
    ADD CONSTRAINT notifications_kind_check CHECK (kind IN (
        'match_requested', 'match_approved', 'direct_message', 'room_moderator',
        'removed_from_room', 'content_removed',
        'night_created', 'vote_reminder', 'night_decided', 'night_pick_needed',
        'night_live', 'night_changed', 'night_cancelled',
        'event_changed', 'event_cancelled', 'event_reminder',
        'verification_approved', 'verification_rejected', 'verification_revoked',
        'release_reminder', 'report_reviewed', 'spoiler_marked', 'room_owner'));
