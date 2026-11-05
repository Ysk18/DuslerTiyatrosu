use sqlx::PgPool;

/// Use cases of the profile area. Other crates reach profile data only through this type.
#[derive(Clone)]
pub struct ProfileService {
    #[expect(dead_code, reason = "read by the first use case (WBS-7.1)")]
    db: PgPool,
}

impl ProfileService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}
