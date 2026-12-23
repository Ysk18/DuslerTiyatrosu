-- The app session whose hand-off code made a web session (SR-27, #280, ADR 0036). A web session
-- with a parent lives only while the parent does: revoking the parent revokes it in the same
-- transaction, and its refresh and its access token stop working once the parent is revoked,
-- past its end or deleted. Sessions made by a login have none. CASCADE: the clean-up deletes an
-- ended parent with its children, which ended with it.
ALTER TABLE identity.sessions
    ADD COLUMN parent_id uuid REFERENCES identity.sessions (id) ON DELETE CASCADE;

CREATE INDEX sessions_by_parent ON identity.sessions (parent_id) WHERE parent_id IS NOT NULL;
