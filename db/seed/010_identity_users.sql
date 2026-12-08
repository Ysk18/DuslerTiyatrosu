-- Demo accounts (identity auth spec §15). DEVELOPMENT ONLY: loaded by `yarn db:reset`, never by
-- a deployment. All are verified and use the reserved `.test` domain, so no real mail is sent.
--
-- Password of every account: solaris-demo-2026
-- (argon2id hash below, printed by
--  `cargo test -p identity print_demo_password_hash -- --ignored --nocapture`).
--
-- The ids are fixed: other seeds (ratings for the recommender, R-05) reference them.
-- `admin` and `moderator` are reserved names; only this seed can create them.

INSERT INTO identity.users (id, email, username, password_hash, role, email_verified_at) VALUES
    ('01900000-0000-7000-8000-000000000001', 'admin@solaris.test',     'admin',     '$argon2id$v=19$m=19456,t=2,p=1$rztpejoSJCwy1mIXGzhN3A$hUcq0FQGNjf9tVeTYfJFdoBLdUMb0Q07axs9zLJhg08', 'admin',     now()),
    ('01900000-0000-7000-8000-000000000002', 'moderator@solaris.test', 'moderator', '$argon2id$v=19$m=19456,t=2,p=1$rztpejoSJCwy1mIXGzhN3A$hUcq0FQGNjf9tVeTYfJFdoBLdUMb0Q07axs9zLJhg08', 'moderator', now()),
    ('01900000-0000-7000-8000-000000000003', 'ada@solaris.test',       'ada',       '$argon2id$v=19$m=19456,t=2,p=1$rztpejoSJCwy1mIXGzhN3A$hUcq0FQGNjf9tVeTYfJFdoBLdUMb0Q07axs9zLJhg08', 'user',      now()),
    ('01900000-0000-7000-8000-000000000004', 'baran@solaris.test',     'baran',     '$argon2id$v=19$m=19456,t=2,p=1$rztpejoSJCwy1mIXGzhN3A$hUcq0FQGNjf9tVeTYfJFdoBLdUMb0Q07axs9zLJhg08', 'user',      now()),
    ('01900000-0000-7000-8000-000000000005', 'cem@solaris.test',       'cem',       '$argon2id$v=19$m=19456,t=2,p=1$rztpejoSJCwy1mIXGzhN3A$hUcq0FQGNjf9tVeTYfJFdoBLdUMb0Q07axs9zLJhg08', 'user',      now()),
    ('01900000-0000-7000-8000-000000000006', 'deniz@solaris.test',     'deniz',     '$argon2id$v=19$m=19456,t=2,p=1$rztpejoSJCwy1mIXGzhN3A$hUcq0FQGNjf9tVeTYfJFdoBLdUMb0Q07axs9zLJhg08', 'user',      now()),
    ('01900000-0000-7000-8000-000000000007', 'ece@solaris.test',       'ece',       '$argon2id$v=19$m=19456,t=2,p=1$rztpejoSJCwy1mIXGzhN3A$hUcq0FQGNjf9tVeTYfJFdoBLdUMb0Q07axs9zLJhg08', 'user',      now()),
    ('01900000-0000-7000-8000-000000000008', 'firat@solaris.test',     'firat',     '$argon2id$v=19$m=19456,t=2,p=1$rztpejoSJCwy1mIXGzhN3A$hUcq0FQGNjf9tVeTYfJFdoBLdUMb0Q07axs9zLJhg08', 'user',      now()),
    -- Suspended until lifted (036_identity_demo_suspension.sql) and without ratings.
    ('01900000-0000-7000-8000-000000000009', 'gizem@solaris.test',     'gizem',     '$argon2id$v=19$m=19456,t=2,p=1$rztpejoSJCwy1mIXGzhN3A$hUcq0FQGNjf9tVeTYfJFdoBLdUMb0Q07axs9zLJhg08', 'user',      now())
ON CONFLICT (id) DO NOTHING;
