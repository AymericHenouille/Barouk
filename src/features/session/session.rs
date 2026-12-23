use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Serialize, Deserialize};

#[derive(Deserialize)]
struct JwtClaims {
    exp: u64,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Session {
    token: String,
}

impl Session {
    pub fn new(token: String) -> Self {
        Self { token }
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    pub fn into_token(self) -> String {
        self.token
    }

    pub fn is_expired(&self) -> bool {
        let Some(expiration) = self.expiration() else {
            return true;
        };

        let Ok(now) = SystemTime::now().duration_since(UNIX_EPOCH) else {
            return true;
        };

        expiration <= now.as_secs()
    }

    fn expiration(&self) -> Option<u64> {
        let payload = self.token().split('.').nth(1)?;
        let decoded = URL_SAFE_NO_PAD.decode(payload).ok()?;
        let claims: JwtClaims = serde_json::from_slice(&decoded).ok()?;

        Some(claims.exp)
    }
}
