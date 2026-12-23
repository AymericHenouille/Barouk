use std::fmt::{Display, Formatter, Result};

use ratatui::widgets::{Cell, Row};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Speaker {
    pub id: String,
    #[serde(rename = "firstName")]
    pub first_name: String, 
    #[serde(rename = "lastName")]
    pub last_name: String,
    #[serde(rename = "fullName")]
    pub full_name: String,
    pub congregation: String,
    pub phone: String,
    #[serde(rename = "cellPhone")]
    pub cell_phone: String,
    pub email: String,
    #[serde(rename = "jwEmail")]
    pub jw_email: String,
    pub comment: String,
}


impl From<Speaker> for Row<'_> {
    fn from(value: Speaker) -> Self {
        Row::new([
            Cell::from(value.id),
            Cell::from(value.first_name),
            Cell::from(value.last_name),
            Cell::from(value.email),
            Cell::from(value.congregation)
        ])
    }
}

impl Display for Speaker {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        writeln!(f, "{} {} {} {} {} {} {} {} {} {}", 
            self.id, 
            self.first_name, 
            self.last_name, 
            self.full_name, 
            self.congregation, 
            self.phone, 
            self.cell_phone, 
            self.email, 
            self.jw_email, 
            self.comment,
        )
    }
}

