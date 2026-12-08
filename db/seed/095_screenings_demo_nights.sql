-- Written by hand. DEVELOPMENT ONLY.
-- A decided Movie Night in the room of 090_chat_demo_rooms.sql (screenings.decidedNightId in
-- tests/acceptance/projects/solaris/testdata.properties): demo04 created it, demo04 and demo05
-- both said yes to Inception, and it starts 30 days after the seed is loaded, so the result
-- shows the countdown and where to watch it (W-NIGHT-05, M-NIGHT-05; FR-13.8, FR-13.9). Its card
-- is in the room's timeline. services/api/tests/demo_seed.rs checks it.

INSERT INTO screenings.movie_nights
    (id, room_id, created_by, created_by_name, title, starts_at, voting_deadline, state,
     winner_film_id, ends_at)
VALUES
    ('01900000-0000-7000-8000-00000000c101', '01900000-0000-7000-8000-00000000c001',
     '01900000-0000-7000-8000-000000000104', 'demo04', 'Dream heist night',
     date_trunc('hour', now()) + interval '30 days 20 hours',
     date_trunc('hour', now()) - interval '1 day', 'scheduled',
     27205, date_trunc('hour', now()) + interval '30 days 20 hours 148 minutes');

INSERT INTO screenings.night_participants (night_id, user_id) VALUES
    ('01900000-0000-7000-8000-00000000c101', '01900000-0000-7000-8000-000000000104'),
    ('01900000-0000-7000-8000-00000000c101', '01900000-0000-7000-8000-000000000105');

INSERT INTO screenings.night_candidates (night_id, film_id, source, added_by, added_by_name) VALUES
    ('01900000-0000-7000-8000-00000000c101', 27205, 'added',
     '01900000-0000-7000-8000-000000000104', 'demo04'),
    ('01900000-0000-7000-8000-00000000c101', 157336, 'suggested', NULL, NULL);

INSERT INTO screenings.night_votes (night_id, film_id, user_id, yes) VALUES
    ('01900000-0000-7000-8000-00000000c101', 27205, '01900000-0000-7000-8000-000000000104', true),
    ('01900000-0000-7000-8000-00000000c101', 27205, '01900000-0000-7000-8000-000000000105', true),
    ('01900000-0000-7000-8000-00000000c101', 157336, '01900000-0000-7000-8000-000000000104', false),
    ('01900000-0000-7000-8000-00000000c101', 157336, '01900000-0000-7000-8000-000000000105', false);

-- The night's card in the room (chat owns the timeline; FR-11.15).
INSERT INTO chat.messages (id, room_id, card_kind, card_id, card_author_id) VALUES
    ('01900000-0000-7000-8000-00000000c201', '01900000-0000-7000-8000-00000000c001',
     'movie_night', '01900000-0000-7000-8000-00000000c101', '01900000-0000-7000-8000-000000000104');
