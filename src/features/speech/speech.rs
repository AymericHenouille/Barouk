use std::fmt::{Display, Formatter, Result};

use ratatui::widgets::{Cell, Row};
use serde::{Serialize, Deserialize};

use crate::features::speaker::speaker::Speaker;

#[derive(Serialize, Deserialize, Clone)]
pub struct Speech {
    pub id: String,
    pub title: String,
    pub speakers: Vec<Speaker>,
}

impl From<Speech> for Row<'_> {
    fn from(value: Speech) -> Self {
        Row::new([
            Cell::from(value.id),
            Cell::from(value.title)
        ])
    }
}

impl Display for Speech {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let speakers = self.speakers.iter()
            .map(|speaker| speaker.full_name.to_owned())
            .collect::<Vec<_>>()
            .join(" ");
        write!(f, "{} {} {}",
            self.id,
            self.title,
            speakers,
        )
    }
}
