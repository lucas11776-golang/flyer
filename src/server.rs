use crate::{
    Request, Response, response::HTTP_NOT_FOUND, routing::{
        resolver::Resolver,
        router::Router,
        routes::{ROUTE_NOT_FOUND, ROUTES_HTTP},
    }, utils::url,
};

pub struct Server {
    pub(crate) address: String,
    pub(crate) port: u32,
    pub(crate) routers: Vec<Router>,
}

impl Server {
    pub fn new(address: &str, port: u32) -> Self {
        Self {
            address: String::from(address),
            port: port,
            routers: Default::default(),
        }
    }


    // TODO: fix sub
    #[allow(static_mut_refs)]
    pub async fn on_request(&self, req: Request) -> Response {
        unsafe {
            // TODO: need to make host url friendly `api.example.com` -> `https://api.example.com`
            let path = req.path.clone();
            let sub: Vec<String> = url::extract_subdomain(&req.host)
                .split(".")
                .map(str::to_owned)
                .collect();

            let method = req.method.clone();

            let res = Response::new();

            let sub_refs: Vec<&str> = sub.iter().map(String::as_str).collect();

            let matched = ROUTES_HTTP.get(&method, &sub_refs, &path);

            let Some(route) = matched else {
                let not_found = ROUTE_NOT_FOUND.get();

                let Some(handler) = not_found else {
                    return res.status(HTTP_NOT_FOUND).body("<h1>Page Not Found</h1>");
                };
                let handler = (handler)(req, res).await;

                let Ok(res) = handler else {
                    panic!("handle callback not found page error.");
                };

                return res;
            };

            let response = (route.handler)(req, res).await;

            let Ok(res) = response else {
                panic!("Error controller error not handled");
            };

            res
        }
    }

    pub fn router(&mut self) -> &mut Router {
        self.routers.push_mut(Default::default())
    }

    async fn tcp() {}

    async fn udp() {}

    // TODO: remove for testing
    pub fn resolve_routes(&mut self) {
        Resolver::new(self);
    }

    pub fn listen(&mut self) {}
}

#[cfg(test)]
mod on_request {
    use crate::{
        Request,
        response::{HTTP_NOT_FOUND, HTTP_OK},
        server::Server,
    };
    use std::collections::HashMap;

    pub fn seed_server() -> Server {
        let mut server = Server::new("127.0.0.1", 8080);

        server.router().group("/", |router| {
            router.get("/", async |_req, res| res.body("<h1>Hello World</h1>").ok());
            router.get("about", async |_req, res| {
                res.body("<h1>This about page</h1>").ok()
            });
        });

        server.router().subdomain("api", |router| {
            router.group("products", |router| {
                router.get("/", async |_req, res| {
                    res.body("<h1>List of products</h1>").ok()
                });
                router.group("{{product}}", |router| {
                    router.get("/", async |req, res| {
                        res.body(format!("<h1>Product: {}</h1>", req.parameter("product")))
                            .ok()
                    });
                });
            });
        });

        server.resolve_routes(); // TODO: will remove

        server
    }

    #[tokio::test]
    pub async fn test_web_pages() {
        let server = seed_server();

        // Subdomain: `` | PATH `/`
        let req = Request {
            host: String::from("example.com"),
            method: String::from("GET"),
            path: String::from(""),
            ..Default::default()
        };

        let res = server.on_request(req).await;

        assert_eq!(res.status_code, HTTP_OK);
        assert_eq!(
            String::from_utf8_lossy(&res.content.to_vec()),
            "<h1>Hello World</h1>"
        );

        // Subdomain: `` | PATH `about`
        let req = Request {
            host: String::from("example.com"),
            method: String::from("GET"),
            path: String::from("/about"),
            ..Default::default()
        };

        let res = server.on_request(req).await;

        assert_eq!(res.status_code, HTTP_OK);
        assert_eq!(
            String::from_utf8_lossy(&res.content.to_vec()),
            "<h1>This about page</h1>"
        );
    }

    #[tokio::test]
    pub async fn test_api() {
        let server = seed_server();

        // Subdomain: `api` | PATH `/products`
        let req = Request {
            host: String::from("api.example.com"),
            method: String::from("GET"),
            path: String::from("products"),
            ..Default::default()
        };

        let res = server.on_request(req).await;

        assert_eq!(res.status_code, HTTP_OK);
        assert_eq!(String::from_utf8_lossy(&res.content.to_vec()), "<h1>List of products</h1>");

        // Subdomain: `api` | PATH `/products`
        let req = Request {
            host: String::from("api.example.com"),
            method: String::from("GET"),
            path: String::from("products/304"),
            parameters: {
                let mut p = HashMap::new();
                p.insert(String::from("product"), String::from("304"));
                p
            },
            ..Default::default()
        };

        let res = server.on_request(req).await;

        assert_eq!(res.status_code, HTTP_OK);
        assert_eq!(String::from_utf8_lossy(&res.content.to_vec()), "<h1>Product: 304</h1>");
    }

    #[tokio::test]
    pub async fn test_page_not_found() {
        let server = seed_server();

        // Subdomain: `` | PATH `cart` - page not found
        let req = Request {
            host: String::from("example.com"),
            method: String::from("GET"),
            path: String::from("/cart"),
            ..Default::default()
        };

        let res = server.on_request(req).await;

        assert_eq!(res.status_code, HTTP_NOT_FOUND);
        assert_eq!(
            String::from_utf8_lossy(&res.content.to_vec()),
            "<h1>Page Not Found</h1>"
        );
    }
}
