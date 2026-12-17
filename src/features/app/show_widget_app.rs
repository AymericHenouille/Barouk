use std::io::Result;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{DefaultTerminal, Frame, widgets::{Widget}};

pub struct ShowWidgetApp<W> 
where
    for <'a> &'a W: Widget,
{
    exit: bool,
    widget: W
}

impl<W> ShowWidgetApp<W> 
where
    for <'a> &'a W: Widget,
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

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(&self.widget, frame.area());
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
        if let KeyCode::Char('q') = event.code { 
            self.exit() 
        }
    }
} 
