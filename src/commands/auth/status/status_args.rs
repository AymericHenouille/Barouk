use clap::Args;

use crate::features::{config::barouk_config::BaroukConfigManager, resolver::Resolver, session::session_manager::SessionManager};

#[derive(Args)]
pub struct StatusArgs {

}

impl Resolver for StatusArgs {
    async fn resolve(&self, config_manager: &mut BaroukConfigManager) -> Result<(), Box<dyn std::error::Error>> {
        let config = config_manager.load().unwrap_or_default();
        let session_manager = SessionManager::from_config(&config);
        let is_auth = session_manager.is_authenticated();
        println!("auth status: {}", is_auth);
        Ok(())
    }
}
