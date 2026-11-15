use sqlx::sqlite::SqlitePool;

pub struct AppState {
    pub database_pool: SqlitePool
}

impl AppState {
    pub fn new(pool: SqlitePool) -> Self {
        Self { database_pool: pool }
    }
}
