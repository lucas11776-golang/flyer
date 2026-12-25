use crate::{routing::router::Router, server::Server, utils::vec};

pub(crate) struct Resolver;

// TODO: need to cleanup this struct.
impl Resolver {
    pub fn new(server: &mut Server) {
        Self::resolve(&mut server.routers);
        server.routers.clear();
    }

    fn resolve(nodes: &mut Vec<Router>) {
        for router in nodes {
            Self::recursive(router);
        }
    }

    fn recursive(router: &mut Router) {
        for group in &router.groups {
            let mut middlewares = router.middlewares.clone();

            middlewares.extend(group.middlewares.clone());

            router.routers.push(Router::new(
                group.subdomain.clone(),
                vec::merge(router.path.clone(), group.path.clone()),
                middlewares,
            ));

            group.call(router.routers.last_mut().unwrap());
        }

        Self::resolve(&mut router.routers);
    }
}
