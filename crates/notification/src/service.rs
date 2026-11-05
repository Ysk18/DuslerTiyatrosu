use sqlx::PgPool;

/// Use cases of the notification area. Other crates reach notification data only through this type.
#[derive(Clone)]
pub struct NotificationService {
    #[expect(dead_code, reason = "read by the first use case (WBS-12.1)")]
    db: PgPool,
}

impl NotificationService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}
