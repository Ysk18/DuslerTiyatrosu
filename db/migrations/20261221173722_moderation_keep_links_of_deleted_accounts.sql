-- SR-22 (#275): the link index outlives the account. A Movie Night or Film Event stays in its
-- room after its creator deletes their account, so a domain blocked later must still find its
-- links; the row keeps only hosts and ids, and the author becomes NULL (ADR 0020). Content that
-- goes with the account leaves the index at the next scan (its owner answers NotFound).
ALTER TABLE moderation.linked_content
    DROP CONSTRAINT linked_content_author_id_fkey,
    ALTER COLUMN author_id DROP NOT NULL,
    ADD CONSTRAINT linked_content_author_id_fkey
        FOREIGN KEY (author_id) REFERENCES identity.users (id) ON DELETE SET NULL;
