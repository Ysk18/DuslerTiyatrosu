-- As users.sql, for the measurements in src/store/model.rs, which store the taste vectors of
-- users 1..=100 000: accounts for n = 0..=100 000. Loaded with
-- `fixtures(path = "../../tests/fixtures", scripts("many_users"))`.
INSERT INTO identity.users (id, email, username, email_verified_at)
SELECT ('00000000-0000-0000-0000-' || lpad(to_hex(n), 12, '0'))::uuid,
       'test_' || n || '@solaris.test',
       'test_' || n,
       now()
  FROM generate_series(0, 100000) AS n;
