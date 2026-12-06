-- Where a suspension was given and the decider's role at that moment (FR-04.5; admin-api), for
-- the history on the user's page: "by Deniz · Moderator · from the moderation queue"
-- (W-ADMIN-03). Both stay NULL on rows written before this migration.
ALTER TABLE identity.suspensions
    ADD COLUMN origin            text CHECK (origin IN ('moderation_queue', 'admin_panel')),
    ADD COLUMN suspended_by_role identity.role;
