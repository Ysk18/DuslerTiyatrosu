-- Role changes (FR-04.3, FR-04.5; admin-api): every change of a user's role, with who made it
-- and when, for the history on the user's page in the admin panel.
--
-- Foreign keys follow ADR 0020: the row is the user's own history (ON DELETE CASCADE); the Admin
-- who made the change is ON DELETE SET NULL with a snapshot of their username, so the history
-- reads "<name> (deleted)" after that account is gone. A row with neither is the operator's
-- `grant_admin` on the server (identity auth spec §6.2). Every foreign key column is indexed.
CREATE TABLE identity.role_changes (
    id              uuid          PRIMARY KEY,
    user_id         uuid          NOT NULL REFERENCES identity.users (id) ON DELETE CASCADE,
    old_role        identity.role NOT NULL,
    new_role        identity.role NOT NULL,
    changed_by      uuid          REFERENCES identity.users (id) ON DELETE SET NULL,
    changed_by_name text,
    changed_at      timestamptz   NOT NULL DEFAULT now(),
    -- Only real changes are recorded.
    CHECK (old_role <> new_role),
    -- The pair follows the name snapshot: deleting the Admin clears only the key.
    CHECK (changed_by IS NULL OR changed_by_name IS NOT NULL)
);

-- The user's history, newest first (also serves the cascade on deletion).
CREATE INDEX role_changes_by_user ON identity.role_changes (user_id, changed_at DESC);
-- The SET NULL of a deleted Admin.
CREATE INDEX role_changes_by_changer ON identity.role_changes (changed_by)
    WHERE changed_by IS NOT NULL;
