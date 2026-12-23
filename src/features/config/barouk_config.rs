use std::fmt;

use serde::{Deserialize, Serialize};

use crate::features::config::sections::barouk_config_server::BaroukConfigServer;
use crate::features::config::sections::barouk_config_profile::BaroukConfigProfile;

#[derive(Deserialize, Serialize, Clone, Default)]
pub struct BaroukConfig {
    pub profile: BaroukConfigProfile,
    pub server: BaroukConfigServer,
}

impl fmt::Display for BaroukConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}", self.profile)?;
        write!(f, "{}", self.server)?;
        Ok(())
    }
}

