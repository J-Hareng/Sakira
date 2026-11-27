use crate::server::http_constants::requests::Request;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum HandlerError {
    #[error("Missing path in request header")]
    MissingPath,
    #[error("Missing method in request header")]
    MissingMethod,
    #[error("Missing HTTP version in request header")]
    MissingVersion,
}

fn handle(&self, request: Request) -> Result<Response, HandlerError>;
