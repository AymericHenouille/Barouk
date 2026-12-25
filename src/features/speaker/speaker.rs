use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub struct Speaker {
    pub id: String,
    #[serde(rename = "firstName")]
    pub first_name: String,
    #[serde(rename = "lastName")]
    pub last_name: String,
    #[serde(rename = "fullName")]
    pub full_name: String,
    pub phone: String,
    #[serde(rename = "cellPhone")]
    pub cell_phone: String,
    pub email: String,
    #[serde(rename = "jwEmail")]
    pub jw_email: String,
    pub comment: String,
}
