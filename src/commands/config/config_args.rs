use clap::{Args,Subcommand};

use crate::commands::config::config_get::config_get_args::ConfigGetArgs;
use crate::commands::config::config_list::config_list_args::ConfigListArgs;
use crate::commands::config::config_set::config_set_args::ConfigSetArgs;

use crate::features::config::BaroukConfigManager;
use crate::features::resolver::Resolver;

#[derive(Subcommand)]
pub enum ConfigCommand {
    /// Read a value registered in the config file.
    Get(ConfigGetArgs),
    /// Register a new value in the config file.
    Set(ConfigSetArgs),
    /// List all values of the config file.
    List(ConfigListArgs),
}

#[derive(Args)]
pub struct ConfigArgs {
    /// config section
    #[command(subcommand)]
    pub command: ConfigCommand,
}

impl Resolver for ConfigArgs {
    async fn resolve(self, config: &mut BaroukConfigManager) -> Result<(), Box<dyn std::error::Error>> {
        match self.command {
            ConfigCommand::Get(args)  => args.resolve(config).await,
            ConfigCommand::Set(args)  => args.resolve(config).await,
            ConfigCommand::List(args) => args.resolve(config).await,
        }
    }
}
