-- Initial migration. The real schema is added by the database design work.
-- citext: case-insensitive text, used for e-mails and usernames.
CREATE EXTENSION IF NOT EXISTS citext;
