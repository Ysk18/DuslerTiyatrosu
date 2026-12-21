-- Written by hand. DEVELOPMENT ONLY.
-- A decided Movie Night in the room of 090_chat_demo_rooms.sql (screenings.decidedNightId in
-- tests/acceptance/projects/solaris/testdata.properties): demo04 created it, demo04 and demo05
-- both said yes to Inception, and it starts 30 days after the seed is loaded, so the result
-- shows the countdown and where to watch it (W-NIGHT-05, M-NIGHT-05; FR-13.8, FR-13.9; the
-- platform comes from 045_catalog_demo_providers.sql). Next to it, a night still voting
-- (screenings.votingNightId) and a Film Event (screenings.eventId) that demo05 has not joined,
-- for the join and going scenarios. Each has its card in the room's timeline.
-- services/api/tests/demo_seed.rs checks all three and the decided night's card.

INSERT INTO screenings.movie_nights
    (id, room_id, created_by, created_by_name, title, starts_at, voting_deadline, state,
     winner_film_id, ends_at, winner_yes, decision)
VALUES
    ('01900000-0000-7000-8000-00000000c101', '01900000-0000-7000-8000-00000000c001',
     '01900000-0000-7000-8000-000000000104', 'demo04', 'Dream heist night',
     date_trunc('hour', now()) + interval '30 days 20 hours',
     date_trunc('hour', now()) - interval '1 day', 'scheduled',
     27205, date_trunc('hour', now()) + interval '30 days 20 hours 148 minutes',
     2, 'votes');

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

-- A night still voting that demo05 has not joined (screenings.votingNightId): its deadline is 29
-- days after the seed is loaded.
INSERT INTO screenings.movie_nights
    (id, room_id, created_by, created_by_name, title, starts_at, voting_deadline, state)
VALUES
    ('01900000-0000-7000-8000-00000000c102', '01900000-0000-7000-8000-00000000c001',
     '01900000-0000-7000-8000-000000000104', 'demo04', 'Space night',
     date_trunc('hour', now()) + interval '30 days 20 hours',
     date_trunc('hour', now()) + interval '29 days 20 hours', 'voting');

INSERT INTO screenings.night_participants (night_id, user_id) VALUES
    ('01900000-0000-7000-8000-00000000c102', '01900000-0000-7000-8000-000000000104');

INSERT INTO screenings.night_candidates (night_id, film_id, source, added_by, added_by_name) VALUES
    ('01900000-0000-7000-8000-00000000c102', 157336, 'added',
     '01900000-0000-7000-8000-000000000104', 'demo04');

-- A Film Event demo05 is not going to yet (screenings.eventId); demo04, its creator, is going.
INSERT INTO screenings.film_events
    (id, room_id, created_by, created_by_name, film_id, starts_at, venue_name, venue_address,
     ticket_url)
VALUES
    ('01900000-0000-7000-8000-00000000c301', '01900000-0000-7000-8000-00000000c001',
     '01900000-0000-7000-8000-000000000104', 'demo04', 157336,
     date_trunc('hour', now()) + interval '30 days 19 hours', 'Atlas 1948',
     'İstiklal Cd. 131, Beyoğlu, İstanbul', 'https://tickets.example/atlas');

INSERT INTO screenings.event_participants (event_id, user_id) VALUES
    ('01900000-0000-7000-8000-00000000c301', '01900000-0000-7000-8000-000000000104');

INSERT INTO chat.messages (id, room_id, card_kind, card_id, card_author_id) VALUES
    ('01900000-0000-7000-8000-00000000c202', '01900000-0000-7000-8000-00000000c001',
     'movie_night', '01900000-0000-7000-8000-00000000c102', '01900000-0000-7000-8000-000000000104'),
    ('01900000-0000-7000-8000-00000000c203', '01900000-0000-7000-8000-00000000c001',
     'film_event', '01900000-0000-7000-8000-00000000c301', '01900000-0000-7000-8000-000000000104');
