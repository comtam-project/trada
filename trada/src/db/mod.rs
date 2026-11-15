use sqlx::SqlitePool;

use crate::error::{ProgramError, ProgramErrorKind};

const INITIAL_SQL: &str = include_str!("../../sql/sqlite/migrations/initial.sql");

pub async fn init_database(db_pool: &SqlitePool) -> Result<(), ProgramError> {
    sqlx::query(INITIAL_SQL)
    .execute(db_pool)
    .await
    .map_err(|e| {
        ProgramError::new(
            ProgramErrorKind::InitDatabase,
            "Error in execute init table".to_string(),
            e.to_string(),
        )
    })?;

    Ok(())
}
