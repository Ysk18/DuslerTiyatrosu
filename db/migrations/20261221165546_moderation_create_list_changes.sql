-- Every change to the word lists, the blocked domains and flag-only mode, with who made it
-- (SR-50, #303): a Moderator can no longer turn blocking off entry by entry without a trace.
-- Append-only: the service only inserts. Staff entries, not personal data; the actor is kept
-- as a name after their account is deleted (ADR 0020).

CREATE TABLE moderation.list_changes (
    id          uuid PRIMARY KEY,
    changed_at  timestamptz NOT NULL DEFAULT clock_timestamp(),
    actor_id    uuid        REFERENCES identity.users (id) ON DELETE SET NULL,
    actor_name  text        NOT NULL,
    change      text        NOT NULL CHECK (change IN (
                    'word_added', 'word_changed', 'word_removed',
                    'domain_blocked', 'domain_unblocked', 'flag_only_changed')),
    -- Word entries: the list, the entry as staff typed it, its action before and after.
    list        text        CHECK (list IN ('en', 'tr')),
    word        text,
    from_action text        CHECK (from_action IN ('block', 'flag')),
    action      text        CHECK (action IN ('block', 'flag')),
    -- Blocked domains, as stored (lower case, ASCII).
    domain      text,
    -- Flag-only mode after the change.
    flag_only   boolean,
    CHECK (CASE
        WHEN change LIKE 'word_%' THEN list IS NOT NULL AND word IS NOT NULL
                                       AND domain IS NULL AND flag_only IS NULL
        WHEN change LIKE 'domain_%' THEN domain IS NOT NULL AND list IS NULL AND word IS NULL
                                         AND flag_only IS NULL
        ELSE flag_only IS NOT NULL AND list IS NULL AND word IS NULL AND domain IS NULL
    END)
);

CREATE INDEX list_changes_actor_id_idx ON moderation.list_changes (actor_id);
CREATE INDEX list_changes_changed_at_idx ON moderation.list_changes (changed_at);
