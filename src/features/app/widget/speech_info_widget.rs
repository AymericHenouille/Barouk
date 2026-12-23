use ratatui::{layout::Constraint, style::Style, text::{Line, Span}, widgets::{Block, BorderType, Cell, Row, Table, Widget}};

use crate::features::speech::speech::Speech;

pub struct SpeechInfoWidget {
    speech: Speech,
}

impl SpeechInfoWidget {
    pub fn new(speech: Speech) -> Self {
        Self { speech }
    }

    fn create_block(&self) -> Block<'_> {
        let description_style = Style::new().bold();
        let key_style = Style::new().blue().italic();

        let title_description = Span::styled("Speech", description_style);
        let title_key = format!("({})", self.speech.id);
        let title_key = Span::styled(title_key, key_style);
        let title_line = Line::from(vec![
            " ".into(),
            title_description,
            " ".into(),
            title_key,
            " ".into(),
        ]);
        
        let quit_description = Span::styled("Close", description_style);
        let quit_key = Span::styled("<ESC>", key_style);
        let quit_line = Line::from(vec![
            " ".into(),
            quit_description,
            " ".into(),
            quit_key,
            " ".into(),
        ]);

        let top_line = title_line.centered();
        let bottom_line = quit_line.centered();
        Block::bordered()
            .title_top(top_line)
            .title_bottom(bottom_line)
            .border_type(BorderType::Thick)
    }

    fn create_detail_row<'a>(key: &'a str, value: &'a str) -> Row<'a> {
        Row::new([
            Cell::from(Span::styled(key, Style::default().bold().blue())),
            Cell::from(Span::styled(value, Style::new().italic()))
        ])
    }

    fn create_details(&self) -> Table<'_> {
        // let speakers = self.speech.clone().speakers.iter()
        //     .cloned()
        //     .map(|speaker| speaker.full_name)
        //     .collect::<Vec<_>>()
        //     .join("\n")
        //     .as_str();
        let rows = [
            Self::create_detail_row("Id", &self.speech.id), 
            Self::create_detail_row("title", &self.speech.title), 
            // Self::create_detail_row("Speakers", speakers), 
        ];
        let widths = [
            Constraint::Length(8),
            Constraint::Fill(1),
        ];
        Table::new(rows, widths) 
    }
}

impl Widget for &SpeechInfoWidget {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        let block = self.create_block();
        let table = self.create_details().block(block);
        table.render(area, buf);
    }
}
