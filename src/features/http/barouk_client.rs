use std::error;
use std::time::Duration;

use reqwest::{Client, StatusCode};
use reqwest::header::{HeaderMap, HeaderValue};
use serde::de::DeserializeOwned;

use crate::features::config::BaroukConfig;
use crate::features::session::SessionManager;

const CLIENT_TIMEOUT: Duration = Duration::from_secs(15);

pub struct BaroukClient {
    session_manager: SessionManager,
}

impl BaroukClient {
    async fn create_client(&self) -> Result<Client, Box<dyn error::Error>> {
        let session = self.session_manager.load().await?;
        let token = session.into_token();
        let authorization = format!("Bearer {}", token);
        let mut authorization = HeaderValue::from_str(&authorization)?;
        authorization.set_sensitive(true);
        let mut headers = HeaderMap::new();
        headers.append("Authorization", authorization);
        let client = Client::builder()
            .timeout(CLIENT_TIMEOUT)
            .default_headers(headers)
            .build()?;
        Ok(client)
    }

    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<Option<T>, Box<dyn error::Error>> {
        let client = self.create_client().await?;
        let request = client.get(path);
        let response = request.send().await?;
        if response.status() != StatusCode::NOT_FOUND {
            let result = response.error_for_status()?
                .json::<T>().await
                .map(|result| Some(result))?;
            Ok(result)
        } else {
            Ok(None)
        } 
    }
}

impl From<&BaroukConfig> for BaroukClient {
    fn from(value: &BaroukConfig) -> Self {
        Self {
            session_manager: SessionManager::from(value),
        }
    }
}
