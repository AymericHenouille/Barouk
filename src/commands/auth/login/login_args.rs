use clap::Args;
use crate::features::resolver::Resolver;
use crate::features::config::barouk_config::BaroukConfigManager;
use crate::features::session::session_manager::SessionManager;

#[derive(Args)]
pub struct LoginArgs {

}

impl Resolver for LoginArgs {
    async fn resolve(&self, config_manager: &mut BaroukConfigManager) -> Result<(), Box<dyn std::error::Error>> {
        let config = config_manager.load().unwrap_or_default();
        let session_manager = SessionManager::from_config(&config);
        let session = session_manager.login().await?;
        session_manager.save(&session)?;
        Ok(())
    }
}
