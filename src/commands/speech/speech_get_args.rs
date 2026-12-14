use clap::Args;

use crate::features::resolver::Resolver;
use crate::features::speech::speech_manager::SpeechManager;
use crate::features::config::barouk_config::BaroukConfigManager;

use std::error::Error;

#[derive(Args)]
pub struct SpeechGetArgs {
    
}

impl Resolver for SpeechGetArgs {
    async fn resolve(&self, config_manager: &mut BaroukConfigManager) -> Result<(), Box<dyn Error>> {
        let config = config_manager.load().unwrap_or_default();
        let _speech_manager = SpeechManager::from_config(&config);
        Ok(())
    }
}
