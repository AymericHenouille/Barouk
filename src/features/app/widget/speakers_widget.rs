use crossterm::event::{KeyEvent};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Rect},
    style::{Modifier, Style},
    widgets::{Row, Table, Widget}
};
use crate::features::{
    app::widget::{
        handle_key::HandleKey, info_list_widget::InfoListWidget,
        info_widget_factory::InfoWidgetFactory,
        speaker_info_widget::SpeakerInfoWidget, 
    }, 
    speaker::speaker::Speaker,
};

pub struct SpeakersWidget<'a> {
    info_list_widget: InfoListWidget<'a, Speaker, SpeakerInfoWidget>
}

impl<'a> SpeakersWidget<'a> {
    pub fn from_speakers(speakers: Vec<Speaker>) -> Self {
        let table = Self::create_speakers_table(speakers.clone());        
        let info_widget_factory = InfoWidgetFactory::new(SpeakerInfoWidget::new);
        let info_list_widget = InfoListWidget::new("speakers", speakers, table, info_widget_factory);
        Self { info_list_widget }
    }

    fn create_speakers_table(speakers: Vec<Speaker>) -> Table<'a> {
        let rows = speakers.iter()
            .cloned()
            .map(Row::from)
            .collect::<Vec<Row>>();
        let widths = [
            Constraint::Max(3),
            Constraint::Fill(1),
            Constraint::Fill(1),
            Constraint::Fill(1),
            Constraint::Fill(1),
        ];
        let style = Style::default().add_modifier(Modifier::REVERSED);
        Table::new(rows, widths)
            .header(Row::new([
                "Id",
                "First name",
                "Last name",
                "Email",
                "Congregation",
            ]))             
            .row_highlight_style(style)
    }
}

impl HandleKey for SpeakersWidget<'_> {
    fn handle_key_event(&mut self, key_event: KeyEvent) {
        self.info_list_widget.handle_key_event(key_event)
    }
}

impl Widget for &mut SpeakersWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        self.info_list_widget.render(area, buf)
    }
}
