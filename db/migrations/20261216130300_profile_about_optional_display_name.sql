-- BG-PROF-06 (UI-173): the display name may be empty; the apps then show the username. A row
-- holds at least one of the two texts: clearing both deletes the row instead.
-- Existing rows all have a display name, so the new check holds for them.
ALTER TABLE profile.about ALTER COLUMN display_name DROP NOT NULL;
ALTER TABLE profile.about
    ADD CONSTRAINT about_not_empty CHECK (display_name IS NOT NULL OR bio IS NOT NULL);
