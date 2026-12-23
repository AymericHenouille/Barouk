use std::io::{Result, Stdout};

use crossterm::event::{self, KeyEvent, KeyEventKind};
use ratatui::{Terminal, backend::CrosstermBackend};

use crate::ui::Screen;

pub struct AppRunner<S: Screen> {
    screen: S,
    exit: bool,
}

impl<S: Screen> AppRunner<S> {
    pub fn new(screen: S) -> Self {
        Self { screen, exit: false }
    }

    pub fn start(&mut self) -> Result<()> {
        ratatui::run(|terminal| self.run(terminal))
    }

    fn run(&mut self, terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.screen.render(frame))?;   
            if let Ok(keep_running) = self.handle_events() && !keep_running {
                self.stop();
            }
        }
        Ok(())
    }

    fn handle_events(&mut self) -> Result<bool> {
        match event::read()? {
            event::Event::Key(key_event) if key_event.kind == KeyEventKind::Press => self.handle_key_event(key_event),
            _ => Ok(true),
        }
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) -> Result<bool> {
        self.screen.handle_events(key_event)
    }

    pub fn stop(&mut self) {
        self.exit = true;
    }
}

impl<S: Screen> From<S> for AppRunner<S> {
    fn from(value: S) -> Self {
        Self::new(value)
    }
}
