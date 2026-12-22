//! Background work of the moderation area; `services/api` schedules it.

use crate::ModerationService;

/// Every hour: forget idle rate-limit keys (identity's `KeyedLimit` rule).
pub fn hourly(service: &ModerationService) {
    service.report_limit.retain_recent();
    service.decision_limit.retain_recent();
}

/// How often `services/api` runs [`every_five_minutes`].
pub const SCAN_EVERY: std::time::Duration = std::time::Duration::from_secs(5 * 60);

/// Every five minutes: queue stored content that links to a newly blocked domain (FR-15.4). A
/// failure is logged; the next run goes on where this one stopped.
pub async fn every_five_minutes(service: &ModerationService) {
    match service.scan_linked_content().await {
        Ok(0) => {}
        Ok(queued) => tracing::info!(queued, "linked content queued for blocked domains"),
        Err(error) => tracing::error!(%error, "linked content scan failed"),
    }
}
