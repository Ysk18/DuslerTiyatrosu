-- The display name and bio of a cinema lobby (FR-07.1, FR-07.3). Identity owns the username;
-- the texts shown around it are the profile's. A user without a row has set neither yet (the
-- apps show the username alone).
CREATE TABLE profile.about (
    -- Deleting an account removes the row (ADR 0020).
    user_id uuid PRIMARY KEY REFERENCES identity.users (id) ON DELETE CASCADE,
    -- Trimmed by the service; the limits are `domain::MAX_DISPLAY_NAME_CHARS` and `MAX_BIO_CHARS`.
    display_name text NOT NULL CHECK (char_length(display_name) BETWEEN 1 AND 50),
    -- NULL: no bio. An empty bio is stored as NULL, never as ''.
    bio text CHECK (char_length(bio) BETWEEN 1 AND 300),
    updated_at timestamptz NOT NULL DEFAULT now()
);
