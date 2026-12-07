-- The reason an Admin gives when removing a blue tick (W-ADMIN-07, FR-03.5), shown to the user
-- on their status card. Required for every new revocation (the service checks it, product
-- owner 2026-12-06); rows revoked before this migration keep NULL, so the table only bounds it.
ALTER TABLE identity.verification_requests
    ADD COLUMN revocation_reason text
        CHECK (char_length(revocation_reason) BETWEEN 1 AND 500),
    ADD CHECK (revocation_reason IS NULL OR revoked_at IS NOT NULL);
