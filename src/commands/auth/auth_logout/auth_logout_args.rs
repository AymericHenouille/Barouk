use clap::Args;

use crate::features::resolver::Resolver;
use crate::features::config::BaroukConfigManager;
use crate::features::session::SessionManager;

#[derive(Args)]
pub struct AuthLogoutArgs {

}

impl Resolver for AuthLogoutArgs {
    async fn resolve(self, config_manager: &mut BaroukConfigManager) -> Result<(), Box<dyn std::error::Error>> {
        let config = config_manager.load().unwrap_or_default();
        let session_manager = SessionManager::from(&config);
        if session_manager.is_authenticated() {
            session_manager.logout()?;
        }
        Ok(())
    }
}
