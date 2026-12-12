-- "Your report was reviewed" (FR-15.8, FR-12.1; moderation decisions design, section 5): each
-- reporter of a closed queue item hears that it was reviewed, never the decision. The target is
-- the queue item (`report`), not the reported content.

ALTER TABLE notification.notifications
    DROP CONSTRAINT notifications_kind_check,
    ADD CONSTRAINT notifications_kind_check CHECK (kind IN (
        'match_requested', 'match_approved', 'direct_message', 'room_moderator',
        'removed_from_room', 'content_removed',
        'night_created', 'vote_reminder', 'night_decided', 'night_pick_needed',
        'night_live', 'night_changed', 'night_cancelled',
        'event_changed', 'event_cancelled', 'event_reminder',
        'verification_approved', 'verification_rejected', 'verification_revoked',
        'release_reminder', 'report_reviewed')),
    DROP CONSTRAINT notifications_target_kind_check,
    ADD CONSTRAINT notifications_target_kind_check CHECK (target_kind IN (
        'user', 'conversation', 'room', 'movie_night', 'film_event', 'review',
        'list', 'message', 'verification', 'film', 'report'));
