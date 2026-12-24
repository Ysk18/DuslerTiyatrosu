-- BG-PROF-10 (UI-075): a list's "updated" time now also moves when its films change. Lists
-- whose films changed after their texts get the time of their newest film.
UPDATE profile.lists l
SET updated_at = greatest(l.updated_at, f.last)
FROM (SELECT list_id, max(added_at) AS last FROM profile.list_films GROUP BY list_id) f
WHERE f.list_id = l.id;
