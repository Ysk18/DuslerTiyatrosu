-- A suspended account for the demo and the acceptance tests (FR-02.10, FR-04.4). DEVELOPMENT
-- ONLY, like every seed file. Written by hand: it is not one of the generated demo files, and it
-- needs `gizem` and `admin` of `010_identity_users.sql`.
--
-- - gizem: suspended by the Admin from the admin panel until lifted, so logging in shows the
--   suspended screen (M-AUTH-08, W-AUTH-09) without suspending anyone first. She has no
--   ratings, diary or watchlist, so the recommender's demo groups stay as they are.
--
-- The id is fixed so that `services/api/tests/demo_seed.rs` can check it. Lift it in the admin
-- panel (W-ADMIN-03) to try her account; `yarn db:reset` suspends her again.

INSERT INTO identity.suspensions
    (id, user_id, reason, suspended_by, suspended_by_name, suspended_by_role, origin,
     starts_at, ends_at)
VALUES
    ('01900000-0000-7000-8000-000000000401', '01900000-0000-7000-8000-000000000009',
     'Posting the same betting link in several rooms after two warnings.',
     '01900000-0000-7000-8000-000000000001', 'admin', 'admin', 'admin_panel',
     now() - interval '1 day', NULL)
ON CONFLICT (id) DO NOTHING;
