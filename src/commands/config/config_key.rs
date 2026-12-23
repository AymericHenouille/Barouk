use clap::ValueEnum;

#[derive(ValueEnum, Clone)]
pub enum ConfigKey {
    #[value(name = "profile.first_name")]
    ProfileFirstName,
    #[value(name = "profile.last_name")]
    ProfileLastName,
    #[value(name = "server.address")]
    ServerAddress,
    #[value(name = "server.callback_port")]
    ServerCallbackPort,
    #[value(name = "server.session_cache")]
    ServerSessionCache,
}
