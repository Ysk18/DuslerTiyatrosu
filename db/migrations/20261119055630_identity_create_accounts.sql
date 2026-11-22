-- Accounts, sessions and tokens (T-01, WBS-1.1; design: identity auth spec §5, ADR 0013).
--
-- Foreign keys follow ADR 0020 (account deletion) and db/CLAUDE.md:
-- * a column holding the user's own data is ON DELETE CASCADE;
-- * a column recording what a user did to someone else (`*_by`) is ON DELETE SET NULL and keeps
--   a `*_by_name` snapshot of the username, shown as "<name> (deleted)";
-- * every foreign key column is indexed.

CREATE TYPE identity.role AS ENUM ('user', 'moderator', 'admin');
CREATE TYPE identity.email_token_kind AS ENUM ('verify_email', 'reset_password');

CREATE TABLE identity.users (
    id                uuid          PRIMARY KEY,
    -- Login name; compared case-insensitively.
    email             citext        NOT NULL UNIQUE CHECK (char_length(email) <= 254),
    -- Public handle, changeable; other areas never store it (they store the id).
    username          citext        NOT NULL UNIQUE CHECK (username::text ~ '^[a-z0-9_]{3,30}$'),
    -- PHC string (argon2id); NULL for Google-only accounts.
    password_hash     text,
    role              identity.role NOT NULL DEFAULT 'user',
    email_verified_at timestamptz,
    created_at        timestamptz   NOT NULL DEFAULT now(),
    updated_at        timestamptz   NOT NULL DEFAULT now()
);

-- The hourly job deletes accounts still unverified after 7 days.
CREATE INDEX users_unverified ON identity.users (created_at) WHERE email_verified_at IS NULL;

-- One login on one device; its id is the JWT `sid` and the refresh token family.
CREATE TABLE identity.sessions (
    id             uuid        PRIMARY KEY,
    user_id        uuid        NOT NULL REFERENCES identity.users (id) ON DELETE CASCADE,
    created_at     timestamptz NOT NULL DEFAULT now(),
    last_used_at   timestamptz NOT NULL DEFAULT now(),
    -- Absolute end: 90 days after login.
    expires_at     timestamptz NOT NULL,
    revoked_at     timestamptz,
    revoked_reason text,
    user_agent     text CHECK (char_length(user_agent) <= 512),
    CHECK ((revoked_at IS NULL) = (revoked_reason IS NULL))
);

CREATE INDEX sessions_by_user ON identity.sessions (user_id);

-- Only the SHA-256 of a refresh token is stored.
CREATE TABLE identity.refresh_tokens (
    id          uuid        PRIMARY KEY,
    session_id  uuid        NOT NULL REFERENCES identity.sessions (id) ON DELETE CASCADE,
    token_hash  bytea       NOT NULL UNIQUE CHECK (octet_length(token_hash) = 32),
    created_at  timestamptz NOT NULL DEFAULT now(),
    expires_at  timestamptz NOT NULL,
    used_at     timestamptz,
    -- The token issued when this one was used (rotation); no foreign key, the row may be gone.
    replaced_by uuid
);

CREATE INDEX refresh_tokens_by_session ON identity.refresh_tokens (session_id);
CREATE INDEX refresh_tokens_expiry ON identity.refresh_tokens (expires_at);

-- Verification and password reset links; only the SHA-256 is stored.
CREATE TABLE identity.email_tokens (
    id         uuid                      PRIMARY KEY,
    user_id    uuid                      NOT NULL REFERENCES identity.users (id) ON DELETE CASCADE,
    kind       identity.email_token_kind NOT NULL,
    token_hash bytea                     NOT NULL UNIQUE CHECK (octet_length(token_hash) = 32),
    created_at timestamptz               NOT NULL DEFAULT now(),
    expires_at timestamptz               NOT NULL,
    used_at    timestamptz
);

CREATE INDEX email_tokens_by_user ON identity.email_tokens (user_id, kind);
CREATE INDEX email_tokens_expiry ON identity.email_tokens (expires_at);

-- Suspensions by moderators (FR-15.7) and Admins (FR-04.4). The table exists now so every token
-- resolution can check it; the routes come with authz-hardening / admin-api.
-- Active: lifted_at IS NULL AND starts_at <= now() AND (ends_at IS NULL OR ends_at > now()).
CREATE TABLE identity.suspensions (
    id                uuid        PRIMARY KEY,
    user_id           uuid        NOT NULL REFERENCES identity.users (id) ON DELETE CASCADE,
    reason            text        NOT NULL CHECK (char_length(reason) <= 1000),
    suspended_by      uuid        REFERENCES identity.users (id) ON DELETE SET NULL,
    suspended_by_name text,
    starts_at         timestamptz NOT NULL DEFAULT now(),
    -- NULL: indefinite.
    ends_at           timestamptz,
    lifted_at         timestamptz,
    lifted_by         uuid        REFERENCES identity.users (id) ON DELETE SET NULL,
    lifted_by_name    text,
    CHECK (ends_at IS NULL OR ends_at > starts_at),
    CHECK (lifted_at IS NOT NULL OR lifted_by IS NULL)
);

-- Serves the active-suspension check of every token resolution and the cascade on deletion.
CREATE INDEX suspensions_by_user ON identity.suspensions (user_id);
CREATE INDEX suspensions_by_suspender ON identity.suspensions (suspended_by)
    WHERE suspended_by IS NOT NULL;
CREATE INDEX suspensions_by_lifter ON identity.suspensions (lifted_by) WHERE lifted_by IS NOT NULL;
