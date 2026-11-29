-- For the measurements with 100 000 users (store::model).
-- Accounts for the fixed test users `UserId(Uuid::from_u128(n))`, n = 0..100 000, so recommender rows
-- can reference identity.users (ADR 0020). Verified, without a password: nobody can log in as
-- them. Loaded with `fixtures(path = ".../tests/fixtures", scripts("many_users"))`.
INSERT INTO identity.users (id, email, username, email_verified_at)
SELECT ('00000000-0000-0000-0000-' || lpad(to_hex(n), 12, '0'))::uuid,
       'test_' || n || '@solaris.test',
       'test_' || n,
       now()
  FROM generate_series(0, 99999) AS n;
