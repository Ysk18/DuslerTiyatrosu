use sqlx::PgPool;

/// Use cases of the recommender area. Other crates reach recommender data only through this type.
#[derive(Clone)]
pub struct RecommenderService {
    #[expect(dead_code, reason = "read by the first use case (WBS-9.1)")]
    db: PgPool,
}

impl RecommenderService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}
