use crate::server::{
    http_constants::requests::{self, *},
    router::Router,
};
use log::error;
use std::sync::Arc;
use tokio::{
    io::AsyncReadExt,
    net::{TcpListener, TcpStream},
};

// #[derive(Debug)]
pub struct Server {
    addr: String,
    port: u16,
    router: Arc<Router>,
}

impl Server {
    pub fn new(addr: String, port: u16) -> Self {
        Server {
            addr,
            port,
            router: Arc::new(Router::new()),
        }
    }

    pub async fn run(&self) {
        Server::listen(self).await;
    }

    async fn listen(&self) {
        let addr: String = format!("{}:{}", self.addr, self.port);
        let tcp_listener = TcpListener::bind(&addr).await;

        let r = self.router.clone();

        match tcp_listener {
            Err(e) => error!("Error while creating tcp listener: {:?}", e),
            Ok(tcp_listener) => {
                log::info!("Server started on: {}", addr);
                socket_dispatcher(tcp_listener, r).await
            }
        }
    }
}

async fn socket_dispatcher(tcp: TcpListener, r: Arc<Router>) {
    loop {
        match tcp.accept().await {
            Err(e) => error!("Error while accepting tcp connection: {:?}", e),
            Ok((stream, _)) => {
                tokio::spawn(handle_raw_connection(stream, r.clone()));
            }
        }
    }
}

async fn handle_raw_connection(mut stream: TcpStream, r: Arc<Router>) {
    log::debug!("Accepted connection from {:?}", stream.peer_addr().unwrap());
    let option_request = build_request(&mut stream).await;
    if option_request.is_none() {
        log::debug!("Failed to read request from client, closing connection");
        return;
    }
    let request = option_request.unwrap();
    log::debug!("Routing now");
    r.route(request, stream);
}

async fn build_request(stream: &mut TcpStream) -> Option<Request> {
    let mut raw_request = "".to_string();

    // let res = stream.read_to_string(&mut raw_request).await;

    let mut buffer = [0u8; 4096];
    let mut raw_header = String::new();

    loop {
        match stream.read(&mut buffer).await {
            Ok(0) => return None,
            Ok(n) => {
                raw_header.push_str(&String::from_utf8_lossy(&buffer[..n]));
                if raw_header.contains("\r\n\r\n") {
                    break;
                }
            }
            Err(e) => {
                log::error!("Failed to read header: {}", e);
                return None;
            }
        }
    }

    let header_wrapped = RequestHeader::new_from_bytes(raw_header.trim_end());
    if header_wrapped.is_err() {
        log::error!("Failed to parse header");
        return None;
    }
    let header = header_wrapped.unwrap();
    let body_len = header
        .get_entry("Content-Length")
        .unwrap_or("0")
        .parse::<usize>()
        .unwrap_or(0);

    if body_len == 0 {
        let requests = Request::new(header, None);
        return Some(requests);
    }

    let mut body_buffer = vec![0u8; body_len];
    let mut total_read = 0;

    while total_read < body_len {
        match stream.read(&mut body_buffer[total_read..]).await {
            Ok(0) => return None,
            Ok(n) => {
                total_read += n;
            }
            Err(e) => {
                log::error!("Failed to read body: {}", e);
                return None;
            }
        }
    }

    let body = String::from_utf8_lossy(&body_buffer).to_string();
    let request = Request::new(header, Some(body));
    Some(request)
}
