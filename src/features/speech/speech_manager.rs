use crate::features::config::barouk_config::BaroukConfig;

pub struct SpeechManager {
    _config: BaroukConfig,
}

impl SpeechManager {
    pub fn from_config(config: &BaroukConfig) -> Self {
        let config = config.clone();
        Self { _config: config }
    }
}
