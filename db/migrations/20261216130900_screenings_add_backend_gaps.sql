-- Backend gaps (docs/backend-gaps/screenings.md): BG-SCR-04, BG-SCR-05, BG-SCR-06.

-- BG-SCR-04: how the winner was decided, stored with it (backfill from the votes left).
ALTER TABLE screenings.movie_nights
    ADD COLUMN winner_yes integer CHECK (winner_yes >= 0),
    ADD COLUMN decision   text    CHECK (decision IN ('votes', 'tie_break', 'pick'));
UPDATE screenings.movie_nights n
   SET winner_yes = (SELECT count(*) FROM screenings.night_votes v
                      WHERE v.night_id = n.id AND v.film_id = n.winner_film_id AND v.yes)
 WHERE winner_film_id IS NOT NULL;
UPDATE screenings.movie_nights n
   SET decision = CASE
         WHEN n.winner_yes = 0 THEN 'pick'
         WHEN EXISTS (SELECT 1 FROM screenings.night_candidates c
                       WHERE c.night_id = n.id AND c.film_id <> n.winner_film_id
                         AND (SELECT count(*) FROM screenings.night_votes v
                               WHERE v.night_id = c.night_id AND v.film_id = c.film_id AND v.yes)
                             = n.winner_yes) THEN 'tie_break'
         ELSE 'votes' END
 WHERE winner_film_id IS NOT NULL;
ALTER TABLE screenings.movie_nights
    ADD CONSTRAINT movie_nights_decision_winner_check
        CHECK ((winner_film_id IS NULL) = (decision IS NULL)),
    ADD CONSTRAINT movie_nights_decision_yes_check
        CHECK ((decision IS NULL) = (winner_yes IS NULL));

-- BG-SCR-05: the start before the latest move.
ALTER TABLE screenings.movie_nights ADD COLUMN previous_starts_at timestamptz;
ALTER TABLE screenings.film_events  ADD COLUMN previous_starts_at timestamptz;

-- BG-SCR-06: who cancelled (ADR 0020: SET NULL plus the name shown on the card) and the note.
ALTER TABLE screenings.movie_nights
    ADD COLUMN cancelled_by      uuid REFERENCES identity.users (id) ON DELETE SET NULL,
    ADD COLUMN cancelled_by_name text,
    ADD COLUMN cancel_note       text CHECK (char_length(cancel_note) BETWEEN 1 AND 200),
    ADD CONSTRAINT movie_nights_cancel_note_name_check
        CHECK (cancel_note IS NULL OR cancelled_by_name IS NOT NULL);
ALTER TABLE screenings.film_events
    ADD COLUMN cancelled_by      uuid REFERENCES identity.users (id) ON DELETE SET NULL,
    ADD COLUMN cancelled_by_name text,
    ADD COLUMN cancel_note       text CHECK (char_length(cancel_note) BETWEEN 1 AND 200),
    ADD CONSTRAINT film_events_cancel_note_name_check
        CHECK (cancel_note IS NULL OR cancelled_by_name IS NOT NULL);
UPDATE screenings.movie_nights SET cancelled_by = created_by, cancelled_by_name = created_by_name
 WHERE cancel_reason = 'creator';
UPDATE screenings.film_events SET cancelled_by = created_by, cancelled_by_name = created_by_name
 WHERE cancel_reason = 'creator';
CREATE INDEX movie_nights_cancelled_by_idx ON screenings.movie_nights (cancelled_by)
    WHERE cancelled_by IS NOT NULL;
CREATE INDEX film_events_cancelled_by_idx ON screenings.film_events (cancelled_by)
    WHERE cancelled_by IS NOT NULL;
