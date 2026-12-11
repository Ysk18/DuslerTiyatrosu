-- Written by hand. DEVELOPMENT ONLY.
-- Where to watch Inception in Turkey, so the seeded Movie Night's result (W-NIGHT-05, M-NIGHT-05;
-- 095_screenings_demo_nights.sql) and the film page show a platform without asking TMDB
-- (FR-05.7, FR-13.9). Provider 8 is TMDB's id for Netflix. services/api/tests/demo_seed.rs
-- checks it.

INSERT INTO catalog.providers (id, name, logo_path, display_priority) VALUES
    (8, 'Netflix', NULL, 0);

INSERT INTO catalog.film_providers (film_id, country, kind, provider_id) VALUES
    (27205, 'TR', 'stream', 8);
