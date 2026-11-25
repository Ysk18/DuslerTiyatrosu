//! Background work of the moderation area; `services/api` schedules it.

use crate::ModerationService;

/// Every hour: forget idle rate-limit keys (identity's `KeyedLimit` rule).
pub fn hourly(service: &ModerationService) {
    service.report_limit.retain_recent();
}
