use std::str::FromStr;

use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};

use crate::{
    config::Config,
    error::{ProgramError, ProgramErrorKind},
};

#[derive(Debug, Clone)]
pub struct AppState {
    pub db_pool: SqlitePool,
}

impl AppState {
    pub fn init(pool: SqlitePool) -> Self {
        Self { db_pool: pool }
    }

    pub async fn init_from_config(config: Config) -> Result<Self, ProgramError> {
        let database_str = config.db_connection_str;
        let db_pool = Self::create_db_pool(&database_str).await?;

        Ok(Self { db_pool })
    }

    async fn create_db_pool(database_str: &str) -> Result<SqlitePool, ProgramError> {
        let options = SqliteConnectOptions::from_str(database_str)
            .map_err(|e| ProgramError::new(ProgramErrorKind::InitDatabase, "Error in init options sqlite".to_string(), e.to_string()))?
            .create_if_missing(true);

        let db_pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await
            .map_err(|e| ProgramError::new(ProgramErrorKind::InitDatabase, "Error in create database pool".to_string(), e.to_string()))?;

       Ok(db_pool)
    }
}
