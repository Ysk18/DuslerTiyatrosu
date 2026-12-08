-- Written by hand. DEVELOPMENT ONLY.
-- A private room for the Movie Night and Film Event acceptance scenarios
-- (tests/acceptance, features/screenings; screenings.roomId in testdata.properties): demo04
-- owns it and demo05 is a member, both from the sci-fi taste group. Its night is in
-- 095_screenings_demo_nights.sql. services/api/tests/demo_seed.rs checks both.

INSERT INTO chat.rooms (id, kind, name, description) VALUES
    ('01900000-0000-7000-8000-00000000c001', 'private', 'Sci-fi Fridays',
     'Online Movie Nights of the sci-fi group.');

INSERT INTO chat.members (room_id, user_id, role) VALUES
    ('01900000-0000-7000-8000-00000000c001', '01900000-0000-7000-8000-000000000104', 'owner'),
    ('01900000-0000-7000-8000-00000000c001', '01900000-0000-7000-8000-000000000105', 'member');
