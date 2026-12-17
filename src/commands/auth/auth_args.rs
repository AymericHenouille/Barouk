use clap::Args;

use crate::commands::auth::auth_commands::AuthCommand;
use crate::features::resolver::Resolver;
use crate::features::config::barouk_config::BaroukConfigManager;

#[derive(Args)]
pub struct AuthArgs {
    #[command(subcommand)]
    pub command: AuthCommand,
}

impl Resolver for AuthArgs {
    async fn resolve(&self, config_manager: &mut BaroukConfigManager) -> Result<(), Box<dyn std::error::Error>> {
        match &self.command {
            AuthCommand::Login(args) => args.resolve(config_manager).await,
            AuthCommand::Logout(args) => args.resolve(config_manager).await,
            AuthCommand::Status(args) => args.resolve(config_manager).await,
        }
    }
}
