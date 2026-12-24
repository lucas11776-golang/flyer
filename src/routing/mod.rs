
use futures::future::BoxFuture;

use crate::Result;
// use crate::error::Error;
use crate::Request;
use crate::Response;
use crate::Next;
// use crate::resolver;
// use crate::routing::router::Router;
use crate::websocket::Ws;
// pub(crate) mod routes;
// pub(crate) mod resolver;

pub mod group;
pub mod resolver;
pub mod next;
pub mod route;
pub mod router;
pub mod routes;


pub type HttpHandler = Box<dyn Fn(Request, Response) -> BoxFuture<'static, Result<Response>> + Send + Sync>;

// pub type HttpErrorHandler = Box<dyn Fn(Error, Request, Response, Next) -> BoxFuture<'static, Result<Response>> + Send + Sync>;

/// TODO: need to check the best return...
pub type MiddlewareHandler = Box<dyn Fn(Request, Response, Next) -> BoxFuture<'static, Result<Response>> + Send + Sync>;

// pub type Middlewares = HashMap<String, Box<MiddlewareHandler>>;

pub type WebsocketHandler = Box<dyn Fn(Request, Ws) -> BoxFuture<'static, Ws> + Send + Sync>;
