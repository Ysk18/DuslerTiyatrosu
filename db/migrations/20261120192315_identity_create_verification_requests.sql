-- Verified accounts (T-03, WBS-3.1; design: docs/superpowers/specs/2026-11-16-identity-verified-accounts-design.md).
--
-- A user is verified while they have an approved application that is not revoked (V1). Rows are
-- kept after a decision, as the history of the user's applications.
--
-- Foreign keys follow ADR 0020 (account deletion), as in identity_create_accounts: the
-- applicant's own rows are ON DELETE CASCADE; the admin who decided or revoked is ON DELETE SET
-- NULL with a `*_by_name` snapshot of the username, so the record still shows who gave or removed
-- a blue tick after that admin's account is gone. Every foreign key column is indexed.
CREATE TABLE identity.verification_requests (
    id               uuid        PRIMARY KEY,
    user_id          uuid        NOT NULL REFERENCES identity.users (id) ON DELETE CASCADE,
    account_type     text        NOT NULL
        CHECK (account_type IN ('film_club', 'independent_cinema', 'festival', 'critic')),
    description      text        NOT NULL CHECK (char_length(description) BETWEEN 20 AND 1000),
    link             text        NOT NULL CHECK (char_length(link) <= 500),
    status           text        NOT NULL DEFAULT 'pending'
        CHECK (status IN ('pending', 'approved', 'rejected')),
    created_at       timestamptz NOT NULL DEFAULT now(),
    -- The admin's decision (approve or reject).
    decided_at       timestamptz,
    decided_by       uuid        REFERENCES identity.users (id) ON DELETE SET NULL,
    decided_by_name  text,
    -- Optional note of the admin on a rejection, shown to the applicant (FR-03.2).
    rejection_reason text        CHECK (char_length(rejection_reason) BETWEEN 1 AND 500),
    -- An admin removed the blue tick of an approved application (FR-03.5).
    revoked_at       timestamptz,
    revoked_by       uuid        REFERENCES identity.users (id) ON DELETE SET NULL,
    revoked_by_name  text,
    -- The pairs follow the name snapshot, not the key: deleting the admin clears only the key.
    CHECK ((status = 'pending') = (decided_at IS NULL)),
    CHECK ((decided_at IS NULL) = (decided_by_name IS NULL)),
    CHECK (decided_at IS NOT NULL OR decided_by IS NULL),
    CHECK ((revoked_at IS NULL) = (revoked_by_name IS NULL)),
    CHECK (revoked_at IS NOT NULL OR revoked_by IS NULL),
    CHECK (revoked_at IS NULL OR status = 'approved'),
    CHECK (rejection_reason IS NULL OR status = 'rejected')
);

-- At most one pending application per user (V2) and one approved application that is not
-- revoked (V1), also when two requests arrive at the same time.
CREATE UNIQUE INDEX verification_requests_one_pending
    ON identity.verification_requests (user_id) WHERE status = 'pending';
CREATE UNIQUE INDEX verification_requests_one_verified
    ON identity.verification_requests (user_id) WHERE status = 'approved' AND revoked_at IS NULL;

-- The applicant's latest application (also serves the cascade on deletion), and the admin list
-- of pending applications, oldest first.
CREATE INDEX verification_requests_by_user
    ON identity.verification_requests (user_id, created_at DESC);
CREATE INDEX verification_requests_pending
    ON identity.verification_requests (created_at, id) WHERE status = 'pending';

-- The SET NULL of a deleted admin.
CREATE INDEX verification_requests_by_decider
    ON identity.verification_requests (decided_by) WHERE decided_by IS NOT NULL;
CREATE INDEX verification_requests_by_revoker
    ON identity.verification_requests (revoked_by) WHERE revoked_by IS NOT NULL;
