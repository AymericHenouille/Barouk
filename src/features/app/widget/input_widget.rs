use crossterm::event::KeyCode;
use ratatui::{style::{Color, Style}, text::Span, widgets::{Block, BorderType, Paragraph, Widget}};

use crate::features::app::{resolve_widget::ResolveWidget, widget::handle_key::HandleKey};

#[derive(Clone)]
pub struct InputWidget {
    label: String,
    value: String,
    placeholder: Option<String>,
    focused: bool,
    resolve: Option<String>,
}

impl InputWidget {
    pub fn new(label: &str, value: Option<String>, placeholder: Option<String>) -> Self {
        Self { 
            label: label.to_owned(), 
            value: value.unwrap_or_default(), 
            placeholder,
            focused: false,
            resolve: None,
        }
    }

    pub fn set_focus(&mut self, focus: bool) -> &mut Self {
        self.focused = focus;
        self
    }
}

impl ResolveWidget for InputWidget {
    type Output = String;

    fn try_to_resolve(&self) -> Option<Self::Output> {
        self.resolve.clone()
    }
}

impl HandleKey for InputWidget {
    fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) {
        if self.focused {
            match key.code {
                KeyCode::Char(c) => { self.value.push(c); },
                KeyCode::Backspace => { self.value.pop(); },
                KeyCode::Enter if !self.value.is_empty() => {
                        self.set_focus(false)
                            .resolve = Some(self.value.to_owned());
                }
                _ => {},
            }
        }
    }
}

impl Widget for &InputWidget {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        let label = Span::styled(self.label.to_owned(), Style::new().bold());
        let color = if self.focused {
            Color::Blue
        } else {
            Color::Gray
        };
       
        let block = Block::bordered()
            .title_top(label)
            .border_style(Style::new().fg(color))
            .border_type(BorderType::Rounded);

        let value = if self.value.is_empty() {
            let placeholder = self.placeholder.clone().unwrap_or_default();
            Span::styled(placeholder, Style::new().italic().gray())     
        } else {
            Span::styled(self.value.to_owned(), Style::new())
        };

        let paragraph = Paragraph::new(value)
            .block(block);

        paragraph.render(area, buf);
    }
}
