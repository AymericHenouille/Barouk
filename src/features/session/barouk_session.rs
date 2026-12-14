use std::time::UNIX_EPOCH;
use std::{fs, time::SystemTime};
use std::path::PathBuf;

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Serialize, Deserialize};

#[derive(Deserialize)]
struct JwtClaims {
    exp: u64,
}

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

    pub fn from_token(token: &str) -> Self {
        Self {
            token: Some(token.to_owned()),
        }
    }
}

impl BaroukSession {
    pub fn has_unexpired_token(&self) -> bool {
        let Some(token) = &self.token else {
            return false;
        };

        let Some(payload) = token.split('.').nth(1) else {
            return false;
        };

        let Ok(decoded) = URL_SAFE_NO_PAD.decode(payload) else {
            return false;
        };

        let Ok(claims) = serde_json::from_slice::<JwtClaims>(&decoded) else {
            return false;
        };

        let Ok(now) = SystemTime::now().duration_since(UNIX_EPOCH) else {
            return false;
        };

        claims.exp > now.as_secs()
    }
}
