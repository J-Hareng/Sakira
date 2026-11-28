use crate::server::http_constants::requests::Request;
use crate::server::http_constants::response::Response;
use thiserror::Error;
use tokio::net::tcp;

use std::collections::HashMap;
use std::net::TcpStream;
use std::sync::Arc;

#[derive(Error, Debug)]
pub enum HandlerError {
    #[error("Missing path in request header")]
    MissingPath,
    #[error("Missing method in request header")]
    MissingMethod,
    #[error("Missing HTTP version in request header")]
    MissingVersion,
}

type HandlerFuncRaw = dyn Fn(Request, TcpStream) -> Result<Response, HandlerError> + Send + Sync;

type HandlerFunc = Arc<HandlerFuncRaw>;

// #[derive(Debug)]
pub struct Router {
    func_map: HashMap<String, HandlerFunc>,
}
impl Router {
    pub fn new() -> Router {
        Router {
            func_map: HashMap::new(),
        }
    }
    pub fn add_route(&mut self, method: &str, path: &str, handler_func: HandlerFunc) {
        self.func_map
            .insert(format!("{}!!{}", method, path), handler_func);
    }

    pub fn route(&self, req: Request, tcp_stream: TcpStream) {
        if req.header.path.starts_with("/api/") {
            self.route_api(req, tcp_stream);
        }
    }
    fn route_api(&self, req: Request, tcp_stream: TcpStream) {
        let key = format!("{}!!{}", req.header.method, req.header.path);

        if let Some(handler) = self.func_map.get(&key) {
            let handler_func = handler.clone();
            dispatch(handler_func, req, tcp_stream)
        }
    }
    pub fn route_static(&self, req: Request, tcp_stream: TcpStream) {}
}

fn dispatch(f: HandlerFunc, req: Request, tcp_stream: TcpStream) {
    tokio::spawn(async move { f(req, tcp_stream) });
}
