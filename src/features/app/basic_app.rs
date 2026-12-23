use std::io::Result;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{DefaultTerminal, Frame, widgets::{Widget}};

use crate::features::app::widget::handle_key::HandleKey;

pub struct BasicApp<W> 
where
    for <'a> &'a mut W: Widget,
    W: HandleKey,
{
    exit: bool,
    widget: W
}

impl<W> BasicApp<W> 
where
    for <'a> &'a mut W: Widget,
    W: HandleKey,
{
    pub fn from_widget(widget: W) -> Self {
        Self {
            exit: false,
            widget,
        }
    }

    pub fn run_app(&mut self) -> Result<()> {
        ratatui::run(|term| self.run(term))?;
        Ok(())
    }

    pub fn exit(&mut self) {
        self.exit = true;
    }

    fn run(&mut self, term: &mut DefaultTerminal) -> Result<()> {
        while !self.exit {
            term.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&mut self, frame: &mut Frame) {
        frame.render_widget(&mut self.widget, frame.area());
    }

    fn handle_events(&mut self) -> Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event);
            },
            _ => {},
        };
        Ok(())
    }

    fn handle_key_event(&mut self, event: KeyEvent) {
        match event.code {
            KeyCode::Char('q') => self.exit(),
            _ => self.widget.handle_key_event(event),
        }
    }
} 
