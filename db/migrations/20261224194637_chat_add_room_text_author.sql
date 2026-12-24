-- SEC-CHAT-15 (SR-42, #516): a report of a room names who wrote its name and description, not
-- whoever owns the room now. The owner writes them when creating or editing the room; a new
-- owner who inherits the room has written nothing until they edit it.
--
-- A record of what a user wrote, kept as evidence after their account is deleted (ADR 0020,
-- db/CLAUDE.md): `SET NULL` plus a username snapshot. `text_by_name` is null only for a room
-- whose writer was already unknown here (no owner when this migration ran). No pair check: it
-- would block the account deletion, which empties only the key.
ALTER TABLE chat.rooms
    ADD COLUMN text_by uuid REFERENCES identity.users (id) ON DELETE SET NULL,
    ADD COLUMN text_by_name text;

-- Deleting an account looks up the rooms whose texts it wrote.
CREATE INDEX rooms_text_by_idx ON chat.rooms (text_by) WHERE text_by IS NOT NULL;

-- Rooms from before this migration: the current owner is the best record there is (it is what
-- the reports named until now). A private conversation has no texts.
UPDATE chat.rooms r SET text_by = m.user_id, text_by_name = u.username
  FROM chat.members m JOIN identity.users u ON u.id = m.user_id
 WHERE m.room_id = r.id AND m.role = 'owner' AND r.kind <> 'direct';
