-- Profile photos (FR-07.4). The file itself is in the photo store (in memory in development
-- until the S3 store; a private Supabase Storage bucket in production, ADR 0004, issue #52).
-- This row only says which stored object is the user's current photo.
CREATE TABLE profile.photos (
    -- Deleting an account removes the row (ADR 0020); the hourly clean-up then removes the
    -- object no row names (SEC-PROF-06).
    user_id uuid PRIMARY KEY REFERENCES identity.users (id) ON DELETE CASCADE,
    -- `<uuid>.<ext>`, chosen by the server, never taken from the upload.
    object_key text NOT NULL UNIQUE,
    content_type text NOT NULL
        CHECK (content_type IN ('image/jpeg', 'image/png', 'image/webp')),
    byte_size integer NOT NULL CHECK (byte_size BETWEEN 1 AND 5242880),
    updated_at timestamptz NOT NULL DEFAULT now()
);
