use crate::features::config::barouk_config::BaroukConfig;
use crate::features::session::barouk_session::BaroukSession;
use crate::features::session::barouk_login::BaroukLogin;

use tiny_http::Server;

use std::fs;

pub struct SessionManager {
    config: BaroukConfig,
    barouk_login: BaroukLogin,
}

impl SessionManager {
    pub fn from_config(config: &BaroukConfig) -> Self {
        Self { 
            config: config.clone(),
            barouk_login: BaroukLogin::from_config(config),
        }
    }
}

impl SessionManager {
    pub fn load(&self) -> Result<BaroukSession, Box<dyn std::error::Error>> {
        let config = self.config.clone();
        let session_cache_path = config.server.session_cache;
        BaroukSession::from_path(&session_cache_path)
    }

    pub async fn login(&self) -> Result<BaroukSession, Box<dyn std::error::Error>> {
        let server_url = self.barouk_login.server_url();
        let server = Server::http(server_url).map_err(|err| err.to_string())?;
        let login_url = self.barouk_login.login_url(&server)?;
        open::that(&login_url)?;
        let code = self.barouk_login.wait_for_code(&server)?;
        let access_token = self.barouk_login.exchange_code(&code).await?;
        let session = BaroukSession::from_token(&access_token);
        Ok(session)
    }

    pub fn logout(&self) -> Result<(), Box<dyn std::error::Error>> {
        let session_cache_path = self.config.server.session_cache.clone();
        let logout_url = self.barouk_login.logout_url();
        open::that(&logout_url)?;
        fs::remove_file(session_cache_path)?;
        Ok(())
    }

    pub fn is_authenticated(&self) -> bool {
        self.load().is_ok_and(|session| session.has_unexpired_token())
    }

    pub async fn get_token(&self) -> Result<Option<String>, Box<dyn std::error::Error>> {
        if let Ok(session) = self.load() && session.has_unexpired_token() {
            Ok(session.token)
        } else {
            let session = self.login().await?;
            self.save(&session)?;

            Ok(session.token)
        }
    }

    pub fn save(&self, session: &BaroukSession) -> Result<BaroukSession, Box<dyn std::error::Error>> {
        let config = self.config.clone();
        let session_cache_path = config.server.session_cache;
        
        if !session_cache_path.exists() && let Some(parent) = session_cache_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let content = toml::to_string_pretty(&session)?;        
        fs::write(session_cache_path, content)?;
        Ok(session.clone())
    }
}
