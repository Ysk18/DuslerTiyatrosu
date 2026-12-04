-- Keys from chat's user columns to identity.users (ADR 0020, db/CLAUDE.md). Deleting an account
-- deletes the user row; the database then removes the user's own chat data and keeps the rows
-- shared with others, without the user.
--
-- CASCADE, the user's own data: memberships, read marks, removals of the user, private
-- conversation pairs and text messages.
-- SET NULL, kept without the user: the author of a Movie Night / Film Event card (the night
-- stays for the other participants), and who removed someone, created an invite or deleted a
-- message. Chat shows none of these names, so there is no `<column>_name` snapshot; a screen
-- that shows one adds it.
-- Not covered here: a room whose owner deletes their account keeps no owner, and a private
-- conversation keeps its other side, until identity's deletion step calls chat first (#67;
-- ignored tests in crates/chat/tests/account_deletion.rs).

-- Cards get their own author column, so that text messages can cascade and cards survive.
ALTER TABLE chat.messages ADD COLUMN card_author_id uuid;
UPDATE chat.messages SET card_author_id = author_id WHERE card_kind IS NOT NULL;
ALTER TABLE chat.messages ALTER COLUMN author_id DROP NOT NULL;
UPDATE chat.messages SET author_id = NULL WHERE card_kind IS NOT NULL;

-- `deleted_by` becomes NULL when the deleting moderator's account goes: a deletion is marked by
-- `deleted_at` alone (a pair check would block the account deletion).
ALTER TABLE chat.messages
    DROP CONSTRAINT messages_deleted_check,
    ADD CONSTRAINT messages_deleted_check CHECK (deleted_at IS NOT NULL OR deleted_by IS NULL),
    ADD CONSTRAINT messages_author_check CHECK ((card_kind IS NULL) = (author_id IS NOT NULL)),
    ADD CONSTRAINT messages_card_author_check CHECK (card_kind IS NOT NULL OR card_author_id IS NULL),
    ADD FOREIGN KEY (author_id) REFERENCES identity.users (id) ON DELETE CASCADE,
    ADD FOREIGN KEY (card_author_id) REFERENCES identity.users (id) ON DELETE SET NULL,
    ADD FOREIGN KEY (deleted_by) REFERENCES identity.users (id) ON DELETE SET NULL;

CREATE INDEX messages_author_id_idx ON chat.messages (author_id) WHERE author_id IS NOT NULL;
CREATE INDEX messages_card_author_id_idx ON chat.messages (card_author_id)
    WHERE card_author_id IS NOT NULL;
CREATE INDEX messages_deleted_by_idx ON chat.messages (deleted_by) WHERE deleted_by IS NOT NULL;

-- Memberships: `members_user_id_idx` already exists.
ALTER TABLE chat.members
    ADD FOREIGN KEY (user_id) REFERENCES identity.users (id) ON DELETE CASCADE;

-- The pair's primary key starts with `user_low`; `user_high` needs its own index.
ALTER TABLE chat.conversations
    ADD FOREIGN KEY (user_low) REFERENCES identity.users (id) ON DELETE CASCADE,
    ADD FOREIGN KEY (user_high) REFERENCES identity.users (id) ON DELETE CASCADE;
CREATE INDEX conversations_user_high_idx ON chat.conversations (user_high);

-- A removal of the user goes with them; a removal they made stays.
ALTER TABLE chat.removals ALTER COLUMN removed_by DROP NOT NULL;
ALTER TABLE chat.removals
    ADD FOREIGN KEY (user_id) REFERENCES identity.users (id) ON DELETE CASCADE,
    ADD FOREIGN KEY (removed_by) REFERENCES identity.users (id) ON DELETE SET NULL;
CREATE INDEX removals_user_id_idx ON chat.removals (user_id);
CREATE INDEX removals_removed_by_idx ON chat.removals (removed_by) WHERE removed_by IS NOT NULL;

-- An invite belongs to the room: it keeps working until it expires or is revoked.
ALTER TABLE chat.invites ALTER COLUMN created_by DROP NOT NULL;
ALTER TABLE chat.invites
    ADD FOREIGN KEY (created_by) REFERENCES identity.users (id) ON DELETE SET NULL;
CREATE INDEX invites_created_by_idx ON chat.invites (created_by) WHERE created_by IS NOT NULL;

ALTER TABLE chat.read_marks
    ADD FOREIGN KEY (user_id) REFERENCES identity.users (id) ON DELETE CASCADE;
CREATE INDEX read_marks_user_id_idx ON chat.read_marks (user_id);
