use crate::features::config::barouk_config::BaroukConfig;
use crate::features::session::server_manager::ServerManager;
use crate::features::session::url_builder::UrlBuilder;
use crate::features::speaker::speaker::Speaker;

pub struct SpeakerManager {
    server_manager: ServerManager,
}

impl SpeakerManager {
    pub fn from_config(config: &BaroukConfig) -> Self {
        let server_manager = ServerManager::from_config(config);
        Self {
            server_manager,
        }
    }
}

impl SpeakerManager {
    pub async fn get_speakers(&self, search: Option<String>, congregation: Option<String>) -> Result<Vec<Speaker>, Box<dyn std::error::Error>> {
        let path = UrlBuilder::new()
            .address("/speakers")
            .append("search", search)
            .append("congregation", congregation)
            .build();
        self.server_manager.get_json(&path).await
            .map(|speakers| speakers.unwrap_or_default())
    }

    pub async fn get_speaker_by_id(&self, id: &str) -> Result<Option<Speaker>, Box<dyn std::error::Error>> {
        let path = format!("/speakers/{}", id);
        self.server_manager.get_json(&path).await
    }
}
