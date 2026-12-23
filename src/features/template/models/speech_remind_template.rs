use serde::{Deserialize, Serialize};

use crate::features::{
    config::barouk_config::BaroukConfig,
    speaker::speaker::Speaker,
    speech::speech::Speech
};

#[derive(Serialize, Deserialize, Clone)]
pub struct _SpeechRemindTemplate {
    pub speech: Speech,
    pub speaker: Speaker,
    pub config: BaroukConfig,
}
