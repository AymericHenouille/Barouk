use clap::Subcommand;

use crate::commands::auth::{login::login_args::LoginArgs, logout::logout_args::LogoutArgs, status::status_args::StatusArgs};

#[derive(Subcommand)]
pub enum AuthCommand {
    Login(LoginArgs),
    Logout(LogoutArgs),
    Status(StatusArgs),
}
