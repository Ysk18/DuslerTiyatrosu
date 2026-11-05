use sqlx::PgPool;

/// Use cases of the identity area. Other crates reach identity data only through this type.
#[derive(Clone)]
pub struct IdentityService {
    #[expect(dead_code, reason = "read by the first use case (WBS-1.1)")]
    db: PgPool,
}

impl IdentityService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}
