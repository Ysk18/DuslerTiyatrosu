use sqlx::PgPool;

/// Use cases of the moderation area. Other crates reach moderation data only through this type.
#[derive(Clone)]
pub struct ModerationService {
    #[expect(dead_code, reason = "read by the first use case (WBS-15.1)")]
    db: PgPool,
}

impl ModerationService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}
