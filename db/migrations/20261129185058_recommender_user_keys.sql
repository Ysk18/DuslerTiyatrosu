-- Account deletion (ADR 0020, FR-01.19) for the recommender's user rows: every user column now
-- references identity.users ON DELETE CASCADE, so deleting an account also removes the user's
-- match requests (sent and received), matches, taste vector and dirty mark. Promised on #81.
--
-- The stored model keeps no per-user rows other than user_vectors; the model in memory forgets
-- a deleted user at the next refit (choice 22: a user without ratings leaves every list).

-- Rows of accounts that no longer exist (deleted before this migration) are removed first, or
-- the keys could not be added. Such rows can never be shown: nobody can act as those users.
DELETE FROM recommender.match_requests r
 WHERE NOT EXISTS (SELECT 1 FROM identity.users u WHERE u.id = r.requester_id)
    OR NOT EXISTS (SELECT 1 FROM identity.users u WHERE u.id = r.target_id);
DELETE FROM recommender.matches m
 WHERE NOT EXISTS (SELECT 1 FROM identity.users u WHERE u.id = m.user_a)
    OR NOT EXISTS (SELECT 1 FROM identity.users u WHERE u.id = m.user_b);
DELETE FROM recommender.dirty_users d
 WHERE NOT EXISTS (SELECT 1 FROM identity.users u WHERE u.id = d.user_id);
DELETE FROM recommender.user_vectors v
 WHERE NOT EXISTS (SELECT 1 FROM identity.users u WHERE u.id = v.user_id);

ALTER TABLE recommender.match_requests
    ADD CONSTRAINT match_requests_requester_id_fkey
        FOREIGN KEY (requester_id) REFERENCES identity.users (id) ON DELETE CASCADE,
    ADD CONSTRAINT match_requests_target_id_fkey
        FOREIGN KEY (target_id) REFERENCES identity.users (id) ON DELETE CASCADE;
ALTER TABLE recommender.matches
    ADD CONSTRAINT matches_user_a_fkey
        FOREIGN KEY (user_a) REFERENCES identity.users (id) ON DELETE CASCADE,
    ADD CONSTRAINT matches_user_b_fkey
        FOREIGN KEY (user_b) REFERENCES identity.users (id) ON DELETE CASCADE;
ALTER TABLE recommender.dirty_users
    ADD CONSTRAINT dirty_users_user_id_fkey
        FOREIGN KEY (user_id) REFERENCES identity.users (id) ON DELETE CASCADE;
ALTER TABLE recommender.user_vectors
    ADD CONSTRAINT user_vectors_user_id_fkey
        FOREIGN KEY (user_id) REFERENCES identity.users (id) ON DELETE CASCADE;

-- Every key column is indexed, so the cascade does not read whole tables. requester_id,
-- matches.user_a, dirty_users and user_vectors lead their primary keys and matches.user_b has
-- its own index; match_requests_target_idx is partial (open requests only), so the cascade
-- needs a full one on target_id.
CREATE INDEX match_requests_target_id_idx ON recommender.match_requests (target_id);
