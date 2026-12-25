use std::error;

use crate::features::speaker::{Speaker, SpeakerQuery};
use crate::features::{config::BaroukConfig, http::BaroukClient};

pub struct SpeakerManager {
    barouk_client: BaroukClient,
}

impl SpeakerManager {
    pub async fn get_speakers(&self, query: SpeakerQuery) -> Result<Vec<Speaker>, Box<dyn error::Error>> {
        let path = query.into_path();
        let speakers = self.barouk_client.get(&path).await?;
        Ok(speakers.unwrap_or_default())
    }

    pub async fn get_speaker_by_id(&self, id: &str) -> Result<Option<Speaker>, Box<dyn error::Error>> {
        let path = format!("/speakers/{}", id);
        let speaker = self.barouk_client.get(&path).await?;
        Ok(speaker)
    }
}

impl From<&BaroukConfig> for SpeakerManager {
    fn from(value: &BaroukConfig) -> Self {
        let barouk_client = BaroukClient::from(value);
        Self { barouk_client }
    }
}
