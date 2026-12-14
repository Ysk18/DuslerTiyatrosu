-- Why an Admin lifted a suspension (W-ADMIN-06; admin-web, Emre's decision of 2026-12-03), for
-- the user's history: "Suspension lifted · by Burak · Admin · Reason: Appeal accepted"
-- (W-ADMIN-03). The lift route requires it with the suspension reason's rule (1–1000
-- characters after surrounding spaces, checked in Rust). Lifts recorded before this migration
-- keep NULL; a reason only goes with a lift.
ALTER TABLE identity.suspensions
    ADD COLUMN lift_reason text CHECK (char_length(lift_reason) BETWEEN 1 AND 1000),
    ADD CONSTRAINT suspensions_lift_reason_needs_a_lift
        CHECK (lift_reason IS NULL OR lifted_at IS NOT NULL);
