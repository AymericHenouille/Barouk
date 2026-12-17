use std::time::Duration;

use reqwest::{Client, RequestBuilder, StatusCode};
use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderValue};
use serde::de::DeserializeOwned;

use crate::features::config::barouk_config::BaroukConfig;
use crate::features::session::session_manager::SessionManager;

pub struct ServerManager {
    config: BaroukConfig,
    session_manager: SessionManager,
}

impl ServerManager {
    pub fn from_config(config: &BaroukConfig) -> Self {
        let session_manager = SessionManager::from_config(config);
        let config = config.clone();
        Self {
            config,
            session_manager,
        }
    }
}

impl ServerManager {
    pub async fn create_client(&self) -> Result<Client, Box<dyn std::error::Error>> {
        let token = self.session_manager.get_token().await?.ok_or("No valid token found")?;

        let authorization = format!("Bearer {}", token);
        let mut authorization_value = HeaderValue::from_str(&authorization)?;
        authorization_value.set_sensitive(true);

        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, authorization_value);

        let client = Client::builder()
            .timeout(Duration::from_secs(15))
            .default_headers(headers)
            .build()?;
        Ok(client)
    }

    fn create_path(&self, path: &str) -> String {
        let base = self.config.server.address.trim_end_matches('/');
        format!("{}{}", base, path)
    }

    pub async fn get(&self, path: &str) -> Result<RequestBuilder, Box<dyn std::error::Error>> {
        let full_path = self.create_path(path);
        let client = self.create_client().await?;
        let builder = client.get(full_path);
        Ok(builder)
    }

    pub async fn get_json<T: DeserializeOwned>(&self, path: &str) -> Result<Option<T>, Box<dyn std::error::Error>> {
        let response = self.get(path).await?
            .send().await?;
        if response.status() != StatusCode::NOT_FOUND {
            let value = response.error_for_status()?
                .json::<T>().await?;
            Ok(Some(value))
        } else {
            Ok(None)
        }
    }
}

