-- Decisions on queue items (FR-15.6–FR-15.8): dismiss or remove, with an optional suspension
-- of the author. Design: docs/superpowers/specs/2026-12-01-moderation-decisions-design.md.

CREATE TABLE moderation.decisions (
    id              uuid        PRIMARY KEY,
    -- One decision per item (D1); a decision closes the item in the same transaction.
    item_id         uuid        NOT NULL UNIQUE
                                REFERENCES moderation.queue_items (id) ON DELETE CASCADE,
    action          text        NOT NULL CHECK (action IN ('dismiss', 'remove')),
    reason          text        CHECK (reason IN ('spam', 'harassment', 'hate_speech',
                                                  'sexual_content', 'spoiler', 'other')),
    details         text        CHECK (char_length(details) BETWEEN 1 AND 500),
    -- Set when the decision suspended the author; the suspension itself is identity's row,
    -- referred to without a foreign key (no keys across areas apart from users and films).
    suspended_until timestamptz,
    suspension_id   uuid,
    -- A record about what staff did to someone else (ADR 0020): the name outlives the account.
    decided_by      uuid        REFERENCES identity.users (id) ON DELETE SET NULL,
    decided_by_name text        NOT NULL,
    decided_at      timestamptz NOT NULL DEFAULT clock_timestamp(),
    -- D3: a removal and a suspension need a reason.
    CHECK (action = 'dismiss' OR reason IS NOT NULL),
    CHECK ((suspended_until IS NULL) = (suspension_id IS NULL)),
    CHECK (suspended_until IS NULL OR reason IS NOT NULL)
);

-- Deleting an account looks up the decisions it made (db/CLAUDE.md).
CREATE INDEX decisions_by_decider ON moderation.decisions (decided_by)
    WHERE decided_by IS NOT NULL;
-- The user and content histories list decisions newest first.
CREATE INDEX decisions_by_time ON moderation.decisions (decided_at, id);
