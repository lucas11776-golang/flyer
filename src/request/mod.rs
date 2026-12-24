use std::collections::HashMap;

// TODO: what if the request has file the is 5GB forgot need to check if byte 
// make a ref of copies the data...
#[derive(Clone, Debug, Default)]
pub struct Request {
    pub(crate) host: String,
    pub(crate) method: String,
    pub(crate) path: String,
    pub(crate) parameters: HashMap<String, String>,
}

impl Request {
    pub fn is_json(&self) -> bool {
        todo!()
    }

    pub fn parameter(&self, k: &str) -> String {
        self.parameters.get(k).map(|s| s.to_string()).unwrap_or_default()
    }
}

