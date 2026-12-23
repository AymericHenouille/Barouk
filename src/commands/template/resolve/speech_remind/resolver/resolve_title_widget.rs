use ratatui::{widgets::Widget};

use crate::features::{app::{resolve_widget::ResolveWidget, widget::{handle_key::HandleKey, input_widget::InputWidget}}, speech::speech::Speech};

pub struct ResolveTitleWidget {
    input_widget: InputWidget,
}

impl ResolveTitleWidget {
    pub fn new(speech: Option<Speech>) -> Self {
        let value = speech.map(|speech| speech.title);
        let input_widget = InputWidget::new("Speech title", value, Some("Enter the speech title".to_owned()))
            .set_focus(true)
            .clone();
        Self { input_widget }
    }
}

impl ResolveWidget for ResolveTitleWidget {
    type Output = String;

    fn try_to_resolve(&self) -> Option<Self::Output> {
        self.input_widget.try_to_resolve()
    }
}

impl HandleKey for ResolveTitleWidget {
    fn handle_key_event(&mut self, key_event: crossterm::event::KeyEvent) {
        self.input_widget
            .set_focus(true)
            .handle_key_event(key_event);
    }
}

impl Widget for &mut ResolveTitleWidget {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        self.input_widget.render(area, buf); 
    }
}
