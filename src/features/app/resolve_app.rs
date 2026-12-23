use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{DefaultTerminal, Frame, widgets::Widget};

use crate::features::app::{resolve_widget::ResolveWidget, widget::handle_key::HandleKey};

pub struct ResolveApp<W> {
    exit: bool,
    widget: W,
}

impl<W> ResolveApp<W>
where
    W: ResolveWidget + HandleKey,
    for<'a> &'a mut W: Widget,
{
    pub fn new(widget: W) -> Self {
        Self { widget, exit: false }
    }

    pub fn resolve(&mut self, value: Option<W::Output>) -> Result<W::Output, Box<dyn std::error::Error>> {
        if let Some(value) = value {
            Ok(value)
        } else {
            ratatui::run(|term| self.run(term))
        }
    }

    pub fn exit(&mut self) {
        self.exit = true;
    }

    fn run(&mut self, term: &mut DefaultTerminal) -> Result<W::Output, Box<dyn std::error::Error>> {
        loop {
            term.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
            if let Some(result) = self.widget.try_to_resolve() {
                break Ok(result);
            } else if self.exit {
                break Err("exit".into())
            }
        }
    }

    fn draw(&mut self, frame: &mut Frame) {
        frame.render_widget(&mut self.widget, frame.area());
    }

    fn handle_events(&mut self) -> Result<(), Box<dyn std::error::Error>> {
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
            KeyCode::Esc => self.exit(),
            _ => self.widget.handle_key_event(event),
        }
    }
}
