use clap::{ValueEnum};

#[derive(ValueEnum, Clone)]
pub enum ConfigFormatKey {
    #[value(name = "flat")]
    Flat,
    #[value(name = "toml")]
    Toml,
    #[value(name = "json")]
    Json
}

