use sqlx::PgPool;

/// Use cases of the chat area. Other crates reach chat data only through this type.
#[derive(Clone)]
pub struct ChatService {
    #[expect(dead_code, reason = "read by the first use case (WBS-11.1)")]
    db: PgPool,
}

impl ChatService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}
