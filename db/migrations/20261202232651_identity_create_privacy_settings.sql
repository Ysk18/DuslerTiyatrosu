-- Privacy settings (FR-02.3, FR-02.4, FR-02.12; identity auth spec §5, §11.2, authz-policy).
-- One level for the whole profile and one for each section; the stricter of a section's level
-- and the profile's level applies (`AccessPolicy`). A user without a row has the defaults:
-- every level `public`, ratings used for film twins.
CREATE TYPE identity.privacy_level AS ENUM ('public', 'matches_only', 'private');

CREATE TABLE identity.privacy_settings (
    user_id               uuid                   PRIMARY KEY
                                                 REFERENCES identity.users (id) ON DELETE CASCADE,
    profile               identity.privacy_level NOT NULL DEFAULT 'public',
    diary                 identity.privacy_level NOT NULL DEFAULT 'public',
    reviews               identity.privacy_level NOT NULL DEFAULT 'public',
    lists                 identity.privacy_level NOT NULL DEFAULT 'public',
    watchlist             identity.privacy_level NOT NULL DEFAULT 'public',
    stats                 identity.privacy_level NOT NULL DEFAULT 'public',
    -- "Use my ratings for film twins" (FR-02.12): one-way; recommender reads the users who
    -- turned it off through `AccessPolicy::twin_opt_outs`.
    use_ratings_for_twins boolean                NOT NULL DEFAULT true,
    updated_at            timestamptz            NOT NULL DEFAULT now()
);

-- `twin_opt_outs()`: the few users who turned the setting off.
CREATE INDEX privacy_settings_twin_opt_outs ON identity.privacy_settings (user_id)
    WHERE NOT use_ratings_for_twins;
