-- Verified accounts for the demo (T-03, WBS-17.4; spec 2026-11-16-identity-verified-accounts-design).
-- DEVELOPMENT ONLY, like every seed file. Written by hand: it is not one of the generated demo
-- files, and it needs the named accounts and `admin` of `010_identity_users.sql`.
--
-- - deniz: an approved critic, so the blue tick shows on her cinema, in chat and in ada's twin
--   list (deniz is ada's first twin).
-- - ece: a pending film club application, so Verification requests (W-ADMIN-08) is not empty.
-- - demo16: a pending independent cinema application, newer than ece's. The acceptance tests
--   approve it (features/verified/approve.feature) and reject ece's.
--
-- The ids are fixed so that `services/api/tests/demo_seed.rs` can check them. The links use the
-- reserved `.test` domain.

INSERT INTO identity.verification_requests
    (id, user_id, account_type, description, link, status, created_at,
     decided_at, decided_by, decided_by_name)
VALUES
    ('01900000-0000-7000-8000-000000000301', '01900000-0000-7000-8000-000000000006', 'critic',
     'I review new releases and festival films every week and run a small film newsletter.',
     'https://deniz-reviews.test', 'approved', now() - interval '10 days',
     now() - interval '8 days', '01900000-0000-7000-8000-000000000001', 'admin'),
    ('01900000-0000-7000-8000-000000000302', '01900000-0000-7000-8000-000000000007', 'film_club',
     'We run weekly screenings and discussions for students on campus since 2019.',
     'https://campus-film-club.test', 'pending', now() - interval '2 days',
     NULL, NULL, NULL),
    ('01900000-0000-7000-8000-000000000303', '01900000-0000-7000-8000-000000000116', 'independent_cinema',
     'A small neighbourhood cinema with one screen; we show classics on Sunday mornings.',
     'https://corner-cinema.test', 'pending', now() - interval '1 day',
     NULL, NULL, NULL)
ON CONFLICT (id) DO NOTHING;
