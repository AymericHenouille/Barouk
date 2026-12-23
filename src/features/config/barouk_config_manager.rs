use std::path::PathBuf;
use std::error;
use std::fs;

use crate::barouk_cli::BaroukCli;
use crate::features::config::barouk_config::BaroukConfig;

pub struct BaroukConfigManager {
    path: PathBuf,
    config: Option<BaroukConfig>,
}

impl BaroukConfigManager {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { 
            path: path.into(),
            config: None,
        }
    }

    fn read(&mut self) -> Result<&BaroukConfig, Box<dyn error::Error>> {
        let content = fs::read_to_string(&self.path)?;
        let config = toml::from_str(&content)?;
        Ok(self.config.insert(config))
    } 

    pub fn load(&mut self) -> Result<BaroukConfig, Box<dyn error::Error>> {
        if let Some(config) = &self.config {
            Ok(config.clone())
        } else {
            self.read().cloned()
        }
    }

    pub fn save(&mut self, config: &BaroukConfig) -> Result<(), Box<dyn error::Error>> {
        let path = self.path.as_path();

        if !path.exists() && let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        } 

        let config = config.clone();
        let content = toml::to_string_pretty(&config)?;
        fs::write(path, content)?;
        self.config = Some(config);
        Ok(())
    }
}

impl From<&BaroukCli> for BaroukConfigManager {
    fn from(value: &BaroukCli) -> Self {
        let default_config_file_name = "config.toml";
        let config_file = value.config_file.clone();
        let path = config_file.or_else(|| dirs::config_dir()
            .map(|buf| buf.join("barouk"))
            .map(|buf| buf.join(default_config_file_name))
        ).unwrap_or_else(|| PathBuf::from(default_config_file_name));
        Self::new(path) 
    }
}

