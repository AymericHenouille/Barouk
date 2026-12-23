use std::path::PathBuf;
use clap::{Parser, Subcommand};

use crate::commands::auth::auth_args::AuthArgs;
use crate::commands::config::config_args::ConfigArgs;
use crate::commands::map::map_args::MapArgs;
use crate::commands::speaker::speaker_args::SpeakerArgs;
use crate::commands::speech::speech_args::SpeechArgs;
use crate::commands::template::template_args::TemplateArgs;

use crate::features::config::barouk_config::BaroukConfigManager;
use crate::features::resolver::Resolver;

#[derive(Subcommand)]
pub enum BaroukCommand {
    Config(ConfigArgs),
    Speaker(SpeakerArgs),
    Speech(SpeechArgs),
    Map(MapArgs),
    Auth(AuthArgs),
    Template(TemplateArgs),
}

#[derive(Parser)]
#[command(version)]
#[command(author = "Aymeric Hénouille")]
pub struct BaroukCli {
    /// Path to the barouk configuration file
    #[arg(long, global = true)]
    pub config_file: Option<PathBuf>,
    /// Action to execute.
    #[command(subcommand)]
    pub command: BaroukCommand,
}

impl Resolver for BaroukCli {
    async fn resolve(&self, config_manager: &mut BaroukConfigManager) -> Result<(), Box<dyn std::error::Error>> {
        match &self.command {
            BaroukCommand::Config(args) => args.resolve(config_manager).await, 
            BaroukCommand::Speaker(args) => args.resolve(config_manager).await,
            BaroukCommand::Speech(args) => args.resolve(config_manager).await,
            BaroukCommand::Map(args) => args.resolve(config_manager).await,
            BaroukCommand::Auth(args) => args.resolve(config_manager).await,
            BaroukCommand::Template(args) => args.resolve(config_manager).await,
        }
    }
}
