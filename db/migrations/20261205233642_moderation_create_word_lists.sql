-- Word lists, blocked domains and flag-only mode, stored so they survive a restart
-- (FR-15.1, FR-15.2, FR-15.3, FR-15.9; docs/superpowers/specs/2026-12-06-moderation-word-lists-design.md).
-- The API loads them into memory at startup and again after every change.

CREATE TABLE moderation.word_entries (
    id            uuid PRIMARY KEY,
    list          text        NOT NULL CHECK (list IN ('en', 'tr')),
    -- As staff typed it, trimmed; shown in W-MOD-06.
    word          text        NOT NULL CHECK (char_length(word) BETWEEN 1 AND 60),
    -- Lower-cased the list's way, words joined by one space (design W1).
    word_key      text        NOT NULL,
    action        text        NOT NULL CHECK (action IN ('block', 'flag')),
    -- Who added it, kept as a name after their account is deleted (ADR 0020).
    added_by      uuid        REFERENCES identity.users (id) ON DELETE SET NULL,
    added_by_name text        NOT NULL,
    created_at    timestamptz NOT NULL DEFAULT clock_timestamp(),
    UNIQUE (list, word_key)
);

CREATE INDEX word_entries_added_by_idx ON moderation.word_entries (added_by);

CREATE TABLE moderation.blocked_domains (
    -- Lower-case, without scheme, path or port (design W3).
    domain        text PRIMARY KEY CHECK (char_length(domain) BETWEEN 3 AND 253),
    added_by      uuid        REFERENCES identity.users (id) ON DELETE SET NULL,
    added_by_name text        NOT NULL,
    created_at    timestamptz NOT NULL DEFAULT clock_timestamp()
);

CREATE INDEX blocked_domains_added_by_idx ON moderation.blocked_domains (added_by);

-- One row: the filter's mode (FR-15.2). Only an Admin changes it.
CREATE TABLE moderation.settings (
    id              boolean PRIMARY KEY DEFAULT true CHECK (id),
    flag_only       boolean     NOT NULL DEFAULT false,
    changed_by      uuid        REFERENCES identity.users (id) ON DELETE SET NULL,
    changed_by_name text,
    changed_at      timestamptz
);

CREATE INDEX settings_changed_by_idx ON moderation.settings (changed_by);

INSERT INTO moderation.settings (id) VALUES (true);
