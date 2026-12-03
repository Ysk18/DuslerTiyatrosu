//! Background jobs of the screenings area, scheduled by `services/api`.

use crate::ScreeningsService;

/// Hourly: forget idle keys of the write limit (SEC-SCR-01).
pub fn hourly(service: &ScreeningsService) {
    service.write_limit.retain_recent();
}
