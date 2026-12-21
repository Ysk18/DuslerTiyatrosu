//! Background jobs of the screenings area, scheduled by `services/api`.

use crate::ScreeningsService;

/// Hourly: forget idle keys of the write and create limits (SEC-SCR-01, SR-25).
pub fn hourly(service: &ScreeningsService) {
    service.write_limit.retain_recent();
    service.create_limit.retain_recent();
}

/// How often `services/api` runs [`every_minute`].
pub const DUE_EVERY: std::time::Duration = std::time::Duration::from_secs(60);

/// Every minute: the Movie Night steps that are due (design J1 steps 2–4). Every step is a
/// conditional update, so a late or repeated run is safe (NFR-33).
pub async fn every_minute(service: &ScreeningsService) {
    match service.run_due(service.now()).await {
        Ok(report) if report == crate::DueReport::default() => {}
        Ok(report) => tracing::info!(?report, "movie night steps"),
        Err(error) => tracing::error!(%error, "movie night steps failed; retrying next minute"),
    }
}
