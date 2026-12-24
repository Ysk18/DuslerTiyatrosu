-- Written by hand. DEVELOPMENT ONLY.
-- Who wrote each demo room's name and description (SEC-CHAT-15, #516): its owner, as the app
-- records it when a room is created. The seeds above insert rooms directly, after the migration
-- that filled this for older rooms has already run.
UPDATE chat.rooms r SET text_by = m.user_id, text_by_name = u.username
  FROM chat.members m JOIN identity.users u ON u.id = m.user_id
 WHERE m.room_id = r.id AND m.role = 'owner' AND r.kind <> 'direct' AND r.text_by IS NULL;
