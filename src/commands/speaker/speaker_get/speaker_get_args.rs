use clap::Args;

use crate::features::app::show_widget_app::ShowWidgetApp;
use crate::features::app::widget::speakers_widget::SpeakersWidget;
use crate::features::config::barouk_config::{BaroukConfig, BaroukConfigManager};
use crate::features::resolver::Resolver;
use crate::features::speaker::speaker::Speaker;
use crate::features::speaker::speaker_manager::SpeakerManager;

#[derive(Args)]
pub struct SpeakerGetArgs {
    pub id: Option<String>, 
    #[arg(long)]
    pub search: Option<String>,
    #[arg(long)]
    pub congregation: Option<String>,
}

impl SpeakerGetArgs {
    async fn get_speakers(&self, config: &BaroukConfig) -> Result<Vec<Speaker>, Box<dyn std::error::Error>> {
        let speaker_manager = SpeakerManager::from_config(config);
        let speakers = if let Some(id) = &self.id {
            speaker_manager.get_speaker_by_id(id).await?
                .into_iter()
                .collect()
        } else {
            let search = self.search.clone();
            let congregation = self.congregation.clone();
            speaker_manager.get_speakers(search, congregation).await?
        };
        Ok(speakers)
    }
}

impl Resolver for SpeakerGetArgs {
    async fn resolve(&self, config_manager: &mut BaroukConfigManager) -> Result<(), Box<dyn std::error::Error>> {
        let config = config_manager.load().unwrap_or_default();
        let speakers = self.get_speakers(&config).await?;
        let widget = SpeakersWidget::from_speakers(speakers);
        ShowWidgetApp::from_widget(widget).run_app()?; 
        Ok(())
    }
}
