use sqlx::PgPool;

/// Use cases of the screenings area. Other crates reach screenings data only through this type.
#[derive(Clone)]
pub struct ScreeningsService {
    #[expect(dead_code, reason = "read by the first use case (WBS-13.1)")]
    db: PgPool,
}

impl ScreeningsService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}
