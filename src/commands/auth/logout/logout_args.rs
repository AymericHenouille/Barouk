use clap::Args;

use crate::features::resolver::Resolver;
use crate::features::config::barouk_config::BaroukConfigManager;
use crate::features::session::session_manager::SessionManager;

#[derive(Args)]
pub struct LogoutArgs {

}

impl Resolver for LogoutArgs {
    async fn resolve(&self, config_manager: &mut BaroukConfigManager) -> Result<(), Box<dyn std::error::Error>> {
        let config = config_manager.load().unwrap_or_default();
        let session_manager = SessionManager::from_config(&config);
        if session_manager.is_authenticated() {
            session_manager.logout()?;
        }
        Ok(())
    }
}
