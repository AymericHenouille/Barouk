use clap::{Args, Subcommand};

use crate::{
    commands::template::resolve::speech_remind::{
        speech_remind_args::SpeechRemindArgs,
        speech_remind_subject_args::SpeechRemindSubjectArgs,
    },
    features::{
        config::barouk_config::BaroukConfigManager,
        resolver::Resolver,
    },
};

#[derive(Subcommand)]
pub enum TemplateResolveCommand {
    SpeechRemind(SpeechRemindArgs),
    SpeechRemindSubject(SpeechRemindSubjectArgs),
}

#[derive(Args)]
pub struct TemplateResolveArgs {
    #[command(subcommand)]
    pub command: TemplateResolveCommand, 
}

impl Resolver for TemplateResolveArgs {
    async fn resolve(&self, config_manager: &mut BaroukConfigManager) -> Result<(), Box<dyn std::error::Error>> {
        match &self.command {
            TemplateResolveCommand::SpeechRemind(args) => args.resolve(config_manager).await,
            TemplateResolveCommand::SpeechRemindSubject(args) => args.resolve(config_manager).await,
        }
    }
}
