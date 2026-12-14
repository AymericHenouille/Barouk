use clap::Args;

use crate::{
    commands::config::config_format_key::ConfigFormatKey, features::{
        config::barouk_config::{BaroukConfig, BaroukConfigManager}, resolver::Resolver,
    }
};

#[derive(Args)]
pub struct ConfigListArgs {
    /// Format used to display the config. Default is flat.
    #[arg(long, default_value = "flat")]
    format: ConfigFormatKey,
}

impl Resolver for ConfigListArgs {
    async fn resolve(&self, config_manager: &mut BaroukConfigManager) -> Result<(), Box<dyn std::error::Error>> {
        let config = config_manager.load().unwrap_or_default();
        match self.format {
            ConfigFormatKey::Flat => display_flat_config(config),
            ConfigFormatKey::Toml => display_toml_config(config),
            ConfigFormatKey::Json => display_json_config(config),
        }
    }
}

fn display_flat_config(config: BaroukConfig) -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", config);
    Ok(())
}


fn display_toml_config(config: BaroukConfig) -> Result<(), Box<dyn std::error::Error>> {
    if let Ok(result) = toml::to_string(&config) {
        println!("{}", result);
        Ok(())
    } else {
        display_flat_config(config)
    }
}

fn display_json_config(config: BaroukConfig) -> Result<(), Box<dyn std::error::Error>> {
    if let Ok(result) = serde_json::to_string(&config) {
        println!("{}", result);
        Ok(())
    } else {
        display_flat_config(config)
    }
}

