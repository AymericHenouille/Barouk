use ratatui::{buffer::Buffer, layout::{Constraint, Rect}, style::Style, text::{Line, Span}, widgets::{Block, Cell, BorderType, Row, Table, Widget}};

use crate::features::speaker::speaker::Speaker;

pub struct SpeakerInfoWidget {
    speaker: Speaker,
}

impl SpeakerInfoWidget {
    pub fn new(speaker: Speaker) -> Self {
        Self { speaker }
    }
}

impl SpeakerInfoWidget {
    fn create_block(&self) -> Block<'_> {
        let description_style = Style::new().bold();
        let key_style = Style::new().blue().italic();

        let title_description = Span::styled("Speaker", description_style);
        let title_key = format!("({})", self.speaker.id);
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
        let rows = [
            Self::create_detail_row("Id", &self.speaker.id), 
            Self::create_detail_row("First name", &self.speaker.first_name), 
            Self::create_detail_row("Last name", &self.speaker.last_name), 
            Self::create_detail_row("Full name", &self.speaker.full_name), 
            Self::create_detail_row("Congregation", &self.speaker.congregation), 
            Self::create_detail_row("Phone", &self.speaker.phone), 
            Self::create_detail_row("Cell phone", &self.speaker.cell_phone), 
            Self::create_detail_row("Email", &self.speaker.email), 
            Self::create_detail_row("Jw email", &self.speaker.jw_email), 
            Self::create_detail_row("comment", &self.speaker.comment), 
        ];
        let widths = [
            Constraint::Length(12),
            Constraint::Fill(1),
        ];
        Table::new(rows, widths) 
    }
}

impl Widget for &SpeakerInfoWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = self.create_block();
        let details = self.create_details()
            .block(block);
        details.render(area, buf);
    }
}
