-- Spoiler marks (FR-11.17, FR-15.12; moderation contract K6): the owner or a room moderator marks
-- someone else's message as a spoiler instead of deleting it. One mark per message; removing the
-- mark deletes the row, so a removed mark no longer counts towards FR-15.12.
--
-- Keys follow ADR 0020: the mark goes with the message (and a text message goes with its
-- author's account); who marked is a record about another person, so `marked_by` is
-- ON DELETE SET NULL. Chat shows no marker names, so there is no snapshot here; moderation keeps
-- its own (`moderation.spoiler_marks.marked_by_name`).

CREATE TABLE chat.spoiler_marks (
    message_id uuid        PRIMARY KEY REFERENCES chat.messages (id) ON DELETE CASCADE,
    marked_by  uuid        REFERENCES identity.users (id) ON DELETE SET NULL,
    marked_at  timestamptz NOT NULL DEFAULT clock_timestamp()
);

-- Deleting an account looks up the marks it made (db/CLAUDE.md).
CREATE INDEX spoiler_marks_marked_by_idx ON chat.spoiler_marks (marked_by)
    WHERE marked_by IS NOT NULL;
-- FR-15.12 counts an author's marks by time.
CREATE INDEX spoiler_marks_marked_at_idx ON chat.spoiler_marks (marked_at);
