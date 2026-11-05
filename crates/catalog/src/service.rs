use sqlx::PgPool;

/// Use cases of the catalog area. Other crates reach catalog data only through this type.
#[derive(Clone)]
pub struct CatalogService {
    #[expect(dead_code, reason = "read by the first use case (WBS-5.1)")]
    db: PgPool,
}

impl CatalogService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}
