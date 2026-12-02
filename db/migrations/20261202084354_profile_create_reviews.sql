-- Reviews of diary entries (T-08, FR-08.3; design:
-- docs/superpowers/specs/2026-11-26-profile-api-design.md §6).
--
-- One review per entry. The author and the film are the entry's, so they are not repeated here:
-- deleting the entry, or the account (through the entry), deletes the review.
CREATE TABLE profile.reviews (
    id         uuid        PRIMARY KEY,
    entry_id   uuid        NOT NULL UNIQUE REFERENCES profile.diary_entries (id) ON DELETE CASCADE,
    -- At most 5000 characters (FR-08.3); the service also refuses an empty review.
    body       text        NOT NULL CHECK (char_length(body) BETWEEN 1 AND 5000),
    spoiler    boolean     NOT NULL DEFAULT false,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    -- Set when a moderator removes the review (FR-15.6): hidden from everyone but staff.
    removed_at timestamptz
);
