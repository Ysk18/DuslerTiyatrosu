-- SR-22 (#275): the link index keeps the rows of a Movie Night or a Film Event after its
-- creator deletes their account: they stay in their room, so a domain blocked later must still
-- find their links. Only hosts and ids are kept, and the author becomes NULL (ADR 0020).
-- Every other row of the account (a profile, a review, a list, a message) is deleted in the
-- deletion's transaction by moderation's deletion step (#424 review), as the cascade did before.
ALTER TABLE moderation.linked_content
    DROP CONSTRAINT linked_content_author_id_fkey,
    ALTER COLUMN author_id DROP NOT NULL,
    ADD CONSTRAINT linked_content_author_id_fkey
        FOREIGN KEY (author_id) REFERENCES identity.users (id) ON DELETE SET NULL;
