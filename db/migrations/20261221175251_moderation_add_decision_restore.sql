-- SR-19 (#272): an Admin can undo a removal. The decision keeps who restored the content and
-- when (ADR 0020: the name outlives the account); a removal is restored at most once.
ALTER TABLE moderation.decisions
    ADD COLUMN restored_at      timestamptz,
    ADD COLUMN restored_by      uuid REFERENCES identity.users (id) ON DELETE SET NULL,
    ADD COLUMN restored_by_name text,
    ADD CONSTRAINT decisions_restore_check
        CHECK ((restored_at IS NULL) = (restored_by_name IS NULL)
               AND (restored_at IS NULL OR action = 'remove'));

-- Deleting an account looks up the restores it made (db/CLAUDE.md).
CREATE INDEX decisions_by_restorer ON moderation.decisions (restored_by)
    WHERE restored_by IS NOT NULL;
