-- Minimal catalogue so other areas can reference catalog.films before the TMDB import
-- (WBS-5.1) runs. The importer upserts the same ids with full data. Credit ids starting with
-- 'seed-' are placeholders; the importer's TMDB credits replace them.

INSERT INTO catalog.genres (id, name) VALUES
    (28, 'Action'), (12, 'Adventure'), (16, 'Animation'), (35, 'Comedy'), (80, 'Crime'),
    (99, 'Documentary'), (18, 'Drama'), (10751, 'Family'), (14, 'Fantasy'), (36, 'History'),
    (27, 'Horror'), (10402, 'Music'), (9648, 'Mystery'), (10749, 'Romance'),
    (878, 'Science Fiction'), (10770, 'TV Movie'), (53, 'Thriller'), (10752, 'War'),
    (37, 'Western')
ON CONFLICT (id) DO NOTHING;

INSERT INTO catalog.films (id, title, original_title, original_language, overview, release_date, runtime_minutes) VALUES
    (27205, 'Inception', 'Inception', 'en',
     'A thief who steals secrets through dream-sharing technology is given the inverse task of planting an idea.',
     '2010-07-15', 148),
    (157336, 'Interstellar', 'Interstellar', 'en',
     'A team of explorers travels through a wormhole in space to ensure humanity''s survival.',
     '2014-11-05', 169)
ON CONFLICT (id) DO NOTHING;

INSERT INTO catalog.film_genres (film_id, genre_id) VALUES
    (27205, 28), (27205, 878), (27205, 12),
    (157336, 12), (157336, 18), (157336, 878)
ON CONFLICT DO NOTHING;

INSERT INTO catalog.people (id, name, known_for_department) VALUES
    (525, 'Christopher Nolan', 'Directing'),
    (6193, 'Leonardo DiCaprio', 'Acting'),
    (10297, 'Matthew McConaughey', 'Acting')
ON CONFLICT (id) DO NOTHING;

INSERT INTO catalog.credits (id, film_id, person_id, kind, character, department, job, position) VALUES
    ('seed-27205-525',   27205,  525,   'crew', NULL,          'Directing', 'Director', 0),
    ('seed-27205-6193',  27205,  6193,  'cast', 'Cobb',        NULL,        NULL,       0),
    ('seed-157336-525',  157336, 525,   'crew', NULL,          'Directing', 'Director', 0),
    ('seed-157336-10297', 157336, 10297, 'cast', 'Cooper',     NULL,        NULL,       0)
ON CONFLICT (id) DO NOTHING;
