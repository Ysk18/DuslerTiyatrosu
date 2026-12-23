-- SR-19 (#272): a moderator's removal of a profile is reversible by an Admin. The display name,
-- bio and photo move here instead of being erased, and the photo file is kept (the hourly
-- clean-up treats a key named here as in use). A restore moves them back where the user has
-- not set new ones; a later removal replaces the copy. Deleting the account removes the row
-- (ADR 0020), and the clean-up then removes the file.
CREATE TABLE profile.removed_about (
    user_id            uuid PRIMARY KEY REFERENCES identity.users (id) ON DELETE CASCADE,
    display_name       text,
    bio                text,
    photo_key          text,
    photo_content_type text,
    photo_byte_size    integer,
    removed_at         timestamptz NOT NULL DEFAULT now(),
    CHECK ((photo_key IS NULL) = (photo_content_type IS NULL)
           AND (photo_key IS NULL) = (photo_byte_size IS NULL))
);
