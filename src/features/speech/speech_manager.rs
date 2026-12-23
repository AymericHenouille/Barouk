use crate::features::{config::barouk_config::BaroukConfig, session::{server_manager::ServerManager, url_builder::UrlBuilder}, speech::speech::Speech};

pub struct SpeechManager {
    server_manager: ServerManager,
}

impl SpeechManager {
    pub fn from_config(config: &BaroukConfig) -> Self {
        let server_manager = ServerManager::from_config(config);
        Self { server_manager }
    }
}

impl SpeechManager {
    pub async fn get_speeches(&self, search: Option<String>) -> Result<Vec<Speech>, Box<dyn std::error::Error>> {
        let path = UrlBuilder::new()
            .address("/speeches")
            .append("search", search)
            .build();
        self.server_manager.get_json(&path).await
            .map(|speech| speech.unwrap_or_default())
    } 

    pub async fn get_speech_by_id(&self, id: &str) -> Result<Option<Speech>, Box<dyn std::error::Error>> {
        let path = format!("/speeches/{id}");
        self.server_manager.get_json(&path).await
    }
}
