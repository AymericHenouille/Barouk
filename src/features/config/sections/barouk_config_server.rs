use std::fmt;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Clone)]
pub struct BaroukConfigServer {
    pub address: String,
    pub callback_port: u16,
    pub session_cache: PathBuf,
}

impl Default for BaroukConfigServer {
    fn default() -> Self {
        let session_file_name = ".session.toml";
        Self {
            address: String::from("https://barouk.henouille.fr"),
            callback_port: 0,
            session_cache: dirs::state_dir()
                .or_else(dirs::config_dir)
                .map(|buf| buf.join("barouk"))
                .map(|buf| buf.join(session_file_name))
                .unwrap_or_else(|| PathBuf::from(session_file_name))
        }   
    } 
}

impl fmt::Display for BaroukConfigServer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "server.address = {}", self.address)?;
        writeln!(f, "server.login_port = {}", self.callback_port)?;
        Ok(())
    }
} 
