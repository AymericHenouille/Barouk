use clap::Args;

use crate::commands::auth::auth_login::auth_login_screen::AuthLoginScreen;
use crate::features::resolver::Resolver;
use crate::features::config::{BaroukConfig, BaroukConfigManager};
use crate::features::session::SessionManager;
use crate::ui::AppRunner;

#[derive(Args)]
pub struct AuthLoginArgs {

}

impl AuthLoginArgs {
}

impl Resolver for AuthLoginArgs {
    async fn resolve(self, config_manager: &mut BaroukConfigManager) -> Result<(), Box<dyn std::error::Error>> {
        let screen = AuthLoginScreen::from(self);
        let mut runner = AppRunner::new(screen);
        runner.start()?;

        let config = config_manager.load().unwrap_or_default();
        let session_manager = SessionManager::from(&config);
        let session = session_manager.login().await?;
        session_manager.save(session)?;
        Ok(())
    }
}
