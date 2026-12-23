use clap::Args;

use crate::features::app::basic_app::BasicApp;
use crate::features::app::widget::speech_widget::SpeechWidget;
use crate::features::resolver::Resolver;
use crate::features::speech::speech::Speech;
use crate::features::speech::speech_manager::SpeechManager;
use crate::features::config::barouk_config::{BaroukConfig, BaroukConfigManager};

use std::error::Error;

#[derive(Args)]
pub struct SpeechGetArgs {
    pub id: Option<String>, 
    #[arg(long)]
    pub search: Option<String>,
}

impl SpeechGetArgs {
    async fn get_speeches(&self, config: &BaroukConfig) -> Result<Vec<Speech>, Box<dyn Error>> {
        let speech_manager = SpeechManager::from_config(config);
        let speeches = if let Some(id) = &self.id {
            speech_manager.get_speech_by_id(id).await?
                .into_iter()
                .collect()
        } else {
            speech_manager.get_speeches(self.search.clone()).await?
        };
        Ok(speeches)
    }
}

impl Resolver for SpeechGetArgs {
    async fn resolve(&self, config_manager: &mut BaroukConfigManager) -> Result<(), Box<dyn Error>> {
        let config = config_manager.load().unwrap_or_default();
        let speeches = self.get_speeches(&config).await?;
        let speech_widget = SpeechWidget::from_speeches(speeches);
        BasicApp::from_widget(speech_widget).run_app()?;
        Ok(())
    }
}
