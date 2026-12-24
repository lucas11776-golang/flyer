use std::collections::HashSet;

use crate::{
    Next, Request, Response, Result,
    routing::{router::Router, routes::ROUTES_MIDDLEWARE},
};

pub type GroupHandler = for<'a> fn(&mut Router);

pub struct Group {
    pub(crate) handler: GroupHandler,
    pub(crate) middlewares: HashSet<String>,
    pub(crate) subdomain: Vec<String>,
    pub(crate) path: Vec<String>,
}

impl Group {
    pub fn new(
        handler: GroupHandler,
        middlewares: HashSet<String>,
        subdomain: Vec<String>,
        path: Vec<String>,
    ) -> Self {
        Self {
            handler: handler,
            middlewares: middlewares,
            subdomain: subdomain,
            path: path,
        }
    }

    #[allow(static_mut_refs)]
    pub fn middleware<C, Fut>(&mut self, callback: C) -> &mut Self
    where
        C: Fn(Request, Response, Next) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Response>> + Send + 'static,
    {
        unsafe {
            self.middlewares
                .insert(ROUTES_MIDDLEWARE.add(Box::new(move |req, res, next| {
                    Box::pin(callback(req, res, next))
                })));
            self
        }
    }

    pub(crate) fn call(&self, router: &mut Router) {
        (self.handler)(router);
    }
}
