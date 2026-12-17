use std::collections::HashMap;

pub struct UrlBuilder {
    _address: String,
    _query: HashMap<String, String>,
}

impl UrlBuilder {
    pub fn new() -> Self {
        Self { 
            _address: String::new(),
            _query: HashMap::new(),
        }
    }

    pub fn address(mut self, address: &str) -> Self {
        self._address = address.to_owned();
        self
    }

    pub fn append(mut self, key: &str, value: Option<String>) -> Self {
        if let Some(v) = value {
            self._query.insert(key.to_string(), v);
        }
        self
    }

    pub fn build(&self) -> String {
        let address = self._address.to_owned();
        let query = self._query.iter()
            .map(|(key, value)| format!("{}={}", key, value))
            .collect::<Vec<String>>()
            .join("&");

        format!("{}?{}", address, query)
    }
}
