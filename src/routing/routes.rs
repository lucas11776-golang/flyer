use std::{cell::LazyCell, collections::{HashMap, HashSet}};

use once_cell::sync::OnceCell;

use crate::routing::{HttpHandler, MiddlewareHandler, WebsocketHandler, route::Route};

pub static mut ROUTES_HTTP: LazyCell<Routes<HttpHandler>> = LazyCell::new(|| { Default::default() });
pub(crate) static mut ROUTES_WEBSOCKET: LazyCell<Routes<WebsocketHandler>> = LazyCell::new(|| { Default::default() });
pub(crate) static mut ROUTES_MIDDLEWARE: LazyCell<Middlewares> = LazyCell::new(|| { Default::default() });
pub(crate) static mut ROUTE_NOT_FOUND: OnceCell<HttpHandler> = OnceCell::new();
// pub(crate) static mut ROUTE_ERROR: OnceCell<Middlewares> = LazyCell::new(|| { Default::default() });


#[derive(Default)]
pub struct Middlewares {
    inner: HashMap<String, Box<MiddlewareHandler>>,
}

impl Middlewares {
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    pub fn add(&mut self, callback: MiddlewareHandler) -> String {
        let call: MiddlewareHandler = Box::new(callback);
        let raw_ptr: *mut MiddlewareHandler = Box::into_raw(Box::new(call));
        let ptr = format!("{:p}", raw_ptr);
        let handler: Box<MiddlewareHandler> = unsafe { Box::from_raw(raw_ptr) };

        self.inner.insert(ptr.clone(), handler);

        ptr
    }

    pub fn get(&self, ptr: &str) -> &Box<MiddlewareHandler> {
        self.inner.get(ptr).unwrap()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RouteId(pub usize);

pub struct MatchedRoute<'a, H> {
    pub id: RouteId,
    pub handler: &'a H,
    pub middlewares: &'a HashSet<String>,
    pub subdomain_params: Vec<(&'a str, &'a str)>,
    pub path_params: Vec<(&'a str, &'a str)>,
    pub score: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct MatchRank {
    score: u32,
    exact_method: u8,   // 1 = exact, 0 = "*"
    has_subdomain: u8,  // 1 = non-empty subdomain, 0 = host-agnostic
    earliest_order: usize,
}

#[derive(Debug, Clone)]
struct TrieHit<'a, V> {
    value: &'a V,
    params: Vec<(&'a str, &'a str)>,
    score: u32,
}

#[derive(Debug, Clone)]
struct TrieNode<V> {
    static_children: HashMap<String, TrieNode<V>>,
    param: Option<(String, Box<TrieNode<V>>)>,
    wildcard_values: Vec<V>,
    values: Vec<V>,
}

impl<V> Default for TrieNode<V> {
    fn default() -> Self {
        Self {
            static_children: HashMap::new(),
            param: None,
            wildcard_values: Vec::new(),
            values: Vec::new(),
        }
    }
}

impl<V> TrieNode<V> {
    fn insert(&mut self, segments: &[String], value: V) {
        let mut curr = self;
        for seg in segments {
            if seg == "*" {
                curr.wildcard_values.push(value);
                return;
            }
            if let Some(name) = seg.strip_prefix("{{").and_then(|s| s.strip_suffix("}}")) {
                let (_, next) = curr
                    .param
                    .get_or_insert_with(|| (name.to_string(), Box::new(TrieNode::default())));
                curr = next;
            } else {
                curr = curr.static_children.entry(seg.clone()).or_default();
            }
        }
        curr.values.push(value);
    }

