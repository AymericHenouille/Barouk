use clap::Subcommand;

use crate::commands::speaker::speaker_get::speaker_get_args::SpeakerGetArgs;

#[derive(Subcommand)]
pub enum SpeakerCommand {
    Get(SpeakerGetArgs),
}
