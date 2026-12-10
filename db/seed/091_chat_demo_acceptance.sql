-- Written by hand. DEVELOPMENT ONLY.
-- Rooms for the chat acceptance scenarios (tests/acceptance, features/chat; the chat.* keys in
-- testdata.properties). After `yarn db:reset`:
--
-- - Acceptance Lounge: a public room owned by deniz (verified, so she may own one) with one
--   message. demo08 finds it in Discover, joins it and writes the second message.
-- - Acceptance Club: a private room owned by demo07 with the invite code CHATRM27, valid for a
--   year from the reset. demo09 joins it with the code.
--
-- services/api/tests/demo_seed.rs checks both.

INSERT INTO chat.rooms (id, kind, name, description) VALUES
    ('01900000-0000-7000-8000-00000000d001', 'public', 'Acceptance Lounge',
     'Talk about anything you watched this week.'),
    ('01900000-0000-7000-8000-00000000d002', 'private', 'Acceptance Club',
     'A small club that joins with an invite code.');

INSERT INTO chat.members (room_id, user_id, role) VALUES
    ('01900000-0000-7000-8000-00000000d001', '01900000-0000-7000-8000-000000000006', 'owner'),
    ('01900000-0000-7000-8000-00000000d002', '01900000-0000-7000-8000-000000000107', 'owner');

INSERT INTO chat.messages (id, room_id, author_id, body) VALUES
    ('01900000-0000-7000-8000-00000000d101', '01900000-0000-7000-8000-00000000d001',
     '01900000-0000-7000-8000-000000000006', 'Welcome to the lounge. What did you watch?');

INSERT INTO chat.invites (code, room_id, created_by, expires_at) VALUES
    ('CHATRM27', '01900000-0000-7000-8000-00000000d002', '01900000-0000-7000-8000-000000000107',
     now() + interval '365 days');