    fn collect<'a>(&'a self, segments: &[&'a str], out: &mut Vec<TrieHit<'a, V>>) {
        fn dfs<'a, V>(
            node: &'a TrieNode<V>,
            segs: &[&'a str],
            idx: usize,
            score: u32,
            params: &mut Vec<(&'a str, &'a str)>,
            out: &mut Vec<TrieHit<'a, V>>,
        ) {
            if idx == segs.len() {
                for v in &node.values {
                    out.push(TrieHit {
                        value: v,
                        params: params.clone(),
                        score,
                    });
                }
                for v in &node.wildcard_values {
                    out.push(TrieHit {
                        value: v,
                        params: params.clone(),
                        score: score + 1,
                    });
                }
                return;
            }

            let seg = segs[idx];

            // 1. Static segment (+3)
            if let Some(child) = node.static_children.get(seg) {
                dfs(child, segs, idx + 1, score + 3, params, out);
            }

            // 2. {{param}} segment (+2)
            if let Some((name, child)) = &node.param {
                params.push((name.as_str(), seg));
                dfs(child, segs, idx + 1, score + 2, params, out);
                params.pop();
            }

            // 3. Catch-all wildcard (+1)
            for v in &node.wildcard_values {
                out.push(TrieHit {
                    value: v,
                    params: params.clone(),
                    score: score + 1,
                });
            }
        }

        let mut params = Vec::new();
        dfs(self, segments, 0, 0, &mut params, out);
    }
}

pub struct Routes<H> {
    routes: Vec<Route<H>>,
    subdomain_trie: TrieNode<usize>,
    path_trie: TrieNode<usize>,
    any_subdomain_routes: Vec<usize>,
    exact_path_index: HashMap<String, Vec<usize>>,
}

impl<H> Default for Routes<H> {
    fn default() -> Self {
        Self::new()
    }
}

impl<H> Routes<H> {
    pub fn new() -> Self {
        Self {
            routes: Vec::new(),
            subdomain_trie: TrieNode::default(),
            path_trie: TrieNode::default(),
            any_subdomain_routes: Vec::new(),
            exact_path_index: HashMap::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.routes.len()
    }

    pub fn add(&mut self, mut route: Route<H>) -> &mut Route<H> {
        let id = self.routes.len();
        route.method = route.method.to_ascii_uppercase();

        let sub_segs: Vec<String> = route
            .subdomain
            .iter()
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .collect();

        let path_segs: Vec<String> = route
            .path
            .iter()
            .map(|s| s.trim_matches('/').to_string())
            .filter(|s| !s.is_empty())
            .collect();

        if sub_segs.is_empty() {
            self.any_subdomain_routes.push(id);
        } else {
            self.subdomain_trie.insert(&sub_segs, id);
        }

        let is_exact_path = path_segs
            .iter()
            .all(|s| s != "*" && !(s.starts_with("{{") && s.ends_with("}}")));

        if is_exact_path {
            let key = format!("{}:/{}", route.method, path_segs.join("/"));
            self.exact_path_index.entry(key).or_default().push(id);
        }

        self.path_trie.insert(&path_segs, id);

        self.routes.push(route);

        self.routes.get_mut(id).unwrap()
    }

    pub fn get<'a>(
        &'a self,
        method: &str,
        subdomain_segments: &[&'a str],
        path: &'a str,
    ) -> Option<MatchedRoute<'a, H>> {
        let method = method.to_ascii_uppercase();
        let path_segs: Vec<&'a str> = path
            .trim_matches('/')
            .split('/')
            .filter(|s| !s.is_empty())
            .collect();

        // 1. Best subdomain hit per route ID: (score, has_subdomain, params)
        let mut sub_best: HashMap<usize, (u32, u8, Vec<(&'a str, &'a str)>)> = HashMap::new();

        let mut sub_hits = Vec::new();
        self.subdomain_trie.collect(subdomain_segments, &mut sub_hits);
        for hit in sub_hits {
            let id = *hit.value;
            let cand = (hit.score, 1u8, hit.params);
            sub_best
                .entry(id)
                .and_modify(|curr| {
                    if (cand.0, cand.1) > (curr.0, curr.1) {
                        *curr = cand.clone();
                    }
                })
                .or_insert(cand);
        }

        for &id in &self.any_subdomain_routes {
            sub_best.entry(id).or_insert((0, 0, Vec::new()));
        }

        if sub_best.is_empty() {
            return None;
        }

        // 2. Collect path candidates (fast-path exact + trie)
        let mut path_hits: Vec<TrieHit<'a, usize>> = Vec::new();

        let exact_key = format!("{}:/{}", method, path_segs.join("/"));
        let exact_path_score = (path_segs.len() as u32) * 3;
        if let Some(ids) = self.exact_path_index.get(&exact_key) {
            for id in ids {
                path_hits.push(TrieHit {
                    value: id,
                    params: Vec::new(),
                    score: exact_path_score,
                });
            }
        }

        self.path_trie.collect(&path_segs, &mut path_hits);

        // 3. Pick highest-ranked intersection
        let total = self.routes.len();
        let mut best: Option<(
            MatchRank,
            usize,
            Vec<(&'a str, &'a str)>,
            Vec<(&'a str, &'a str)>,
        )> = None;

        for hit in path_hits {
            let id = *hit.value;
            let route = &self.routes[id];

            let exact_method = if route.method == method {
                1u8
            } else if route.method == "*" {
                0u8
            } else {
                continue;
            };

            let Some((sub_score, has_sub, sub_params)) = sub_best.get(&id) else {
                continue;
            };

            let rank = MatchRank {
                score: sub_score + hit.score,
                exact_method,
                has_subdomain: *has_sub,
                earliest_order: total.saturating_sub(id),
            };

            let replace = match &best {
                None => true,
                Some((curr_rank, ..)) => rank > *curr_rank,
            };

            if replace {
                best = Some((rank, id, sub_params.clone(), hit.params));
            }
        }

        let (rank, id, subdomain_params, path_params) = best?;
        let route = &self.routes[id];

        Some(MatchedRoute {
            id: RouteId(id),
            handler: &route.handler,
            middlewares: &route.middlewares,
            subdomain_params,
            path_params,
            score: rank.score,
        })
    }
}

#[cfg(test)]
mod routes {
    use std::collections::HashSet;

