use clap::{Args, Subcommand};

use crate::commands::auth::auth_login::auth_login_args::AuthLoginArgs;
use crate::commands::auth::auth_logout::auth_logout_args::AuthLogoutArgs;
use crate::commands::auth::auth_status::auth_status_args::AuthStatusArgs;

use crate::features::config::BaroukConfigManager;
use crate::features::resolver::Resolver;

#[derive(Subcommand)]
pub enum AuthCommand {
    /// Login to the barouk server.
    Login(AuthLoginArgs),
    /// Logout to the barouk server.
    Logout(AuthLogoutArgs),
    /// Check the authentication status.
    Status(AuthStatusArgs),
}

#[derive(Args)]
pub struct AuthArgs {
    #[command(subcommand)]
    pub command: AuthCommand,
}

impl Resolver for AuthArgs {
    async fn resolve(self, config_manager: &mut BaroukConfigManager) -> Result<(), Box<dyn std::error::Error>> {
        match self.command {
            AuthCommand::Login(args) => args.resolve(config_manager).await,
            AuthCommand::Logout(args) => args.resolve(config_manager).await,
            AuthCommand::Status(args) => args.resolve(config_manager).await,
        }
    }
}
