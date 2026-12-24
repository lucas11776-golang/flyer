use once_cell::sync::OnceCell;

pub mod routing;
pub mod request;
pub mod response;
pub mod websocket;
pub mod server;
pub mod utils;

pub use request::Request;
pub use response::Response;
pub use routing::next::Next;
pub use websocket::Ws;

pub use anyhow::Result;

use crate::server::Server;

pub(crate) static mut GLOBAL_SERVER: OnceCell<Server> = OnceCell::new();

#[allow(static_mut_refs)]
pub fn server<'s>(address: &str, port: u32) -> &'s mut Server {
    unsafe  {
        GLOBAL_SERVER
            .set(Server::new(address, port))
            .map_err(|_| "global state already initialized")
            .unwrap();
        GLOBAL_SERVER.get_mut().unwrap()
    }
}