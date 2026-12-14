use clap::{Args, Subcommand};

use crate::commands::speech::speech_get_args::SpeechGetArgs;
use crate::features::resolver::Resolver;
use crate::features::config::barouk_config::BaroukConfigManager;

use std::error::Error;

#[derive(Args)]
pub struct SpeechArgs {
    #[command(subcommand)]
    pub command: SpeechCommand,
}

#[derive(Subcommand)]
pub enum SpeechCommand {
    Get(SpeechGetArgs),
}

impl Resolver for SpeechArgs {
    async fn resolve(&self, config_manager: &mut BaroukConfigManager) -> Result<(), Box<dyn Error>> {
        match &self.command {
            SpeechCommand::Get(args) => args.resolve(config_manager).await
        }
    }
}
