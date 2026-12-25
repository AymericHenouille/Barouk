use std::collections::HashMap;

pub struct QueryBuilder {
    path: String,
    parameters: HashMap<String, String>,
}

impl QueryBuilder {
    pub fn new() -> Self {
        Self {
            path: String::new(),
            parameters: HashMap::new(),
        }
    }

    pub fn path(mut self, path: &str) -> Self {
        self.path = path.to_owned();
        self
    }

    pub fn append(mut self, key: &str, value: Option<String>) -> Self {
        if let Some(value) = value {
            let key = key.to_owned();
            self.parameters.insert(key, value);
        }
        self
    }
    
    pub fn build(self) -> String {
        let base = self.path.trim_end_matches('/');
        if self.parameters.is_empty() {
            base.to_string()
        } else {
            let queries = self.parameters.iter()
                .map(|(key, value)| format!("{}={}", key, value))
                .collect::<Vec<_>>()
                .join("&");
            format!("{}?{}", base, queries)
        }
    }
}

