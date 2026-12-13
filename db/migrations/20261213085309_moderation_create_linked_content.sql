-- Stored links to newly blocked domains (FR-15.4; docs/superpowers/specs/
-- 2026-12-11-moderation-linked-content-design.md). Moderation cannot read other areas' tables,
-- so `screen` keeps the link hosts of every stored text that has links, and the five-minute
-- scan looks there when a domain is blocked. Only hosts and ids: the scan reads the current
-- text from the owner area.
CREATE TABLE moderation.linked_content (
    target_kind text        NOT NULL CHECK (target_kind IN ('user', 'review', 'list', 'message',
                                                            'room', 'movie_night', 'film_event')),
    target_id   uuid        NOT NULL,
    -- The index goes with the account (ADR 0020): it is no record about anyone.
    author_id   uuid        NOT NULL REFERENCES identity.users (id) ON DELETE CASCADE,
    hosts       text[]      NOT NULL CHECK (cardinality(hosts) BETWEEN 1 AND 50),
    recorded_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (target_kind, target_id)
);

CREATE INDEX linked_content_author_idx ON moderation.linked_content (author_id);

-- `scanned_at` null: the scan of this domain has not finished. Domains blocked before the
-- index existed have nothing to scan.
ALTER TABLE moderation.blocked_domains
    ADD COLUMN scanned_at  timestamptz,
    ADD COLUMN scan_queued integer NOT NULL DEFAULT 0 CHECK (scan_queued >= 0);
UPDATE moderation.blocked_domains SET scanned_at = created_at;

-- Content one domain's scan has handled, so a run cut short or repeated queues it once. It goes
-- with the domain: blocking it again scans again.
CREATE TABLE moderation.linked_scans (
    domain      text NOT NULL REFERENCES moderation.blocked_domains (domain) ON DELETE CASCADE,
    target_kind text NOT NULL,
    target_id   uuid NOT NULL,
    PRIMARY KEY (domain, target_kind, target_id)
);
