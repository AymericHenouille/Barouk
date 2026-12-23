use clap::Args;

use crate::features::{
    config::barouk_config::BaroukConfigManager, 
    resolver::Resolver,
};

#[derive(Args)]
pub struct SpeechRemindSubjectArgs {

}

impl Resolver for SpeechRemindSubjectArgs {
    async fn resolve(&self, _config_manager: &mut BaroukConfigManager) -> Result<(), Box<dyn std::error::Error>> {
        todo!()
    }
}
