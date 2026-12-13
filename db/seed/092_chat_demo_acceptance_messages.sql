-- Written by hand. DEVELOPMENT ONLY.
-- Spoilers and private messages for the chat acceptance scenarios (tests/acceptance,
-- features/chat/messages.feature; the chat.* keys in testdata.properties). After `yarn db:reset`:
--
-- - Acceptance Screening Room: a private room owned by deniz, with chat01 (web) and chat02 (app)
--   as members. Its only message is deniz's spoiler about Inception, veiled until shown
--   (FR-11.11). chat01 also sends a spoiler of their own.
-- - Acceptance Spoiler Room: a private room owned by deniz, with chat07 (web) as a room moderator
--   and chat08 (app) as a member, and two messages of deniz. chat07 marks the first as a
--   spoiler; the second is marked by chat07 already, so chat08 reads it veiled (FR-11.17).
-- - Two matches with no conversation yet: chat03 and chat04 (web), chat05 and chat06 (app). The
--   first of each pair opens it with "Message" and writes the first private message (FR-11.12,
--   FR-11.16).
--
-- chat01 to chat08 are accounts of their own, used only here: other acceptance scenarios rename,
-- log out, change the password of or delete demo17 to demo24. They have no ratings, so the
-- recommender's demo groups stay as they are. Password: solaris-demo-2026, as in
-- 010_identity_users.sql. services/api/tests/demo_seed.rs checks all.

INSERT INTO identity.users (id, email, username, password_hash, role, email_verified_at) VALUES
    ('01900000-0000-7000-8000-000000000201', 'chat01@solaris.test', 'chat01', '$argon2id$v=19$m=19456,t=2,p=1$rztpejoSJCwy1mIXGzhN3A$hUcq0FQGNjf9tVeTYfJFdoBLdUMb0Q07axs9zLJhg08', 'user', now()),
    ('01900000-0000-7000-8000-000000000202', 'chat02@solaris.test', 'chat02', '$argon2id$v=19$m=19456,t=2,p=1$rztpejoSJCwy1mIXGzhN3A$hUcq0FQGNjf9tVeTYfJFdoBLdUMb0Q07axs9zLJhg08', 'user', now()),
    ('01900000-0000-7000-8000-000000000203', 'chat03@solaris.test', 'chat03', '$argon2id$v=19$m=19456,t=2,p=1$rztpejoSJCwy1mIXGzhN3A$hUcq0FQGNjf9tVeTYfJFdoBLdUMb0Q07axs9zLJhg08', 'user', now()),
    ('01900000-0000-7000-8000-000000000204', 'chat04@solaris.test', 'chat04', '$argon2id$v=19$m=19456,t=2,p=1$rztpejoSJCwy1mIXGzhN3A$hUcq0FQGNjf9tVeTYfJFdoBLdUMb0Q07axs9zLJhg08', 'user', now()),
    ('01900000-0000-7000-8000-000000000205', 'chat05@solaris.test', 'chat05', '$argon2id$v=19$m=19456,t=2,p=1$rztpejoSJCwy1mIXGzhN3A$hUcq0FQGNjf9tVeTYfJFdoBLdUMb0Q07axs9zLJhg08', 'user', now()),
    ('01900000-0000-7000-8000-000000000206', 'chat06@solaris.test', 'chat06', '$argon2id$v=19$m=19456,t=2,p=1$rztpejoSJCwy1mIXGzhN3A$hUcq0FQGNjf9tVeTYfJFdoBLdUMb0Q07axs9zLJhg08', 'user', now()),
    ('01900000-0000-7000-8000-000000000207', 'chat07@solaris.test', 'chat07', '$argon2id$v=19$m=19456,t=2,p=1$rztpejoSJCwy1mIXGzhN3A$hUcq0FQGNjf9tVeTYfJFdoBLdUMb0Q07axs9zLJhg08', 'user', now()),
    ('01900000-0000-7000-8000-000000000208', 'chat08@solaris.test', 'chat08', '$argon2id$v=19$m=19456,t=2,p=1$rztpejoSJCwy1mIXGzhN3A$hUcq0FQGNjf9tVeTYfJFdoBLdUMb0Q07axs9zLJhg08', 'user', now());

INSERT INTO chat.rooms (id, kind, name, description) VALUES
    ('01900000-0000-7000-8000-00000000d003', 'private', 'Acceptance Screening Room',
     'Where the members talk about the film once it ends.');

INSERT INTO chat.members (room_id, user_id, role) VALUES
    ('01900000-0000-7000-8000-00000000d003', '01900000-0000-7000-8000-000000000006', 'owner'),
    ('01900000-0000-7000-8000-00000000d003', '01900000-0000-7000-8000-000000000201', 'member'),
    ('01900000-0000-7000-8000-00000000d003', '01900000-0000-7000-8000-000000000202', 'member');

INSERT INTO chat.messages (id, room_id, author_id, body, spoiler, spoiler_film_id) VALUES
    ('01900000-0000-7000-8000-00000000d103', '01900000-0000-7000-8000-00000000d003',
     '01900000-0000-7000-8000-000000000006', 'The top keeps spinning as the film cuts to black.',
     true, 27205);

-- user_a < user_b (recommender.matches).
INSERT INTO recommender.matches (user_a, user_b) VALUES
    ('01900000-0000-7000-8000-000000000203', '01900000-0000-7000-8000-000000000204'),
    ('01900000-0000-7000-8000-000000000205', '01900000-0000-7000-8000-000000000206');

INSERT INTO chat.rooms (id, kind, name, description) VALUES
    ('01900000-0000-7000-8000-00000000d004', 'private', 'Acceptance Spoiler Room',
     'Where room moderators hide what the members gave away.');

INSERT INTO chat.members (room_id, user_id, role) VALUES
    ('01900000-0000-7000-8000-00000000d004', '01900000-0000-7000-8000-000000000006', 'owner'),
    ('01900000-0000-7000-8000-00000000d004', '01900000-0000-7000-8000-000000000207', 'moderator'),
    ('01900000-0000-7000-8000-00000000d004', '01900000-0000-7000-8000-000000000208', 'member');

INSERT INTO chat.messages (id, room_id, author_id, body, created_at) VALUES
    ('01900000-0000-7000-8000-00000000d104', '01900000-0000-7000-8000-00000000d004', '01900000-0000-7000-8000-000000000006',
     'Bruce Willis was a ghost the whole time.', now() - interval '2 minutes'),
    ('01900000-0000-7000-8000-00000000d105', '01900000-0000-7000-8000-00000000d004', '01900000-0000-7000-8000-000000000006',
     'Rosebud is the sled he had as a boy.', now() - interval '1 minute');

INSERT INTO chat.spoiler_marks (message_id, marked_by) VALUES
    ('01900000-0000-7000-8000-00000000d105', '01900000-0000-7000-8000-000000000207');
