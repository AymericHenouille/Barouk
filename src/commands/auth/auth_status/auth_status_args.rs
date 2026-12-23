use clap::Args;

use crate::features::config::BaroukConfigManager;
use crate::features::resolver::Resolver;
use crate::features::session::SessionManager;

#[derive(Args)]
pub struct AuthStatusArgs {

}

impl Resolver for AuthStatusArgs {
    async fn resolve(self, config_manager: &mut BaroukConfigManager) -> Result<(), Box<dyn std::error::Error>> {
        let config = config_manager.load().unwrap_or_default();
        let session_manager = SessionManager::from(&config);
        let is_auth = session_manager.is_authenticated();
        println!("auth status: {}", is_auth);
        Ok(())
    }
}
