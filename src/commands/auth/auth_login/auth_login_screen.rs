use ratatui::prelude::Frame;
use crossterm::event::KeyEvent;

use crate::commands::auth::auth_login::auth_login_args::AuthLoginArgs; 
use crate::ui::Screen;

pub struct AuthLoginScreen {
    keep_running: bool,
}

impl AuthLoginScreen {
    pub fn new() -> Self {
        Self {
            keep_running: true,
        }
    }
}

impl Screen for AuthLoginScreen {
    fn init(&mut self) {

    }

    fn render(&mut self, frame: &mut Frame) {

    }

    fn handle_events(&mut self, key_event: KeyEvent) {
        self.keep_running = false;
    }

    fn should_stop(&self) -> bool {
        !self.keep_running
    }

    fn stop(&mut self) {

    }
}

impl From<AuthLoginArgs> for AuthLoginScreen {
    fn from(_: AuthLoginArgs) -> Self {
        Self::new()
    }
}
