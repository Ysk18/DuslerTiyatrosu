-- Chat's part of the backend gaps round (docs/backend-gaps/chat.md), one part per item.

-- BG-CHAT-07: the removed users list now names who removed them (W-CHAT-05, M-CHAT-08), so the
-- record keeps that person's username after their account is deleted (ADR 0020, db/CLAUDE.md).
-- Null only for an older removal whose remover's account was already gone. No pair check with
-- `removed_by`: it would block the account deletion, which empties only the key.
ALTER TABLE chat.removals ADD COLUMN removed_by_name text;

UPDATE chat.removals r SET removed_by_name = u.username
  FROM identity.users u WHERE u.id = r.removed_by;

-- BG-CHAT-12: a member's mute switch for the room's counters (M-CHAT-10, M-CHAT-07). It is part of
-- the membership row, so it ends with the membership.
ALTER TABLE chat.members ADD COLUMN muted boolean NOT NULL DEFAULT false;
