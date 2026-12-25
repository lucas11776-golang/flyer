use std::collections::HashSet;

use crate::{
    Request, Response, Result, routing::{
        HttpHandler, group::{Group, GroupHandler}, route::Route, routes::{ROUTE_NOT_FOUND, ROUTES_HTTP},
    }, utils::{url, vec},
};

macro_rules! impl_http_method {
    ($fn_name:ident, $method:expr) => {
        pub fn $fn_name<C, Fut>(&mut self, path: &str, callback: C) -> &mut Route<HttpHandler>
        where
            C: Fn(Request, Response) -> Fut + Send + Sync + 'static,
            Fut: Future<Output = Result<Response>> + Send + 'static,
        {
            self.route($method, path, callback)
        }
    };
}

#[derive(Default)]
pub struct Router {
    pub(crate) groups: Vec<Group>,
    pub(crate) routers: Vec<Router>,
    pub(crate) middlewares: HashSet<String>, // TODO: need to check a better way.
    pub(crate) subdomain: Vec<String>,
    pub(crate) path: Vec<String>,
}

impl Router {
    pub fn new(subdomain: Vec<String>, path: Vec<String>, middlewares: HashSet<String>) -> Self {
        Self {
            groups: Default::default(),
            routers: Default::default(),
            middlewares: middlewares,
            subdomain: subdomain,
            path: path,
        }
    }

    #[allow(static_mut_refs)]
    pub fn route<C, Fut>(
        &mut self,
        method: &str,
        path: &str,
        callback: C,
    ) -> &mut Route<HttpHandler>
    where
        C: Fn(Request, Response) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Response>> + Send + 'static,
    {
        unsafe {
            ROUTES_HTTP.add(Route {
                method: method.to_uppercase(),
                subdomain: self.subdomain.clone(),
                path: vec::merge(self.path.clone(), url::clean(path)),
                handler: Box::new(move |req, res| Box::pin(callback(req, res))),
                middlewares: self.middlewares.clone(),
            })
        }
    }

    impl_http_method!(get, "GET");
    impl_http_method!(query, "QUERY");
    impl_http_method!(post, "POST");
    impl_http_method!(put, "PUT");
    impl_http_method!(patch, "PATCH");
    impl_http_method!(delete, "DELETE");
    impl_http_method!(copy, "COPY");
    impl_http_method!(head, "HEAD");
    impl_http_method!(options, "OPTIONS");

    pub fn group(&mut self, path: &str, group: GroupHandler) -> &mut Group {
        self.groups.push(Group::new(
            group,
            self.middlewares.clone(),
            self.subdomain.clone(),
            crate::utils::url::clean(path),
        ));
        self.groups.last_mut().unwrap()
    }

    pub fn subdomain(&mut self, subdomain: &str, group: GroupHandler) -> &mut Group {

        let sub = subdomain.split(".").map(|s| s.to_string()).collect();


        self.groups.push(Group::new(
            group,
            self.middlewares.clone(),
            sub,
            self.path.clone(),
        ));
        self.groups.last_mut().unwrap()
    }
    
    #[allow(static_mut_refs)]
    pub fn not_found<C, Fut>(&mut self, callback: C)
    where
        C: Fn(Request, Response) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Response>> + Send + 'static,
    {
        unsafe {
            ROUTE_NOT_FOUND.set(
                Box::new(move |req, res| Box::pin(callback(req, res)))
            )
            .map_err(|_| "not found state already initialized")
            .unwrap();
        }
    }
}