    use crate::routing::{route::Route, routes::Routes};

    fn mw(names: &[&str]) -> HashSet<String> {
        names.iter().map(|s| (*s).to_string()).collect()
    }

    fn seed_router() -> Routes<&'static str> {
        let mut router = Routes::new();

        // 1. Broad catch-all
        router.add(Route {
            method: "*".to_string(),
            subdomain: vec![],
            path: vec!["api".to_string(), "*".to_string()],
            handler: "api_catch_all",
            middlewares: mw(&["logger"]),
        });

        // 2. Dynamic tenant subdomain + dynamic product path
        router.add(Route {
            method: "GET".to_string(),
            subdomain: vec!["{{tenant}}".to_string(), "api".to_string()],
            path: vec!["api".to_string(), "products".to_string(), "{{product}}".to_string()],
            handler: "tenant_product_detail",
            middlewares: mw(&["auth", "tenant_quota"]),
        });

        // 3. Exact subdomain + dynamic product path
        router.add(Route {
            method: "GET".to_string(),
            subdomain: vec!["shop".to_string(), "api".to_string()],
            path: vec!["api".to_string(), "products".to_string(), "{{product}}".to_string()],
            handler: "shop_product_detail",
            middlewares: mw(&["auth"]),
        });

        // 4. Exact subdomain + exact static path
        router.add(Route {
            method: "GET".to_string(),
            subdomain: vec!["shop".to_string(), "api".to_string()],
            path: vec!["api".to_string(), "products".to_string(), "featured".to_string()],
            handler: "shop_featured_products",
            middlewares: mw(&["cache"]),
        });

        // 5. Host-agnostic exact path
        router.add(Route {
            method: "GET".to_string(),
            subdomain: vec![],
            path: vec!["healthz".to_string()],
            handler: "health_check",
            middlewares: HashSet::new(),
        });

        // 6. Write endpoint (POST) with subdomain + path params
        router.add(Route {
            method: "POST".to_string(),
            subdomain: vec!["{{tenant}}".to_string(), "api".to_string()],
            path: vec!["api".to_string(), "orders".to_string()],
            handler: "create_order",
            middlewares: mw(&["auth", "idempotency"]),
        });

        router
    }

    #[test]
    pub fn test_broad_catch_all() {
        let router = seed_router();
        let hit = router
            .get("DELETE", &["unknown", "api"], "/api/legacy/export")
            .expect("expected wildcard catch-all match");

        assert_eq!(*hit.handler, "api_catch_all");
        assert!(hit.middlewares.contains("logger"));
    }

    #[test]
    pub fn test_dynamic_tenant_subdomain_dynamic_product_path() {
        let router = seed_router();
        let hit = router
            .get("GET", &["acme", "api"], "/api/products/sku-99")
            .expect("expected tenant product route");

        assert_eq!(*hit.handler, "tenant_product_detail");
        assert_eq!(hit.subdomain_params, vec![("tenant", "acme")]);
        assert_eq!(hit.path_params, vec![("product", "sku-99")]);
        assert!(hit.middlewares.contains("tenant_quota"));
    }

    #[test]
    pub fn test_exact_subdomain_dynamic_product_path() {
        let router = seed_router();
        let hit = router
            .get("GET", &["shop", "api"], "/api/products/sku-99")
            .expect("expected shop product route");

        assert_eq!(*hit.handler, "shop_product_detail");
        assert_eq!(hit.path_params, vec![("product", "sku-99")]);
        assert!(!hit.middlewares.contains("tenant_quota"));
    }

    #[test]
    pub fn test_exact_subdomain_exact_static_path_highest_score_for_featured_products() {
        let router = seed_router();
        let featured = router
            .get("GET", &["shop", "api"], "/api/products/featured")
            .expect("expected featured products route");
        let dynamic = router
            .get("GET", &["shop", "api"], "/api/products/sku-99")
            .expect("expected dynamic product route");

        assert_eq!(*featured.handler, "shop_featured_products");
        assert!(featured.subdomain_params.is_empty());
        assert!(featured.path_params.is_empty());
        assert!(featured.middlewares.contains("cache"));
        assert!(featured.score > dynamic.score);
    }

    #[test]
    pub fn test_host_agnostic_exact_path_empty_subdomain() {
        let router = seed_router();
        let hit = router
            .get("GET", &[], "/healthz")
            .expect("expected host-agnostic healthz route");

        assert_eq!(*hit.handler, "health_check");
        assert!(hit.middlewares.is_empty());
    }

    #[test]
    pub fn test_write_endpoint_post_with_subdomain_path_params() {
        let router = seed_router();
        let hit = router
            .get("POST", &["acme", "api"], "/api/orders")
            .expect("expected POST orders route");

        assert_eq!(*hit.handler, "create_order");
        assert_eq!(hit.subdomain_params, vec![("tenant", "acme")]);
        assert!(hit.middlewares.contains("auth"));
        assert!(hit.middlewares.contains("idempotency"));
    }
}
