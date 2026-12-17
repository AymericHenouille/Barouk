use ratatui::{style::Style, widgets::{Block, List, Widget}};

use crate::features::speaker::speaker::Speaker;

pub struct SpeakersWidget {
    speakers: Vec<Speaker>,
}

impl SpeakersWidget {
    pub fn from_speakers(speakers: Vec<Speaker>) -> Self {
        Self { speakers }
    }
}

impl Widget for &SpeakersWidget {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        let fullnames = self.speakers.iter()
            .map(|speaker| speaker.full_name.to_owned())
            .collect::<Vec<String>>();
        let list = List::new(fullnames)
            .block(Block::bordered().title(" Speakers "))
            .highlight_style(Style::new().reversed())
            .highlight_symbol(">>")
            .repeat_highlight_symbol(true);
        list.render(area, buf);
    }
}
