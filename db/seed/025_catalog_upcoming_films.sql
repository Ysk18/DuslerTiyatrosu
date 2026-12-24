-- "Coming Soon" (FR-06.2–FR-06.5) before the upcoming sync has run: three made-up films, with
-- dates counted from the day of `yarn db:reset`, so the list is never empty locally and the
-- acceptance scenarios (tests/acceptance/.../features/catalog/coming-soon.feature) have known
-- films. The ids are far above TMDB's, so no TMDB film is ever replaced. They are not
-- `added_by_sync`, so the clean-up never deletes them; with a TMDB token, the daily sync takes
-- them off tonight's list (listed = false) like any film TMDB no longer lists.
--
-- 9100001 The Lantern Keeper: Horror, Turkish date in 12 days (its worldwide date is in 10).
-- 9100002 Paper Comets: Animation and Family, no Turkish date (shows "Worldwide date"), in 20.
-- 9100003 Harbour of Echoes: Drama, Turkish date in 45 days.
-- No upcoming film is a Western (37), so that genre has no chip (its address shows the empty state).

INSERT INTO catalog.films (id, title, original_title, release_date, genre_ids) VALUES
    (9100001, 'The Lantern Keeper', 'The Lantern Keeper', current_date + 10, '{27}'),
    (9100002, 'Paper Comets',       'Paper Comets',       current_date + 20, '{16,10751}'),
    (9100003, 'Harbour of Echoes',  'Harbour of Echoes',  current_date + 40, '{18}')
ON CONFLICT (id) DO NOTHING;

INSERT INTO catalog.releases_tr (film_id, release_date, release_type) VALUES
    (9100001, current_date + 12, 3),
    (9100003, current_date + 45, 3)
ON CONFLICT (film_id) DO NOTHING;

INSERT INTO catalog.upcoming_films (film_id, listed, added_by_sync, last_listed_on) VALUES
    (9100001, true, false, current_date),
    (9100002, true, false, current_date),
    (9100003, true, false, current_date)
ON CONFLICT (film_id) DO NOTHING;
