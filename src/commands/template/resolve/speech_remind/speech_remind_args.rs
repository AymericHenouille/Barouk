use clap::Args;

use crate::{commands::template::resolve::speech_remind::resolver::{resolve_id_widget::ResolveIdWidget, resolve_title_widget::ResolveTitleWidget}, features::{
    app::resolve_app::ResolveApp, config::barouk_config::{BaroukConfig, BaroukConfigManager}, resolver::Resolver, speech::speech_manager::SpeechManager,
}};

#[derive(Args)]
pub struct SpeechRemindArgs {
    pub speech_id: Option<String>,
    pub speech_title: Option<String>,
}

impl SpeechRemindArgs {
    async fn resolve_speech_id(&self) -> Result<String, Box<dyn std::error::Error>> {
        let widget = ResolveIdWidget::new();
        let mut resolve_app = ResolveApp::new(widget);
        resolve_app.resolve(self.speech_id.clone())
    }

    async fn resolve_speech_title(&self, speech_id: &str, config: &BaroukConfig) -> Result<String, Box<dyn std::error::Error>> {
        let speech_manager = SpeechManager::from_config(config);
        let speech = speech_manager.get_speech_by_id(speech_id).await?;
        let widget = ResolveTitleWidget::new(speech);
        let mut resolve_app = ResolveApp::new(widget);
        resolve_app.resolve(self.speech_title.clone())
    }
}

impl Resolver for SpeechRemindArgs {
    async fn resolve(&self, config_manager: &mut BaroukConfigManager) -> Result<(), Box<dyn std::error::Error>> {
        let config = config_manager.load().unwrap_or_default();
        let speech_id = self.resolve_speech_id().await?;
        let speech_title = self.resolve_speech_title(&speech_id, &config).await?;
        println!("speech_id: {}", speech_id);
        println!("speech_title: {}", speech_title);
        println!("{config}");
        Ok(())
    }
}
