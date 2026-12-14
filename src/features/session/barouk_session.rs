use std::fs;
use std::path::PathBuf;

use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct BaroukSession {
    pub token: Option<String>,
}

impl BaroukSession {
    pub fn from_path(path: &PathBuf) -> Result<Self, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        let session = toml::from_str::<Self>(&content)?;
        Ok(session)
    }
}
