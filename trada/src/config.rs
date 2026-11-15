use serde::Deserialize;

use crate::error::{ProgramError, ProgramErrorKind};

#[derive(Debug, Deserialize)]
pub struct Config {
    pub db_connection_str: String,
}

impl Config {
    pub fn new_from_file(file_path: &str) -> Result<Self, ProgramError> {
        let content = std::fs::read_to_string(file_path)
            .map_err(|e| ProgramError::new(ProgramErrorKind::InitConfig, String::new(), e.to_string()))?;

        let result: Config = toml::from_str(&content)
            .map_err(|e| ProgramError::new(ProgramErrorKind::InitConfig, String::new(), e.to_string()))?;

        Ok(result)
    }
}
