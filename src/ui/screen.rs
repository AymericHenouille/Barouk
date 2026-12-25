use std::io::Result;

use crossterm::event::KeyEvent;
use ratatui::Frame;

pub trait Screen {
    fn init(&mut self);
    fn render(&mut self, frame: &mut Frame);
    fn handle_events(&mut self, key_event: KeyEvent);
    fn should_stop(&self) -> bool;
    fn stop(&mut self);
}
