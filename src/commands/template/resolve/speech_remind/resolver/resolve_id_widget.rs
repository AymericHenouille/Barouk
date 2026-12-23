use ratatui::{widgets::Widget};

use crate::features::app::{resolve_widget::ResolveWidget, widget::{handle_key::HandleKey, input_widget::{InputWidget}}};

pub struct ResolveIdWidget {
    input_widget: InputWidget,
}

impl ResolveIdWidget {
    pub fn new() -> Self {
        let input_widget = InputWidget::new("Speech id", None, Some("Enter the target speech id".to_owned()))
            .set_focus(true)
            .clone();
        Self { input_widget }
    }
}

impl ResolveWidget for ResolveIdWidget {
    type Output = String;

    fn try_to_resolve(&self) -> Option<Self::Output> {
        self.input_widget.try_to_resolve()
    }
}

impl HandleKey for ResolveIdWidget {
    fn handle_key_event(&mut self, key_event: crossterm::event::KeyEvent) {
        self.input_widget
            .set_focus(true)
            .handle_key_event(key_event);
    }
}

impl Widget for &mut ResolveIdWidget {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        self.input_widget.render(area, buf); 
    }
}
