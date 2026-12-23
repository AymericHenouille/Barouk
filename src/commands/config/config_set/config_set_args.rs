use std::path::PathBuf;

use clap::Args;

use crate::commands::config::config_key::ConfigKey;
use crate::features::config::BaroukConfigManager;
use crate::features::resolver::Resolver;

#[derive(Args)]
pub struct ConfigSetArgs {
    /// The key of the config attribute to read
    #[arg(value_enum)]
    pub key: ConfigKey,
    /// The value to set at the given key attribute
    pub value: String,
}


impl Resolver for ConfigSetArgs {
    async fn resolve(self, config_manager: &mut BaroukConfigManager) -> Result<(), Box<dyn std::error::Error>> {
        let mut config = config_manager.load().unwrap_or_default();
        match self.key {
            ConfigKey::ProfileFirstName => config.profile.first_name = self.value,
            ConfigKey::ProfileLastName => config.profile.last_name = self.value,
            ConfigKey::ServerAddress => config.server.address = self.value,
            ConfigKey::ServerCallbackPort => config.server.callback_port = self.value.trim().parse()?,
            ConfigKey::ServerSessionCache => config.server.session_cache = PathBuf::from(self.value),
        }
        config_manager.save(&config)
    }
}
