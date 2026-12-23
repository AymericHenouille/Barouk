mod barouk_cli;
mod features;
mod commands;
mod ui;

use clap::Parser;

use crate::barouk_cli::BaroukCli;
use crate::features::config::BaroukConfigManager;
use crate::features::resolver::Resolver;

#[tokio::main]
async fn main() {
    let args = BaroukCli::parse();
    let mut config_manager = BaroukConfigManager::from(&args);
    if let Err(error) = args.resolve(&mut config_manager).await {
        println!("Error: {}", error);
    }
}
