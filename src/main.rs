use flyer::{
    Next, Request, Response, Result, response::HTTP_NOT_FOUND, routing::{router::Router, routes::ROUTES_HTTP}, server,
};

pub async fn is_json(req: Request, res: Response, next: Next) -> Result<Response> {
    if !req.is_json() {
        return res.result();
    }
    next.handle(req, res)
}

pub async fn index(_req: Request, res: Response) -> Result<Response> {
    res.status(HTTP_NOT_FOUND).result()
}

pub fn routes(router: &mut Router) {
    router.query("/", index);

    router
        .group("api", |router| {
            router.group("products", |router| {
                router.query("/", index);
            });
        });

    router
        .group("dashboard", |router| {
            router.group("/", |router| {
                router.query("/", index);
            });
        });
        // .middleware(is_json);


    router.not_found(async |_req, res: Response| {
        res
            .status(HTTP_NOT_FOUND)
            .body("<h1>Page Not Found</h1>")
            .ok()
    });
}

#[allow(static_mut_refs)]
pub fn main() {
    let server = server("127.0.0.1", 8080);

    routes(server.router());

    server.resolve_routes();


    unsafe {
        println!("ROUTES ALL: {}", ROUTES_HTTP.len());
    }

    server.listen();
}
