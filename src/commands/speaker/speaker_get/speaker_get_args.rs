use std::error;

use crate::features::config::BaroukConfigManager;
use crate::features::resolver::Resolver;
use crate::features::speaker::{SpeakerManager, SpeakerQuery};

pub struct SpeakerGetArgs {
    pub search: Option<String>,
    pub congregation: Option<String>,
}

impl Resolver for SpeakerGetArgs {
    async fn resolve(self, config_manager: &mut BaroukConfigManager) -> Result<(), Box<dyn error::Error>> {
        let config = config_manager.load().unwrap_or_default();
        let speaker_manager = SpeakerManager::from(&config);
        let query = SpeakerQuery::from(self);
        let speakers = speaker_manager.get_speakers(query).await?;
        Ok(())
    }
}
