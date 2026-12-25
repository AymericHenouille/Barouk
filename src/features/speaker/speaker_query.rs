use crate::{commands::speaker::speaker_get::speaker_get_args::SpeakerGetArgs, features::http::QueryBuilder};

pub struct SpeakerQuery {
    search: Option<String>,
    congregation: Option<String>,
}

impl SpeakerQuery {
    pub fn new(search: Option<String>, congregation: Option<String>) -> Self {
        Self { search, congregation }
    }

    pub fn into_path(self) -> String {
        QueryBuilder::new()
            .path("/speakers")
            .append("search", self.search)
            .append("congregation", self.congregation)
            .build()
    }
}

impl From<SpeakerGetArgs> for SpeakerQuery {
    fn from(value: SpeakerGetArgs) -> Self {
        Self::new(value.search, value.congregation)
    }
}
