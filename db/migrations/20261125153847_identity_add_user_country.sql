-- The country of "Where to watch" (FR-05.10, issue #75; identity auth spec §5, §6).
-- Every account starts in Turkey; the user changes it in the settings
-- (PATCH /api/users/me/country). The service accepts only assigned ISO 3166-1 alpha-2 codes
-- (crates/identity/src/domain.rs); the CHECK backs the format. Existing rows get 'TR' from the
-- default.
ALTER TABLE identity.users
    ADD COLUMN country text NOT NULL DEFAULT 'TR'
        CONSTRAINT users_country_check CHECK (country ~ '^[A-Z]{2}$');
