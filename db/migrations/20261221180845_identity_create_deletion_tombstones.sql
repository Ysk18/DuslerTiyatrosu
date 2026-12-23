-- The 30-day cooling-off after an account deletion (SR-29, #282, ADR 0036): for 30 days the
-- deleted account's e-mail address and username cannot be taken again. A row keeps only keyed
-- hashes (HMAC-SHA-256 under a key derived from JWT_SECRET) of the normalised address and
-- username, and the deletion time: no other personal data. No foreign key: the user row is
-- gone. The hourly clean-up deletes rows older than 30 days.
CREATE TABLE identity.deletion_tombstones (
    id            uuid        PRIMARY KEY,
    email_hash    bytea       NOT NULL CHECK (octet_length(email_hash) = 32),
    username_hash bytea       NOT NULL CHECK (octet_length(username_hash) = 32),
    deleted_at    timestamptz NOT NULL
);

CREATE INDEX deletion_tombstones_by_email ON identity.deletion_tombstones (email_hash);
CREATE INDEX deletion_tombstones_by_username ON identity.deletion_tombstones (username_hash);
CREATE INDEX deletion_tombstones_by_time ON identity.deletion_tombstones (deleted_at);
