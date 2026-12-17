use clap::Args;

use crate::commands::speaker::speaker_command::SpeakerCommand;
use crate::features::config::barouk_config::BaroukConfigManager;
use crate::features::resolver::Resolver;

#[derive(Args)]
pub struct SpeakerArgs {
    #[command(subcommand)]
    pub command: SpeakerCommand,
}

impl Resolver for SpeakerArgs {
    async fn resolve(&self, config_manager: &mut BaroukConfigManager) -> Result<(), Box<dyn std::error::Error>> {
        match &self.command {
            SpeakerCommand::Get(args) => args.resolve(config_manager).await,
        }
    }
}
