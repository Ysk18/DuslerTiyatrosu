-- Blocks between users (FR-02.6, FR-02.7; identity auth spec §5, authz-policy). A row means
-- `blocker` blocked `blocked`; `AccessPolicy` reads it in both directions, so either row hides
-- the two users from each other. Two rows are two separate blocks: unblocking removes only the
-- caller's own.
CREATE TABLE identity.blocks (
    blocker    uuid        NOT NULL REFERENCES identity.users (id) ON DELETE CASCADE,
    blocked    uuid        NOT NULL REFERENCES identity.users (id) ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (blocker, blocked),
    CHECK (blocker <> blocked)
);

-- `blocked_with(user)` reads both directions; the primary key serves `blocker = $1`, this one
-- `blocked = $1` and the cascade when the blocked account is deleted.
CREATE INDEX blocks_by_blocked ON identity.blocks (blocked);
