use std::collections::HashSet;

#[derive(Debug)]
pub struct Route<H> {
    pub method: String,
    pub subdomain: Vec<String>,
    pub path: Vec<String>,
    pub handler: H,
    pub middlewares: HashSet<String>
}

impl <H>Route<H> {
    pub fn middleware() -> Self {
        todo!()
    }
}
