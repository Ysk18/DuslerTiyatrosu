-- Google accounts linked to Solaris accounts (identity auth spec §5, D8, §8.3; auth-google). A
-- row means: the Google account `subject` (the ID token's `sub`, stable for the life of the
-- Google account) signs in as `user_id`. `email` is the Google account's address at its last
-- sign-in or link, shown in the account settings; the account's own e-mail is in `users`.
-- One Google account per Solaris account and one Solaris account per Google account.
CREATE TABLE identity.oauth_identities (
    provider   text        NOT NULL CHECK (provider IN ('google')),
    subject    text        NOT NULL,
    user_id    uuid        NOT NULL REFERENCES identity.users (id) ON DELETE CASCADE,
    email      citext      NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (provider, subject),
    -- Also the index of the foreign key (deleting a user looks rows up by `user_id`).
    UNIQUE (user_id, provider)
);
