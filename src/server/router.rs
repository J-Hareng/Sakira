use crate::server::http_constants::requests::Request;
use crate::server::http_constants::response::Response;
use crate::server::routes;

use thiserror::Error;

use core::sync;
use std::collections::HashMap;
use std::pin::Pin;
use tokio::net::TcpStream;

use std::sync::Arc;

#[derive(Error, Debug)]
pub enum HandlerError {
    #[error("No public Path found in env")]
    PublicPathNotFoundEnv,

    #[error("Cant serve static file, File does not exist: {0}")]
    StatucFileNotFound(String),
}

type HandlerFuncRaw = dyn Fn(Request, TcpStream) -> HandlerReturnValue + Send + Sync;

pub type HandlerReturnValue =
    Pin<Box<dyn Future<Output = Result<Response, HandlerError>> + Send + Sync>>;

pub type HandlerFunc = Arc<HandlerFuncRaw>;

const STATIC_FILE_HASH_NAME: &str = "STAIC";
// #[derive(Debug)]
pub struct Router {
    func_map: HashMap<String, HandlerFunc>,
}
impl Router {
    pub fn new() -> Router {
        let mut map = HashMap::new();
        map.insert(
            STATIC_FILE_HASH_NAME.to_string(),
            routes::serve_files::serve_file(),
        );
        Router { func_map: map }
    }

    pub fn add_route(&mut self, method: &str, path: &str, handler_func: HandlerFunc) {
        self.func_map
            .insert(format!("{}!!{}", method, path), handler_func);
    }

    pub fn route(&self, req: Request, tcp_stream: TcpStream) {
        if req.header.path.starts_with("/api/") {
            self.route_api(req, tcp_stream);
        } else {
            self.route_static(req, tcp_stream);
        }
    }
    fn route_api(&self, req: Request, tcp_stream: TcpStream) {
        let key = format!("{}!!{}", req.header.method, req.header.path);

        if let Some(handler) = self.func_map.get(&key) {
            dispatch(handler.clone(), req, tcp_stream)
        }
    }
    pub fn route_static(&self, req: Request, tcp_stream: TcpStream) {
        let func = self.func_map.get(STATIC_FILE_HASH_NAME).unwrap();
        dispatch(func.clone(), req, tcp_stream);
    }
}

fn dispatch(f: HandlerFunc, req: Request, tcp_stream: TcpStream) {
    log::debug!(
        "dispatching request: {} {}",
        req.header.method,
        req.header.path
    );

    tokio::spawn(async move { f(req, tcp_stream).await });
}
