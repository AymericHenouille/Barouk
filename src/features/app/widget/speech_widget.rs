use ratatui::{layout::Constraint, style::{Modifier, Style}, widgets::{Row, Table, Widget}};

use crate::features::{app::widget::{handle_key::HandleKey, info_list_widget::{InfoListWidget}, info_widget_factory::InfoWidgetFactory, speech_info_widget::SpeechInfoWidget}, speech::speech::Speech};

pub struct SpeechWidget<'a> {
   info_list_widget: InfoListWidget<'a, Speech, SpeechInfoWidget>, 
}

impl<'a> SpeechWidget<'a> {
    pub fn from_speeches(speeches: Vec<Speech>) -> Self {
        let table = Self::create_table(speeches.clone());
        let info_widget_factory = InfoWidgetFactory::new(SpeechInfoWidget::new);
        let info_list_widget = InfoListWidget::new("Speeches", speeches, table, info_widget_factory);
        Self { info_list_widget }
    }

    fn create_table(speeches: Vec<Speech>) -> Table<'a> {
        let rows = speeches.iter()
            .cloned()
            .map(Row::from)
            .collect::<Vec<Row>>();
        let widths = [
            Constraint::Max(3),
            Constraint::Fill(1),
        ];
        Table::new(rows, widths)
            .row_highlight_style(Style::new().add_modifier(Modifier::REVERSED))
            .header(Row::new([
                "Id",
                "Title"
            ]))
    }
}

impl Widget for &mut SpeechWidget<'_> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        self.info_list_widget.render(area, buf)
    }
}

impl HandleKey for SpeechWidget<'_> {
    fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) {
        self.info_list_widget.handle_key_event(key)
    }
}
