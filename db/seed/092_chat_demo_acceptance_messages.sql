-- Written by hand. DEVELOPMENT ONLY.
-- Spoilers and private messages for the chat acceptance scenarios (tests/acceptance,
-- features/chat/messages.feature; the chat.* keys in testdata.properties). After `yarn db:reset`:
--
-- - Acceptance Screening Room: a private room owned by deniz, with demo19 (web) and demo20 (app)
--   as members. Its only message is deniz's spoiler about Inception, veiled until shown
--   (FR-11.11). demo19 also sends a spoiler of their own.
-- - Acceptance Spoiler Room: a private room owned by deniz, with demo23 (web) as a room moderator
--   and demo24 (app) as a member, and two messages of deniz. demo23 marks the first as a
--   spoiler; the second is marked by demo23 already, so demo24 reads it veiled (FR-11.17).
-- - Two matches with no conversation yet: demo17 and demo18 (web), demo21 and demo22 (app). The
--   first of each pair opens it with "Message" and writes the first private message (FR-11.12,
--   FR-11.16).
--
-- demo17 to demo24 are not used by any other chat scenario. services/api/tests/demo_seed.rs checks all.

INSERT INTO chat.rooms (id, kind, name, description) VALUES
    ('01900000-0000-7000-8000-00000000d003', 'private', 'Acceptance Screening Room',
     'Where the members talk about the film once it ends.');

INSERT INTO chat.members (room_id, user_id, role) VALUES
    ('01900000-0000-7000-8000-00000000d003', '01900000-0000-7000-8000-000000000006', 'owner'),
    ('01900000-0000-7000-8000-00000000d003', '01900000-0000-7000-8000-000000000119', 'member'),
    ('01900000-0000-7000-8000-00000000d003', '01900000-0000-7000-8000-000000000120', 'member');

INSERT INTO chat.messages (id, room_id, author_id, body, spoiler, spoiler_film_id) VALUES
    ('01900000-0000-7000-8000-00000000d103', '01900000-0000-7000-8000-00000000d003',
     '01900000-0000-7000-8000-000000000006', 'The top keeps spinning as the film cuts to black.',
     true, 27205);

-- user_a < user_b (recommender.matches).
INSERT INTO recommender.matches (user_a, user_b) VALUES
    ('01900000-0000-7000-8000-000000000117', '01900000-0000-7000-8000-000000000118'),
    ('01900000-0000-7000-8000-000000000121', '01900000-0000-7000-8000-000000000122');

INSERT INTO chat.rooms (id, kind, name, description) VALUES
    ('01900000-0000-7000-8000-00000000d004', 'private', 'Acceptance Spoiler Room',
     'Where room moderators hide what the members gave away.');

INSERT INTO chat.members (room_id, user_id, role) VALUES
    ('01900000-0000-7000-8000-00000000d004', '01900000-0000-7000-8000-000000000006', 'owner'),
    ('01900000-0000-7000-8000-00000000d004', '01900000-0000-7000-8000-000000000123', 'moderator'),
    ('01900000-0000-7000-8000-00000000d004', '01900000-0000-7000-8000-000000000124', 'member');

INSERT INTO chat.messages (id, room_id, author_id, body, created_at) VALUES
    ('01900000-0000-7000-8000-00000000d104', '01900000-0000-7000-8000-00000000d004', '01900000-0000-7000-8000-000000000006',
     'Bruce Willis was a ghost the whole time.', now() - interval '2 minutes'),
    ('01900000-0000-7000-8000-00000000d105', '01900000-0000-7000-8000-00000000d004', '01900000-0000-7000-8000-000000000006',
     'Rosebud is the sled he had as a boy.', now() - interval '1 minute');

INSERT INTO chat.spoiler_marks (message_id, marked_by) VALUES
    ('01900000-0000-7000-8000-00000000d105', '01900000-0000-7000-8000-000000000123');
