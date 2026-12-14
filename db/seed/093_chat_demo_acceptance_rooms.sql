-- Written by hand. DEVELOPMENT ONLY.
-- The app scenarios of features/chat/rooms.feature and the unread counters (tests/acceptance; the
-- chat.* keys in testdata.properties). After `yarn db:reset`:
--
-- - chat11 creates a private room in the app, and chat12 joins Acceptance Club
--   (091_chat_demo_acceptance.sql) with its invite code in the app (FR-11.1, FR-11.3, FR-11.16).
-- - Acceptance Unread Room: a private room owned by deniz, with chat09 (web) and chat10 (app) as
--   members since an hour ago. deniz wrote three messages after they joined, so the room shows 3
--   unread until they open it (FR-11.14).
--
-- chat09 to chat12 are accounts of their own, like chat01 to chat08 in
-- 092_chat_demo_acceptance_messages.sql: no ratings, password solaris-demo-2026.
-- services/api/tests/demo_seed.rs checks all.

INSERT INTO identity.users (id, email, username, password_hash, role, email_verified_at) VALUES
    ('01900000-0000-7000-8000-000000000209', 'chat09@solaris.test', 'chat09', '$argon2id$v=19$m=19456,t=2,p=1$rztpejoSJCwy1mIXGzhN3A$hUcq0FQGNjf9tVeTYfJFdoBLdUMb0Q07axs9zLJhg08', 'user', now()),
    ('01900000-0000-7000-8000-000000000210', 'chat10@solaris.test', 'chat10', '$argon2id$v=19$m=19456,t=2,p=1$rztpejoSJCwy1mIXGzhN3A$hUcq0FQGNjf9tVeTYfJFdoBLdUMb0Q07axs9zLJhg08', 'user', now()),
    ('01900000-0000-7000-8000-000000000211', 'chat11@solaris.test', 'chat11', '$argon2id$v=19$m=19456,t=2,p=1$rztpejoSJCwy1mIXGzhN3A$hUcq0FQGNjf9tVeTYfJFdoBLdUMb0Q07axs9zLJhg08', 'user', now()),
    ('01900000-0000-7000-8000-000000000212', 'chat12@solaris.test', 'chat12', '$argon2id$v=19$m=19456,t=2,p=1$rztpejoSJCwy1mIXGzhN3A$hUcq0FQGNjf9tVeTYfJFdoBLdUMb0Q07axs9zLJhg08', 'user', now());

INSERT INTO chat.rooms (id, kind, name, description) VALUES
    ('01900000-0000-7000-8000-00000000d005', 'private', 'Acceptance Unread Room',
     'Where the talk went on while you were away.');

INSERT INTO chat.members (room_id, user_id, role, joined_at) VALUES
    ('01900000-0000-7000-8000-00000000d005', '01900000-0000-7000-8000-000000000006', 'owner', now() - interval '2 hours'),
    ('01900000-0000-7000-8000-00000000d005', '01900000-0000-7000-8000-000000000209', 'member', now() - interval '1 hour'),
    ('01900000-0000-7000-8000-00000000d005', '01900000-0000-7000-8000-000000000210', 'member', now() - interval '1 hour');

INSERT INTO chat.messages (id, room_id, author_id, body, created_at) VALUES
    ('01900000-0000-7000-8000-00000000d106', '01900000-0000-7000-8000-00000000d005', '01900000-0000-7000-8000-000000000006',
     'Did anyone stay for the scene after the credits?', now() - interval '30 minutes'),
    ('01900000-0000-7000-8000-00000000d107', '01900000-0000-7000-8000-00000000d005', '01900000-0000-7000-8000-000000000006',
     'It sets up the sequel, I think.', now() - interval '20 minutes'),
    ('01900000-0000-7000-8000-00000000d108', '01900000-0000-7000-8000-00000000d005', '01900000-0000-7000-8000-000000000006',
     'Tell me when you are back.', now() - interval '10 minutes');
