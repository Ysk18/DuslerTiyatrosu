-- Written by hand. DEVELOPMENT ONLY.
-- Unread notifications for the notification acceptance scenarios (tests/acceptance,
-- features/notification; the notification.* keys in testdata.properties). After `yarn db:reset`:
--
-- - firat (web) is a moderator of Acceptance Lounge and has two unread notices: "You're now a
--   room moderator in a room" (an hour old, opens the lounge) and a removed review (two hours old,
--   opens nothing).
-- - baran (app) has the same two for Acceptance Club.
--
-- The scenarios mark them read, so run `yarn db:reset` before running them again. firat and
-- baran are shared with features/profile and features/diary, which only read their cinemas
-- and add diary entries; neither reads notifications or room members. The rooms are from
-- 091_chat_demo_acceptance.sql.
--
-- services/api/tests/demo_seed.rs checks both.
-- The ids of baran's two notices (...e003 and ...e004) are also the app row keys in
-- NotificationsPage.java (tests/acceptance); change them there too, demo_seed.rs does not catch it.

INSERT INTO chat.members (room_id, user_id, role) VALUES
    ('01900000-0000-7000-8000-00000000d001', '01900000-0000-7000-8000-000000000008', 'moderator'),
    ('01900000-0000-7000-8000-00000000d002', '01900000-0000-7000-8000-000000000004', 'moderator');

-- `source` is the event key when there is no message to tell apart (notification::service).
INSERT INTO notification.notifications
    (id, recipient_id, kind, target_kind, target_id, room_id, detail, event_key, source,
     created_at, updated_at)
VALUES
    ('01900000-0000-7000-8000-00000000e001', '01900000-0000-7000-8000-000000000008',
     'room_moderator', 'room', '01900000-0000-7000-8000-00000000d001',
     '01900000-0000-7000-8000-00000000d001', NULL,
     'room_moderator:01900000-0000-7000-8000-00000000d001',
     'room_moderator:01900000-0000-7000-8000-00000000d001',
     now() - interval '1 hour', now() - interval '1 hour'),
    ('01900000-0000-7000-8000-00000000e002', '01900000-0000-7000-8000-000000000008',
     'content_removed', 'review', '01900000-0000-7000-8000-00000000e0f1', NULL, 'Spam.',
     'content_removed:review:01900000-0000-7000-8000-00000000e0f1',
     'content_removed:review:01900000-0000-7000-8000-00000000e0f1',
     now() - interval '2 hours', now() - interval '2 hours'),
    ('01900000-0000-7000-8000-00000000e003', '01900000-0000-7000-8000-000000000004',
     'room_moderator', 'room', '01900000-0000-7000-8000-00000000d002',
     '01900000-0000-7000-8000-00000000d002', NULL,
     'room_moderator:01900000-0000-7000-8000-00000000d002',
     'room_moderator:01900000-0000-7000-8000-00000000d002',
     now() - interval '1 hour', now() - interval '1 hour'),
    ('01900000-0000-7000-8000-00000000e004', '01900000-0000-7000-8000-000000000004',
     'content_removed', 'review', '01900000-0000-7000-8000-00000000e0f2', NULL, 'Spam.',
     'content_removed:review:01900000-0000-7000-8000-00000000e0f2',
     'content_removed:review:01900000-0000-7000-8000-00000000e0f2',
     now() - interval '2 hours', now() - interval '2 hours');
