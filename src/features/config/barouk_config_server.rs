use std::{fmt::Display, path::{PathBuf}};

use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Clone)]
pub struct BaroukConfigServer {
    pub address: String,
    pub login_port: u32,
    pub session_cache: PathBuf,
}

impl Default for BaroukConfigServer {
    fn default() -> Self {
        Self {
            address: String::from("https://barouk.henouille.fr"),
            login_port: 0,
            session_cache: dirs::state_dir()
                .unwrap_or(dirs::config_dir().expect("No state and config dir found"))
                .join("barouk")
                .join(".session.toml")
        }   
    } 
}

impl Display for BaroukConfigServer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "server.address = {}", self.address)?;
        writeln!(f, "server.login_port = {}", self.login_port)?;
        Ok(())
    }
} 
