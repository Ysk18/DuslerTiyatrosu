-- A notice keeps the name of what it is about and the film it names (BG-SOC-07, BG-SOC-08;
-- FR-12.2), as they were when it was made. No backfill: older rows keep NULL and read with the
-- generic texts.

ALTER TABLE notification.notifications
    ADD COLUMN subject     text   CHECK (char_length(subject) <= 300),
    -- The film a notice names (poster). RESTRICT like every film key (db/CLAUDE.md); notices
    -- live at most 90 days, so catalog's clean-up of unused films waits that long at most.
    ADD COLUMN film_id     bigint REFERENCES catalog.films (id) ON DELETE RESTRICT,
    ADD COLUMN poster_path text   CHECK (char_length(poster_path) <= 200);
CREATE INDEX notifications_film_id ON notification.notifications (film_id) WHERE film_id IS NOT NULL;
