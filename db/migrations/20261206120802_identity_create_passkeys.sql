-- Passkeys (identity auth spec §5, §31; FR-01.16; auth-passkey).
--
-- `passkeys`: one row per WebAuthn credential a user added in Account. `passkey` is webauthn-rs'
-- `Passkey` as JSON (public key, counter, flags); it is updated after every login, when the
-- counter moves. `credential_id` is the authenticator's id for it, unique across all accounts.
-- `aaguid` names the kind of authenticator (a hint for the list, never a security decision).
CREATE TABLE identity.passkeys (
    id            uuid        PRIMARY KEY,
    user_id       uuid        NOT NULL REFERENCES identity.users (id) ON DELETE CASCADE,
    credential_id bytea       NOT NULL UNIQUE,
    passkey       jsonb       NOT NULL,
    name          text        NOT NULL CHECK (char_length(name) BETWEEN 1 AND 64),
    aaguid        uuid,
    created_at    timestamptz NOT NULL DEFAULT now(),
    last_used_at  timestamptz
);

CREATE INDEX passkeys_user_id_idx ON identity.passkeys (user_id);

-- A ceremony in progress: webauthn-rs' registration or authentication state, which holds the
-- challenge. Single use (the finish deletes the row) and valid for 5 minutes. A login challenge
-- has no user: the passkey names the account only at the finish. Never logged.
CREATE TABLE identity.webauthn_challenges (
    id         uuid        PRIMARY KEY,
    user_id    uuid        REFERENCES identity.users (id) ON DELETE CASCADE,
    kind       text        NOT NULL CHECK (kind IN ('register', 'login')),
    state      jsonb       NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz NOT NULL,
    CHECK ((kind = 'register') = (user_id IS NOT NULL))
);

CREATE INDEX webauthn_challenges_user_id_idx ON identity.webauthn_challenges (user_id);
-- The hourly clean-up deletes by expiry.
CREATE INDEX webauthn_challenges_expires_at_idx ON identity.webauthn_challenges (expires_at);
