use clap::{Args, Subcommand};

use crate::features::{
    config::barouk_config::BaroukConfigManager,
    resolver::Resolver,
};

use crate::commands::template::resolve::template_resolve_args::TemplateResolveArgs;

#[derive(Subcommand)]
pub enum TemplateCommand {
    Resolve(TemplateResolveArgs),
}

#[derive(Args)]
pub struct TemplateArgs {
    #[command(subcommand)]
    pub command: TemplateCommand,
}

impl Resolver for TemplateArgs {
    async fn resolve(&self, config_manager: &mut BaroukConfigManager) -> Result<(), Box<dyn std::error::Error>> {
        match &self.command {
            TemplateCommand::Resolve(args) => args.resolve(config_manager).await,
        }
    }
}
