use std::error;
use std::fs;
use std::path::PathBuf;

use crate::features::config::BaroukConfig;
use crate::features::session::Session;
use crate::features::session::auth_client::AuthClient;

pub struct SessionManager {
    cache_path: PathBuf,
    auth_client: AuthClient,
}

impl SessionManager {
    pub async fn login(&self) -> Result<Session, Box<dyn error::Error>> {
        let token = self.auth_client.login().await
            .map_err(|err| -> Box<dyn error::Error> { err })?;
        let session = Session::new(token);
        Ok(session)
    }

    pub fn logout(&self) -> Result<(), Box<dyn error::Error>> {
        self.auth_client.logout()
    }

    pub fn read(&self) -> Result<Session, Box<dyn error::Error>> {
        let path = self.cache_path.clone();
        let content = fs::read_to_string(path)?;
        let session = toml::from_str(&content)?;
        Ok(session)
    }

    pub fn save(&self, session: Session) -> Result<Session, Box<dyn error::Error>> {
        if !self.cache_path.exists() && let Some(parent) = self.cache_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let content = toml::to_string_pretty(&session)?;
        fs::write(self.cache_path.clone(), content)?;
        Ok(session)
    }

    pub async fn load(&self) -> Result<Session, Box<dyn error::Error>> {
        let result = self.read();
        if result.is_ok() {
            return result;
        }

        self.login().await
            .and_then(|session| self.save(session))
    }

    pub fn is_authenticated(&self) -> bool {
        self.read().map(|session| !session.is_expired())
            .unwrap_or(false)
    }
}

impl From<&BaroukConfig> for SessionManager {
    fn from(value: &BaroukConfig) -> Self {
        Self {
            cache_path: value.server.session_cache.clone(),
            auth_client: AuthClient::from(value),
        }
    }
}
